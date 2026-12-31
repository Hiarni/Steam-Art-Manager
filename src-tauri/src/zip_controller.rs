use crate::{
    handle_changes::{original_backup_path, replace_steam_icon, with_suffix},
    logger,
    steam::local_files::file_paths,
};

use std::{
    error::Error,
    fs::{self, File, read_dir},
    io::{self, BufReader, Read},
    path::{Path, PathBuf},
};

use serde_json::{Map, Value};
use tauri::{AppHandle, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use zip::{self, write::SimpleFileOptions};

use home::home_dir;

/// The largest file that is imported from a zip.
const MAX_IMPORT_SIZE: u64 = 200 * 1024 * 1024;

/// The file types of grids.
const IMAGE_EXTENSIONS: [&str; 8] = ["png", "jpg", "jpeg", "webp", "webm", "gif", "ico", "tga"];

/// Gets the file extension a grid needs for Steam.
/// ? Steam only picks up webp files if they are named jpg.
pub fn get_steam_extension(extension: &str) -> String {
    let extension = extension.to_ascii_lowercase();
    return if extension == "webp" { "jpg".to_owned() } else { extension };
}

/// Gets the app id, grid type and file extension from the name of a grid file.
/// Returns None for all files that don't belong to Steam's grids.
pub fn parse_grid_name(grid_name: &str) -> Option<(String, String, String)> {
    let (name, extension) = grid_name.rsplit_once('.')?;
    let lower_extension = extension.to_ascii_lowercase();

    let (id, grid_type) = if lower_extension == "json" {
        (name, "logoposition")
    } else if !IMAGE_EXTENSIONS.contains(&lower_extension.as_str()) {
        return None;
    } else if let Some((id, grid_type)) = name.split_once('_') {
        if !["hero", "logo", "icon"].contains(&grid_type) {
            return None;
        }
        (id, grid_type)
    } else if let Some(id) = name.strip_suffix('p') {
        (id, "capsule")
    } else {
        (name, "widecapsule")
    };

    if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    return Some((id.to_owned(), grid_type.to_owned(), extension.to_owned()));
}

/// The type of a Steam game's own icon in a zip. It isn't located in the grids folder like all others.
/// ? Must differ from "icon", older exports contain unused files with that type.
const LIBRARY_ICON_TYPE: &str = "libraryicon";

/// Gets the app id of an entry that is the icon of a Steam game.
fn get_library_icon_id(entry_name: &str) -> Option<String> {
    let filename = entry_name.rsplit(['/', '\\']).next()?;
    let (name, _) = filename.rsplit_once('.')?;
    let id = name
        .strip_prefix("steam__")?
        .strip_suffix(LIBRARY_ICON_TYPE)?
        .strip_suffix("__")?;

    let is_valid = is_image_entry(filename) && id.bytes().all(|byte| byte.is_ascii_digit());
    return is_valid.then(|| id.to_owned());
}

/// Encodes a shortcut's name, so it can be used as a part of a file name.
fn encode_name(name: &str) -> String {
    return name
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || byte == b' ' || byte == b'-' {
                (byte as char).to_string()
            } else {
                format!("%{:02X}", byte)
            }
        })
        .collect();
}

/// Constructs the export names for grids.
fn construct_grid_export_name(
    id: &str,
    grid_type: &str,
    extension: &str,
    platform: &str,
    id_name_map: &Map<String, Value>,
) -> String {
    let name = id_name_map.get(id).and_then(Value::as_str);

    let core = match name {
        Some(name) if platform == "nonsteam" => encode_name(name),
        _ => id.to_owned(),
    };

    return format!("{}__{}__{}.{}", platform, core, grid_type, extension);
}

/// Get the platform, app id and proper file name for a grid when importing.
/// Returns None for all entries that can't be a grid or belong to an unknown shortcut.
fn get_import_grid_name(
    entry_name: &str,
    name_id_map: &Map<String, Value>,
) -> Option<(String, String, String)> {
    // ? Only the file name counts, grids are never located in sub folders.
    let filename = entry_name.rsplit(['/', '\\']).next()?;

    let (platform, grid_name) = if filename.contains("__") {
        let (name, extension) = filename.rsplit_once('.')?;
        let parts: Vec<&str> = name.split("__").collect();
        let [platform, core, grid_type] = parts[..] else {
            return None;
        };

        let id = name_id_map
            .iter()
            .find(|(name, _)| platform == "nonsteam" && encode_name(name) == core)
            .and_then(|(_, id)| id.as_str())
            .unwrap_or(core);

        let suffix = match grid_type {
            "capsule" => "p",
            "widecapsule" | "logoposition" => "",
            "hero" => "_hero",
            "logo" => "_logo",
            "icon" => "_icon",
            _ => return None,
        };

        (platform, format!("{}{}.{}", id, suffix, extension))
    } else {
        ("", filename.to_owned())
    };

    // ? This makes sure that the name can't point to a location outside of the grids folder.
    let (id, _, extension) = parse_grid_name(&grid_name)?;
    let name = grid_name.strip_suffix(&extension)?;

    return Some((
        platform.to_owned(),
        id,
        format!("{}{}", name, get_steam_extension(&extension)),
    ));
}

/// Writes all grids and the replaced icons of Steam games to a zip file. Returns the number of entries and of the skipped files.
fn write_grids_zip(
    grids_dir_path: &Path,
    zip_file: File,
    platform_id_map: &Map<String, Value>,
    id_name_map: &Map<String, Value>,
    library_icons: &Map<String, Value>,
) -> Result<(usize, usize), Box<dyn Error>> {
    let mut zip_writer: zip::ZipWriter<File> = zip::ZipWriter::new(zip_file);
    let entry_options =
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut num_entries = 0;
    let mut num_skipped = 0;

    for dir_entry in read_dir(grids_dir_path)? {
        let entry = dir_entry?;
        let filename = entry.file_name().to_string_lossy().to_string();

        if !entry.file_type()?.is_file() {
            continue;
        }

        let Some((id, grid_type, extension)) = parse_grid_name(&filename) else {
            continue;
        };
        let Some(platform) = platform_id_map.get(&id).and_then(Value::as_str) else {
            num_skipped += 1;
            continue;
        };

        let export_name =
            construct_grid_export_name(&id, &grid_type, &extension, platform, id_name_map);

        zip_writer.start_file(export_name, entry_options)?;
        io::copy(&mut File::open(entry.path())?, &mut zip_writer)?;
        num_entries += 1;
    }

    for (id, path) in library_icons {
        let path = path.as_str().unwrap_or("");
        // ? Only icons that were replaced have a backup of the original.
        let is_replaced = original_backup_path(path).exists()
            && fs::metadata(path).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0);
        let Some((_, extension)) = path.rsplit_once('.').filter(|_| is_replaced) else {
            continue;
        };

        let export_name = format!("steam__{}__{}.{}", id, LIBRARY_ICON_TYPE, extension);
        zip_writer.start_file(export_name, entry_options)?;
        io::copy(&mut File::open(path)?, &mut zip_writer)?;
        num_entries += 1;
    }

    zip_writer.finish()?.sync_all()?;

    return Ok((num_entries, num_skipped));
}

/// Generates a Grids zip file export. An existing file is only replaced if the export succeeded.
fn generate_grids_zip(
    grids_dir_path: &Path,
    zip_file_path: &Path,
    platform_id_map: &Map<String, Value>,
    id_name_map: &Map<String, Value>,
    library_icons: &Map<String, Value>,
) -> Result<(usize, usize), Box<dyn Error>> {
    let mut temp_name = zip_file_path.as_os_str().to_owned();
    temp_name.push(".part");
    let temp_path = PathBuf::from(temp_name);

    let result = File::create(&temp_path)
        .map_err(Box::from)
        .and_then(|file| {
            write_grids_zip(grids_dir_path, file, platform_id_map, id_name_map, library_icons)
        })
        .and_then(|(num_entries, num_skipped)| {
            if num_entries == 0 {
                return Err("There are no grids to export.".into());
            }

            let num_written = zip::ZipArchive::new(File::open(&temp_path)?)?.len();
            if num_written != num_entries {
                return Err("The zip file is incomplete.".into());
            }

            fs::rename(&temp_path, zip_file_path)?;
            return Ok((num_entries, num_skipped));
        });

    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }

    return result;
}

/// Removes the images that were replaced by an imported one with another file extension.
/// Returns the errors, the import itself is already done.
fn remove_replaced_grids(grids_dir_path: &Path, imported_files: &[String]) -> Vec<String> {
    let imported_files: Vec<String> = imported_files
        .iter()
        .map(|name| name.to_lowercase())
        .collect();
    let imported_grids: Vec<(String, String)> = imported_files
        .iter()
        .filter_map(|name| parse_grid_name(name))
        .map(|(id, grid_type, _)| (id, grid_type))
        .collect();

    let mut errors: Vec<String> = Vec::new();

    for entry in read_dir(grids_dir_path).into_iter().flatten().flatten() {
        let filename = entry.file_name().to_string_lossy().to_lowercase();
        let Some((id, grid_type, _)) = parse_grid_name(&filename) else {
            continue;
        };

        if !imported_files.contains(&filename) && imported_grids.contains(&(id, grid_type)) {
            if let Err(err) = fs::remove_file(entry.path()) {
                errors.push(format!("Failed to remove the replaced {}: {}", filename, err));
            }
        }
    }

    return errors;
}

#[derive(Default)]
struct ImportResult {
    num_imported: usize,
    /// The number of images that couldn't be imported, because they are broken or their game is unknown.
    num_skipped: usize,
    /// The new shortcut icons.
    icons: Map<String, Value>,
    /// The problems that didn't stop the import.
    errors: Vec<String>,
}

/// Checks if a zip entry looks like an image. Used to count those that can't be imported.
fn is_image_entry(entry_name: &str) -> bool {
    let filename = entry_name.rsplit(['/', '\\']).next().unwrap_or("");
    let extension = filename.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase());

    return !filename.starts_with('.')
        && extension.is_some_and(|extension| IMAGE_EXTENSIONS.contains(&extension.as_str()));
}

/// Unpacks all grids next to their targets, without touching any existing image.
/// Adds the platform, app id and file name of each one to the list, also if it fails.
/// Icons of Steam games are added to their own list with the path they replace.
fn stage_grids(
    grids_dir_path: &Path,
    zip_file_path: &Path,
    name_id_map: &Map<String, Value>,
    library_icons: &Map<String, Value>,
    staged: &mut Vec<(String, String, String)>,
    staged_icons: &mut Vec<String>,
) -> Result<usize, Box<dyn Error>> {
    let mut zip_reader = zip::ZipArchive::new(BufReader::new(File::open(zip_file_path)?))?;
    let mut num_skipped = 0;

    for i in 0..zip_reader.len() {
        let mut zip_file = zip_reader.by_index(i)?;

        if !zip_file.is_file() {
            continue;
        }

        let has_valid_size = zip_file.size() > 0 && zip_file.size() <= MAX_IMPORT_SIZE;

        if let Some(id) = get_library_icon_id(zip_file.name()) {
            let target = library_icons.get(&id).and_then(Value::as_str);
            let Some(target) = target.filter(|_| has_valid_size) else {
                num_skipped += 1;
                continue;
            };

            if let Some(parent) = Path::new(target).parent() {
                fs::create_dir_all(parent)?;
            }
            staged_icons.retain(|other| other != target);
            staged_icons.push(target.to_owned());

            let mut file = File::create(with_suffix(target, ".sarm-tmp"))?;
            io::copy(&mut (&mut zip_file).take(MAX_IMPORT_SIZE), &mut file)?;
            continue;
        }

        let grid =
            get_import_grid_name(zip_file.name(), name_id_map).filter(|_| has_valid_size);
        let Some((platform, appid, file_name)) = grid else {
            num_skipped += is_image_entry(zip_file.name()) as usize;
            continue;
        };

        let temp_path = grids_dir_path.join(format!("{}.sarm-tmp", file_name));
        // ? The same image can be in there twice, the last one wins.
        staged.retain(|(_, _, other)| !other.eq_ignore_ascii_case(&file_name));
        staged.push((platform, appid, file_name));

        let mut file = File::create(&temp_path)?;
        io::copy(&mut (&mut zip_file).take(MAX_IMPORT_SIZE), &mut file)?;
    }

    return Ok(num_skipped);
}

/// Sets the users grids and the icons of Steam games from a Grids zip file. Nothing is changed if the zip can't be read completely.
fn set_grids_from_zip(
    grids_dir_path: &Path,
    zip_file_path: &Path,
    name_id_map: &Map<String, Value>,
    library_icons: &Map<String, Value>,
) -> Result<ImportResult, Box<dyn Error>> {
    let temp_path = |file_name: &str| grids_dir_path.join(format!("{}.sarm-tmp", file_name));
    let mut staged: Vec<(String, String, String)> = Vec::new();
    let mut staged_icons: Vec<String> = Vec::new();
    let mut result = ImportResult::default();

    // ? They are left behind if the app is closed during an import.
    for entry in read_dir(grids_dir_path)?.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.strip_suffix(".sarm-tmp").and_then(parse_grid_name).is_some() {
            let _ = fs::remove_file(entry.path());
        }
    }

    let stage_res = stage_grids(
        grids_dir_path,
        zip_file_path,
        name_id_map,
        library_icons,
        &mut staged,
        &mut staged_icons,
    );

    match stage_res {
        Ok(num_skipped) => result.num_skipped = num_skipped,
        Err(err) => {
            for (_, _, file_name) in &staged {
                let _ = fs::remove_file(temp_path(file_name));
            }
            for target in &staged_icons {
                let _ = fs::remove_file(with_suffix(target, ".sarm-tmp"));
            }
            return Err(err);
        }
    }

    let mut imported_files: Vec<String> = Vec::new();

    for (platform, appid, file_name) in staged {
        let dest_path = grids_dir_path.join(&file_name);

        if let Err(err) = fs::rename(temp_path(&file_name), &dest_path) {
            let _ = fs::remove_file(temp_path(&file_name));
            result.errors.push(format!("Failed to replace {}: {}", file_name, err));
            result.num_skipped += 1;
            continue;
        }

        // ? Files without a platform might belong to a shortcut, the frontend knows which ones do.
        if platform != "steam" && file_name.contains("_icon") {
            result.icons.insert(
                appid,
                Value::String(dest_path.to_string_lossy().replace("\\", "/")),
            );
        }
        imported_files.push(file_name);
    }

    result.num_imported = imported_files.len();

    for target in staged_icons {
        let temp_path = with_suffix(&target, ".sarm-tmp");

        if let Err(err) = replace_steam_icon(&temp_path, &target) {
            let _ = fs::remove_file(&temp_path);
            result.errors.push(format!("Failed to replace {}: {}", target, err));
            result.num_skipped += 1;
            continue;
        }
        result.num_imported += 1;
    }

    result.errors.extend(remove_replaced_grids(grids_dir_path, &imported_files));

    return Ok(result);
}

#[tauri::command]
/// Exports the users grids to a Grids zip file.
/// Returns the number of images that don't belong to any known game, or null if it was cancelled.
pub async fn export_grids_to_zip(
    app_handle: AppHandle,
    window: WebviewWindow,
    steam_path: String,
    steam_active_user_id: String,
    platform_id_map: Map<String, Value>,
    id_name_map: Map<String, Value>,
    library_icons: Map<String, Value>,
    title: String,
) -> Result<Option<usize>, String> {
    let file_dialog = app_handle
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(title)
        .set_file_name("Steam_Grids_Export.zip")
        .add_filter("zip", &["zip"])
        .set_directory(home_dir().expect("Should have been able to get home dir for zip."));

    let file_path = file_dialog.blocking_save_file();

    if file_path.is_some() {
        let zip_path = file_path.unwrap();
        let zip_path_str = zip_path.to_string();
        logger::log_core(
            &app_handle,
            format!("Got save path: {}", &zip_path_str).as_str(),
            0,
        );

        let grids_dir_path =
            file_paths::get_grids_directory(&app_handle, steam_path, steam_active_user_id);
        let export_res = generate_grids_zip(
            Path::new(&grids_dir_path),
            Path::new(&zip_path_str),
            &platform_id_map,
            &id_name_map,
            &library_icons,
        )
        .map_err(|err| err.to_string());

        match export_res {
            Ok((num_entries, num_skipped)) => {
                logger::log_core(
                    &app_handle,
                    format!(
                        "Successfully exported {} grids. Skipped {} of unknown games.",
                        num_entries, num_skipped
                    )
                    .as_str(),
                    0,
                );
                return Ok(Some(num_skipped));
            }
            Err(err) => {
                logger::log_core(
                    &app_handle,
                    format!("Failed to save the user's grids. {}", err).as_str(),
                    2,
                );
                return Err(err);
            }
        }
    }

    logger::log_core(&app_handle, "No save location was chosen.", 0);
    return Ok(None);
}

#[tauri::command]
/// Sets the users grids from a Grids zip file.
/// Returns whether it was not cancelled, the new shortcut icons and the number of skipped images.
pub async fn import_grids_from_zip(
    app_handle: AppHandle,
    window: WebviewWindow,
    steam_path: String,
    steam_active_user_id: String,
    name_id_map: Map<String, Value>,
    library_icons: Map<String, Value>,
    title: String,
) -> Result<(bool, Map<String, Value>, usize), String> {
    let file_dialog = app_handle
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(title)
        .add_filter("zip", &["zip"])
        .set_directory(home_dir().expect("Should have been able to get home dir for zip."));

    let file_path = file_dialog.blocking_pick_file();

    if file_path.is_some() {
        let zip_file_path = file_path.unwrap();
        let zip_path = zip_file_path
            .as_path()
            .ok_or("Not a local file.".to_owned())?;
        logger::log_core(
            &app_handle,
            format!(
                "Got file path: {}",
                zip_path.display()
            )
            .as_str(),
            0,
        );

        let grids_dir_path =
            file_paths::get_grids_directory(&app_handle, steam_path, steam_active_user_id);
        let import_res =
            set_grids_from_zip(Path::new(&grids_dir_path), zip_path, &name_id_map, &library_icons)
                .map_err(|err| err.to_string());

        match import_res {
            Ok(result) => {
                for error in result.errors {
                    logger::log_core(&app_handle, &error, 1);
                }
                logger::log_core(
                    &app_handle,
                    format!(
                        "Successfully imported {} grids. Skipped {} images.",
                        result.num_imported, result.num_skipped
                    )
                    .as_str(),
                    0,
                );
                if result.num_imported == 0 {
                    return Err("The zip file contains no grids.".to_owned());
                }
                return Ok((true, result.icons, result.num_skipped));
            }
            Err(err) => {
                logger::log_core(
                    &app_handle,
                    format!("Failed to set the user's grids. {}", err).as_str(),
                    2,
                );
                return Err(err);
            }
        }
    }

    logger::log_core(&app_handle, "No zip file was selected by user.", 0);
    return Ok((false, Map::new(), 0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;

    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sarm-zip-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("grid")).unwrap();
        fs::create_dir_all(dir.join("other")).unwrap();
        return dir;
    }

    fn file_names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        return names;
    }

    #[test]
    fn parses_grid_names() {
        let parse = |name: &str| {
            parse_grid_name(name).map(|(id, grid_type, _)| format!("{} {}", id, grid_type))
        };

        assert_eq!(parse("123p.png").unwrap(), "123 capsule");
        assert_eq!(parse("123.jpg").unwrap(), "123 widecapsule");
        assert_eq!(parse("123_hero.png").unwrap(), "123 hero");
        assert_eq!(parse("123_icon.jpg").unwrap(), "123 icon");
        assert_eq!(parse("123.json").unwrap(), "123 logoposition");

        for name in [
            "123",
            "",
            ".DS_Store",
            "desktop.ini",
            "p.png",
            "123.png_alt.bak",
            "123_hero_old.png",
            "20261231.zip",
            "10p.bak",
        ] {
            assert_eq!(parse(name), None, "{}", name);
        }
    }

    #[test]
    fn rejects_entries_outside_of_the_grids_folder() {
        let map = json!({ "Game": "../../evil" });

        for name in [
            "steam__C:/Users/x/evil__widecapsule.exe",
            "steam__C:evil__widecapsule.png",
            "steam__..__widecapsule.png",
            "nonsteam__Game__widecapsule.png",
            "steam__123__widecapsule.exe",
            "steam__123.png",
            "steam__1__2__3__hero.png",
        ] {
            assert_eq!(
                get_import_grid_name(name, map.as_object().unwrap()),
                None,
                "{}",
                name
            );
        }

        let (_, _, name) =
            get_import_grid_name("grid/../123p.png", map.as_object().unwrap()).unwrap();
        assert_eq!(name, "123p.png");
    }

    #[test]
    fn export_can_be_imported_with_other_shortcut_ids() {
        let dir = test_dir("roundtrip");
        let name = "S.T.A.L.K.E.R.: A__B/C% ポ";
        for file in ["10p.png", "20_icon.jpg", "20.json", "99p.png", "notes.txt"] {
            fs::write(dir.join("grid").join(file), file).unwrap();
        }

        let zip_path = dir.join("export.zip");
        let num_exported = generate_grids_zip(
            &dir.join("grid"),
            &zip_path,
            json!({ "10": "steam", "20": "nonsteam" })
                .as_object()
                .unwrap(),
            json!({ "20": name }).as_object().unwrap(),
            &Map::new(),
        )
        .unwrap();
        assert_eq!(num_exported, (3, 1));

        let result = set_grids_from_zip(
            &dir.join("other"),
            &zip_path,
            json!({ name: "77" }).as_object().unwrap(),
            &Map::new(),
        )
        .unwrap();

        assert_eq!((result.num_imported, result.num_skipped), (3, 0));
        assert_eq!(
            file_names(&dir.join("other")),
            ["10p.png", "77.json", "77_icon.jpg"]
        );
        assert!(result.icons["77"].as_str().unwrap().ends_with("77_icon.jpg"));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failed_export_keeps_the_previous_file() {
        let dir = test_dir("failed");
        let zip_path = dir.join("export.zip");
        fs::write(&zip_path, "previous").unwrap();

        fs::write(dir.join("grid/10p.png"), "x").unwrap();

        // The second one has grids, but the games aren't known.
        for grids_dir in ["missing", "grid"] {
            let res = generate_grids_zip(&dir.join(grids_dir), &zip_path, &Map::new(), &Map::new(), &Map::new());

            assert!(res.is_err());
            assert_eq!(fs::read_to_string(&zip_path).unwrap(), "previous");
            assert!(!dir.join("export.zip.part").exists());
        }

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn imported_grids_replace_those_with_another_extension() {
        let dir = test_dir("extension");
        let grids = dir.join("other");
        for file in ["10p.png", "10.json", "10_hero.png", "11p.png", "77_icon.jpg"] {
            fs::write(grids.join(file), "old").unwrap();
        }
        // A folder can't be removed like a file.
        fs::create_dir(grids.join("10p.gif")).unwrap();
        let zip_path = dir.join("import.zip");
        let mut writer = zip::ZipWriter::new(File::create(&zip_path).unwrap());
        writer
            .start_file("steam__10__capsule.jpg", SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"new").unwrap();
        writer
            .start_file("77_icon.png", SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"new").unwrap();
        writer.finish().unwrap();

        let result = set_grids_from_zip(&grids, &zip_path, &Map::new(), &Map::new()).unwrap();
        assert!(result.icons["77"].as_str().unwrap().ends_with("77_icon.png"));
        assert_eq!(result.errors.len(), 1);
        fs::remove_dir(grids.join("10p.gif")).unwrap();
        assert_eq!(
            file_names(&grids),
            ["10.json", "10_hero.png", "10p.jpg", "11p.png", "77_icon.png"]
        );

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn webp_grids_are_named_jpg() {
        for name in ["10p.webp", "steam__10__capsule.WEBP"] {
            let (_, _, name) = get_import_grid_name(name, &Map::new()).unwrap();
            assert_eq!(name, "10p.jpg");
        }
    }

    #[test]
    fn broken_zip_and_empty_images_change_nothing() {
        let dir = test_dir("broken");
        let grids = dir.join("other");
        fs::write(grids.join("10p.png"), "old").unwrap();
        fs::write(grids.join("9p.png.sarm-tmp"), "left over").unwrap();
        let zip_path = dir.join("import.zip");
        let mut writer = zip::ZipWriter::new(File::create(&zip_path).unwrap());
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for (name, contents) in [("10p.jpg", ""), ("11p.jpg", "good"), ("12p.jpg", "damaged")] {
            writer.start_file(name, options).unwrap();
            writer.write_all(contents.as_bytes()).unwrap();
        }
        writer.finish().unwrap();

        let mut bytes = fs::read(&zip_path).unwrap();
        let position = bytes.windows(7).position(|part| part == b"damaged").unwrap();
        bytes[position] = b'X';
        let broken_path = dir.join("broken.zip");
        fs::write(&broken_path, bytes).unwrap();

        assert!(set_grids_from_zip(&grids, &broken_path, &Map::new(), &Map::new()).is_err());
        assert_eq!(file_names(&grids), ["10p.png"]);

        let result = set_grids_from_zip(&grids, &zip_path, &Map::new(), &Map::new()).unwrap();
        assert_eq!((result.num_imported, result.num_skipped), (2, 1));
        assert_eq!(file_names(&grids), ["10p.png", "11p.jpg", "12p.jpg"]);

        fs::remove_dir_all(dir).unwrap();
    }

    fn write_zip(zip_path: &Path, entries: &[(&str, &str)]) {
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let mut writer = zip::ZipWriter::new(File::create(zip_path).unwrap());
        for (name, contents) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(contents.as_bytes()).unwrap();
        }
        writer.finish().unwrap();
    }

    #[test]
    fn icons_of_steam_games_can_be_restored() {
        let dir = test_dir("libraryicons");
        let path = |name: &str| dir.join(name).to_string_lossy().to_string();
        let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap();
        for (name, contents) in [
            ("a.jpg", "own"),
            ("a.jpg.sarm-original", "original"),
            ("b.jpg", "never replaced"),
            ("d.jpg.sarm-original", "own one is gone"),
            // Must not collide with the icon from the library cache.
            ("grid/10_icon.jpg", "unused"),
        ] {
            fs::write(dir.join(name), contents).unwrap();
        }

        let zip_path = dir.join("export.zip");
        let icons = json!({ "10": path("a.jpg"), "11": path("b.jpg"), "12": path("d.jpg") });
        let num_exported = generate_grids_zip(
            &dir.join("grid"),
            &zip_path,
            json!({ "10": "steam" }).as_object().unwrap(),
            &Map::new(),
            icons.as_object().unwrap(),
        )
        .unwrap();
        assert_eq!(num_exported, (2, 0));

        // The game has another icon file now, and one without any.
        fs::write(dir.join("new.jpg"), "new original").unwrap();
        for target in ["new.jpg", "missing/new.jpg"] {
            let icons = json!({ "10": path(target) });
            for _ in 0..2 {
                let result = set_grids_from_zip(
                    &dir.join("other"),
                    &zip_path,
                    &Map::new(),
                    icons.as_object().unwrap(),
                )
                .unwrap();
                assert_eq!((result.num_imported, result.num_skipped), (2, 0));
                assert!(result.icons.is_empty() && result.errors.is_empty());
                assert_eq!(read(target), "own");
            }
        }
        assert_eq!(read("new.jpg.sarm-original"), "new original");
        assert_eq!(read("missing/new.jpg.sarm-original"), "");

        // Without a known icon there is no place for it.
        let result =
            set_grids_from_zip(&dir.join("other"), &zip_path, &Map::new(), &Map::new()).unwrap();
        assert_eq!((result.num_imported, result.num_skipped), (1, 1));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn broken_zip_keeps_the_icons_of_steam_games() {
        let dir = test_dir("brokenicons");
        let icon = dir.join("a.jpg");
        fs::write(&icon, "current").unwrap();
        let icons = json!({ "10": icon.to_string_lossy() });
        let zip_path = dir.join("import.zip");
        write_zip(
            &zip_path,
            &[("steam__10__libraryicon.jpg", "own"), ("11p.jpg", "damaged")],
        );
        let mut bytes = fs::read(&zip_path).unwrap();
        let position = bytes.windows(7).position(|part| part == b"damaged").unwrap();
        bytes[position] = b'X';
        fs::write(&zip_path, bytes).unwrap();

        let res = set_grids_from_zip(
            &dir.join("other"),
            &zip_path,
            &Map::new(),
            icons.as_object().unwrap(),
        );
        assert!(res.is_err());
        assert_eq!(fs::read_to_string(&icon).unwrap(), "current");
        assert_eq!(file_names(&dir), ["a.jpg", "grid", "import.zip", "other"]);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn exports_of_older_versions_can_be_imported() {
        let dir = test_dir("old");
        let icon = dir.join("a.jpg");
        fs::write(&icon, "current").unwrap();
        let icons = json!({ "10": icon.to_string_lossy() });
        let zip_path = dir.join("import.zip");
        // Entry names of exports up to version 3.34.1, and plain file names from before that.
        write_zip(
            &zip_path,
            &[
                ("steam__10__capsule.png", "x"),
                ("steam__10__widecapsule.jpg", "x"),
                ("steam__10__hero.png", "x"),
                ("steam__10__logo.png", "x"),
                ("steam__10__logoposition.json", "{}"),
                ("steam__10__icon.jpg", "unused"),
                ("nonsteam__My Game%21__icon.png", "x"),
                ("11p.png", "x"),
            ],
        );

        let result = set_grids_from_zip(
            &dir.join("other"),
            &zip_path,
            json!({ "My Game!": "77" }).as_object().unwrap(),
            icons.as_object().unwrap(),
        )
        .unwrap();
        assert_eq!((result.num_imported, result.num_skipped), (8, 0));
        assert_eq!(result.icons.keys().collect::<Vec<_>>(), ["77"]);
        assert_eq!(
            file_names(&dir.join("other")),
            [
                "10.jpg", "10.json", "10_hero.png", "10_icon.jpg", "10_logo.png", "10p.png",
                "11p.png", "77_icon.png"
            ]
        );
        assert_eq!(fs::read_to_string(&icon).unwrap(), "current");
        assert!(!original_backup_path(&icon.to_string_lossy()).exists());

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unknown_entries_are_skipped() {
        let dir = test_dir("unknown");
        let zip_path = dir.join("import.zip");
        let mut writer = zip::ZipWriter::new(File::create(&zip_path).unwrap());
        for name in ["grid/1p.png", "__MACOSX/grid/._1p.png", "nonsteam__X__hero.png"] {
            writer
                .start_file(name, SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"x").unwrap();
        }
        writer.finish().unwrap();

        let result = set_grids_from_zip(&dir.join("other"), &zip_path, &Map::new(), &Map::new()).unwrap();
        assert_eq!((result.num_imported, result.num_skipped), (1, 1));
        assert_eq!(file_names(&dir.join("other")), ["1p.png"]);

        fs::remove_dir_all(dir).unwrap();
    }
}
