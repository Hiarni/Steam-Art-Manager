//! Looks for a new version on GitHub, downloads it and installs it.
//! Only packages that were signed with the release key are accepted.

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use ring::signature::{ECDSA_P256_SHA256_FIXED, UnparsedPublicKey};
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, State, ipc::Channel};
use tauri_plugin_http::reqwest::{Client, Response};

use crate::utils::logger;

const LATEST_URL: &str = "https://api.github.com/repos/Hiarni/Steam-Art-Manager/releases/latest";

/// The public release key (ECDSA P-256, SubjectPublicKeyInfo).
/// Must never change, installed versions would reject every new one.
const RELEASE_KEY: &str = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEY17IkfehibhVpfmGC4h0kt1b6QXaCzVynZzdr0Ibz7iSvvnkT+8VSGMuR5zUBccxXTsyIMCxtP+lw90BXVDVWg==";

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    body: Option<String>,
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Clone, Debug, PartialEq)]
struct Package {
    name: String,
    url: String,
    sha256: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    version: String,
    current_version: String,
    date: Option<String>,
    notes: String,
    /// Empty if there is no German section.
    notes_de: String,
    page_url: String,
    /// False if the package has to be installed by hand.
    can_install: bool,
}

/// The update that was found and the downloaded file. The frontend can't choose what gets installed.
#[derive(Default)]
pub struct UpdateState {
    package: Mutex<Option<Package>>,
    downloaded: Mutex<Option<(PathBuf, String)>>,
}

#[derive(Clone, Serialize)]
pub struct Progress {
    downloaded: u64,
    total: u64,
}

/// Checks if the program is located in the mounted AppImage.
fn is_app_image(exe: &Path, app_dir: &Path) -> bool {
    return !app_dir.as_os_str().is_empty() && exe.starts_with(app_dir);
}

/// The AppImage this app runs from.
/// The variables are also set if the app was started by another AppImage, for example a terminal.
fn app_image() -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return None;
    }

    let app_image = std::env::var_os("APPIMAGE")?;
    let app_dir = fs::canonicalize(std::env::var_os("APPDIR")?).ok()?;
    let exe = std::env::current_exe().ok()?;

    return is_app_image(&exe, &app_dir).then(|| PathBuf::from(app_image));
}

/// The file ending of the package that can be installed on this system.
fn package_suffix() -> Option<&'static str> {
    if cfg!(target_os = "windows") {
        return Some("_x64_en-US.msi");
    }

    // ? A deb package belongs to the package manager, only the AppImage can replace itself.
    return app_image().map(|_| "_amd64.AppImage");
}

/// Checks the signature of a package. It is part of the release notes, one line per package: "<name> <signature>".
fn is_signed(notes: &str, name: &str, sha256: &str, key: &str) -> bool {
    let signature = notes
        .lines()
        .filter_map(|line| line.trim().split_once(' '))
        .find(|(line_name, _)| *line_name == name)
        .and_then(|(_, signature)| STANDARD.decode(signature.trim()).ok());
    let key = STANDARD.decode(key).ok();

    let (Some(signature), Some(key)) = (signature, key) else {
        return false;
    };
    // ? The last 65 bytes are the key itself, everything before describes the algorithm.
    let Some(start) = key.len().checked_sub(65) else {
        return false;
    };

    return UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, &key[start..])
        .verify(format!("{}\n{}", name, sha256).as_bytes(), &signature)
        .is_ok();
}

/// Gets the package of a release. It has to be signed and to belong to exactly this version.
fn find_package(
    release: &Release,
    version: &Version,
    suffix: &str,
    key: &str,
) -> Result<Package, String> {
    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name.ends_with(&format!("_{}{}", version, suffix)))
        .ok_or("There is no package for this system")?;

    let sha256 = asset
        .digest
        .as_deref()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .ok_or("The package has no checksum")?
        .to_ascii_lowercase();

    if !asset.browser_download_url.starts_with("https://") {
        return Err("The package has no secure address".to_owned());
    }
    if !is_signed(
        release.body.as_deref().unwrap_or(""),
        &asset.name,
        &sha256,
        key,
    ) {
        return Err("The package has no valid signature".to_owned());
    }

    return Ok(Package {
        name: asset.name.clone(),
        url: asset.browser_download_url.clone(),
        sha256,
    });
}

/// Gets the version of a release, if it is newer than the current one.
fn newer_version(release: &Release, current: &Version) -> Option<Version> {
    if release.draft || release.prerelease {
        return None;
    }

    let version = Version::parse(release.tag_name.trim_start_matches('v')).ok()?;
    return (version > *current).then_some(version);
}

/// Gets the list of changes in one language. The notes contain a German and an English section.
fn notes_in(notes: &str, language: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    // ? Notes without any section are the same for both languages.
    let mut is_wanted = !notes.lines().map(str::trim_end).any(|line| {
        line.starts_with("## ") && (line.ends_with("Deutsch") || line.ends_with("English"))
    });

    for line in notes.lines() {
        if line.starts_with("<!--") || line.starts_with("<details") || line.starts_with("| ") {
            if is_wanted {
                break;
            }
        } else if line.starts_with("## ") {
            is_wanted = line.trim_end().ends_with(language);
        } else if is_wanted {
            lines.push(line);
        }
    }

    return lines.join("\n").trim().to_owned();
}

fn create_client() -> Result<Client, String> {
    return Client::builder()
        .user_agent("Steam-Art-Manager")
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string());
}

async fn get(client: &Client, url: &str) -> Result<Response, String> {
    return client
        .get(url)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|e| e.to_string());
}

#[tauri::command]
/// Looks for a new version. Returns null if there is none.
pub async fn check_for_update(
    app_handle: AppHandle,
    state: State<'_, UpdateState>,
) -> Result<Option<UpdateInfo>, String> {
    let response = get(&create_client()?, LATEST_URL).await?;
    let text = response.text().await.map_err(|e| e.to_string())?;
    let release: Release = serde_json::from_str(&text).map_err(|e| e.to_string())?;

    let current = &app_handle.package_info().version;
    let Some(version) = newer_version(&release, current) else {
        // ? The package of the installed update isn't needed anymore.
        if let Ok(dir) = updates_dir(&app_handle) {
            let _ = fs::remove_dir_all(dir);
        }
        return Ok(None);
    };

    let package = match package_suffix() {
        Some(suffix) => Some(find_package(&release, &version, suffix, RELEASE_KEY)?),
        None => None,
    };
    let can_install = package.is_some();
    *state.package.lock().unwrap() = package;

    logger::log_core(&app_handle, &format!("Found version {}.", version), 0);

    return Ok(Some(UpdateInfo {
        version: version.to_string(),
        current_version: current.to_string(),
        date: release.published_at,
        notes: notes_in(release.body.as_deref().unwrap_or(""), "English"),
        notes_de: notes_in(release.body.as_deref().unwrap_or(""), "Deutsch"),
        page_url: release.html_url,
        can_install,
    }));
}

/// Writes the package to the file and compares its checksum.
async fn download_package(
    package: &Package,
    path: &Path,
    on_progress: &Channel<Progress>,
) -> Result<(), String> {
    let mut response = get(&create_client()?, &package.url).await?;
    let total = response.content_length().unwrap_or(0);

    let mut file = fs::File::create(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut reported: u64 = 0;

    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        hasher.update(&chunk);
        downloaded += chunk.len() as u64;

        // ? Every chunk would be thousands of messages.
        if downloaded - reported > 1024 * 1024 {
            reported = downloaded;
            let _ = on_progress.send(Progress { downloaded, total });
        }
    }
    file.sync_all().map_err(|e| e.to_string())?;

    if format!("{:x}", hasher.finalize()) != package.sha256 {
        return Err("The downloaded file is damaged".to_owned());
    }

    return Ok(());
}

/// The folder of the downloaded packages.
fn updates_dir(app_handle: &AppHandle) -> Result<PathBuf, String> {
    let dir = app_handle.path().app_local_data_dir();
    return Ok(dir.map_err(|e| e.to_string())?.join("updates"));
}

/// Where the package is stored. An AppImage has to be next to the current one, so that it can replace it.
fn download_path(app_handle: &AppHandle, package: &Package) -> Result<PathBuf, String> {
    if let Some(app_image) = app_image() {
        let mut path = app_image.into_os_string();
        path.push(".new");
        return Ok(PathBuf::from(path));
    }

    let dir = updates_dir(app_handle)?;

    // ? Only contains packages of former updates.
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    return Ok(dir.join(&package.name));
}

#[tauri::command]
/// Downloads the update that was found by the last check.
pub async fn download_update(
    app_handle: AppHandle,
    state: State<'_, UpdateState>,
    on_progress: Channel<Progress>,
) -> Result<(), String> {
    let package = state.package.lock().unwrap().clone();
    let package = package.ok_or("There is no update to download")?;
    let path = download_path(&app_handle, &package)?;

    if let Err(error) = download_package(&package, &path, &on_progress).await {
        let _ = fs::remove_file(&path);
        logger::log_core(
            &app_handle,
            &format!("Failed to download the update: {}", error),
            2,
        );
        return Err(error);
    }

    *state.downloaded.lock().unwrap() = Some((path, package.sha256));
    return Ok(());
}

#[cfg(target_os = "windows")]
/// Starts the installer. It closes and restarts the app.
fn install(app_handle: &AppHandle, path: &Path) -> Result<(), String> {
    let windows_dir = std::env::var_os("SystemRoot").ok_or("SystemRoot is not set")?;

    std::process::Command::new(PathBuf::from(windows_dir).join("System32\\msiexec.exe"))
        .arg("/i")
        .arg(path)
        .args(["/passive", "/promptrestart", "AUTOLAUNCHAPP=True"])
        .spawn()
        .map_err(|e| e.to_string())?;

    app_handle.exit(0);
    return Ok(());
}

#[cfg(target_os = "linux")]
/// Replaces the AppImage and restarts the app.
fn install(app_handle: &AppHandle, path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;

    let app_image = app_image().ok_or("This is not an AppImage")?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    fs::rename(path, app_image).map_err(|e| e.to_string())?;

    app_handle.restart();
}

#[tauri::command(async)]
/// Installs the downloaded update.
pub fn install_update(app_handle: AppHandle, state: State<'_, UpdateState>) -> Result<(), String> {
    let downloaded = state.downloaded.lock().unwrap().clone();
    let (path, sha256) = downloaded.ok_or("The update was not downloaded")?;

    // ? The file could have been changed since the download.
    let mut hasher = Sha256::new();
    let mut file = fs::File::open(&path).map_err(|e| e.to_string())?;
    std::io::copy(&mut file, &mut hasher).map_err(|e| e.to_string())?;
    drop(file);
    if format!("{:x}", hasher.finalize()) != sha256 {
        return Err("The downloaded file was changed".to_owned());
    }

    logger::log_core(&app_handle, "Installing the update.", 0);
    return install(&app_handle, &path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::{
        rand::SystemRandom,
        signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair},
    };

    #[test]
    fn only_the_own_app_image_counts() {
        let exe = Path::new("/tmp/.mount_sarm/usr/bin/steam-art-manager");

        assert!(is_app_image(exe, Path::new("/tmp/.mount_sarm")));
        assert!(!is_app_image(exe, Path::new("/tmp/.mount_terminal")));
        assert!(!is_app_image(exe, Path::new("")));
    }

    const NAME: &str = "Steam.Art.Manager_9.9.9_x64_en-US.msi";
    const SUFFIX: &str = "_x64_en-US.msi";

    fn key_pair() -> (EcdsaKeyPair, String) {
        let rng = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
        let pair =
            EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &rng)
                .unwrap();
        // ? Same header as in RELEASE_KEY.
        let mut spki = STANDARD.decode(RELEASE_KEY).unwrap()[..26].to_vec();
        spki.extend_from_slice(pair.public_key().as_ref());
        return (pair, STANDARD.encode(spki));
    }

    fn sign(pair: &EcdsaKeyPair, name: &str, sha256: &str) -> String {
        let message = format!("{}\n{}", name, sha256);
        let signature = pair.sign(&SystemRandom::new(), message.as_bytes()).unwrap();
        return format!(
            "Notes\r\n\r\n<!-- gimbo-signature\r\n{} {}\r\n-->",
            name,
            STANDARD.encode(signature)
        );
    }

    fn release(tag: &str, name: &str, body: String) -> Release {
        return Release {
            tag_name: tag.to_owned(),
            html_url: String::new(),
            body: Some(body),
            published_at: None,
            draft: false,
            prerelease: false,
            assets: vec![Asset {
                name: name.to_owned(),
                browser_download_url: "https://github.com/x.msi".to_owned(),
                digest: Some(format!("sha256:{}", "a".repeat(64))),
            }],
        };
    }

    #[test]
    fn only_a_matching_signature_is_accepted() {
        let (pair, key) = key_pair();
        let (foreign, _) = key_pair();
        let version = Version::new(9, 9, 9);
        let sha = "a".repeat(64);
        let check = |name: &str, body: String| {
            find_package(&release("v9.9.9", name, body), &version, SUFFIX, &key).is_ok()
        };

        assert!(check(NAME, sign(&pair, NAME, &sha)));
        assert!(!check(NAME, "Notes".to_owned()));
        assert!(!check(NAME, format!("{} AAAA", NAME)));
        assert!(!check(NAME, sign(&pair, NAME, &"b".repeat(64))));
        assert!(!check(NAME, sign(&foreign, NAME, &sha)));

        // ? A correctly signed old package must not be offered as a new version.
        let old = "Steam.Art.Manager_1.0.0_x64_en-US.msi";
        assert!(!check(old, sign(&pair, old, &sha)));
    }

    #[test]
    fn only_newer_versions_are_offered() {
        let current = Version::new(3, 32, 0);
        let is_newer = |tag: &str| {
            newer_version(&release(tag, NAME, String::new()), &current).is_some()
        };

        assert!(is_newer("v3.32.1"));
        assert!(is_newer("v3.100.0"));
        assert!(!is_newer("v3.32.0"));
        assert!(!is_newer("v3.9.0"));
        assert!(!is_newer("nightly"));

        let mut draft = release("v4.0.0", NAME, String::new());
        draft.draft = true;
        assert!(newer_version(&draft, &current).is_none());
    }

    #[test]
    fn only_the_english_changes_are_shown() {
        let notes = "## <img alt=\"DE\"> Deutsch\n\n* Neu\n\n## <img alt=\"GB\"> English\n\n* New\n* Better\n\n<details>\n<summary>x</summary>\n</details>\n\n<!-- gimbo-signature\nx y\n-->";
        assert_eq!(notes_in(notes, "English"), "* New\n* Better");
        assert_eq!(notes_in(notes, "Deutsch"), "* Neu");
        assert_eq!(notes_in("* Only this\n<!-- x -->", "English"), "* Only this");
        assert_eq!(notes_in("* Only this\n<!-- x -->", "Deutsch"), "* Only this");
        assert_eq!(notes_in("Hotfix.\n\n## English\n\n* New", "Deutsch"), "");
    }

    #[test]
    fn signatures_of_the_release_tool_are_accepted() {
        // ? A published package that was signed with the same key.
        let name = "Gimbo-Air-v1.5.1.zip";
        let sha = "03674dae70517cbeb1b4a4e948b2ed9d49f67b3200ee0d0267da01e8067d3c03";
        let notes = format!(
            "<!-- gimbo-signature\n{} BMSyE3NTiTklt3zBKgcd6ya71Y9eIRQ6aLu7XfNgZc9N9W6VQky/Rzh7eyZLPGi5Bc016RQTNih6SRUScW4dHQ==\n-->",
            name
        );

        assert!(is_signed(&notes, name, sha, RELEASE_KEY));
        assert!(!is_signed(&notes, name, &"a".repeat(64), RELEASE_KEY));
    }
}
