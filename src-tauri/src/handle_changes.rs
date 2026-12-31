use std::{
    collections::HashMap,
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
};

use new_vdf_parser::shortcuts_vdf_parser::{open_shortcuts_vdf, write_shortcuts_vdf};
use serde_json::{Map, Value, json};

use crate::steam::local_files::file_paths;
use serde;
use tauri::{self, AppHandle};

use crate::{
    logger,
    zip_controller::{get_steam_extension, parse_grid_name},
};

type GridImageCache = HashMap<String, HashMap<String, String>>;

const REMOVE: &str = "REMOVE";

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Clone)]
#[allow(non_snake_case)]
struct ChangedPath {
    appId: String,
    gridType: String,
    oldPath: String,
    targetPath: String,
    sourcePath: String,
    /// The image that is used once this one is removed. Only set for icons of Steam games.
    originalPath: String,
}

/// Formats an error for the frontend.
/// The applied changes are part of it, since those can't be undone anymore.
fn error_response(message: &str, applied: &[ChangedPath]) -> String {
    return json!({ "error": message, "applied": applied }).to_string();
}

/// Converts a path to a form that can be compared as text.
fn comparable_path(path: &str) -> String {
    let normalized = path.replace("\\", "/");

    if cfg!(target_os = "windows") {
        return normalized.to_lowercase();
    }

    return normalized;
}

/// Checks if a file is located in the provided directory.
fn is_in_dir(path: &str, dir: &Path) -> bool {
    let dir_str = comparable_path(&dir.to_string_lossy());
    return comparable_path(path).starts_with(&format!("{}/", dir_str.trim_end_matches('/')));
}

/// Appends a suffix to the file name of a path.
pub fn with_suffix(path: &str, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(suffix);
    return PathBuf::from(name);
}

/// Path of the copy of an original Steam icon that was replaced.
pub fn original_backup_path(path: &str) -> PathBuf {
    return with_suffix(path, ".sarm-original");
}

/// Path of the original image. Empty if there was none before it got replaced.
pub fn get_original_path(path: &str) -> String {
    let backup_path = original_backup_path(path);

    return match fs::metadata(&backup_path) {
        Ok(metadata) if metadata.len() == 0 => String::new(),
        Ok(_) => backup_path.to_string_lossy().to_string(),
        Err(_) => path.to_owned(),
    };
}

/// Removes a file, a missing file counts as removed.
fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
        _ => return Ok(()),
    }
}

/// Gets a grid's file name based on its type.
fn get_grid_filename(appid: &str, grid_type: &str, source_path: &str) -> Result<String, String> {
    let extension = Path::new(source_path)
        .extension()
        .and_then(|extension| extension.to_str())
        .ok_or(format!("{} has no file extension", source_path))?;
    let extension = get_steam_extension(extension);

    match grid_type {
        "Capsule" => return Ok(format!("{}p.{}", appid, extension)),
        "Wide Capsule" => return Ok(format!("{}.{}", appid, extension)),
        "Hero" => return Ok(format!("{}_hero.{}", appid, extension)),
        "Logo" => return Ok(format!("{}_logo.{}", appid, extension)),
        "Icon" => return Ok(format!("{}_icon.jpg", appid)),
        _ => return Err(format!("Unexpected grid type {}", grid_type)),
    }
}

/// Filters the grid paths based on which have change.
fn filter_paths(
    grids_dir: &Path,
    current_paths: &GridImageCache,
    original_paths: &GridImageCache,
    shortcut_icons: &Map<String, Value>,
) -> Result<Vec<ChangedPath>, String> {
    let mut res: Vec<ChangedPath> = Vec::new();

    for (appid, grids_map) in current_paths {
        for (grid_type, source_path) in grids_map {
            let old_path = original_paths
                .get(appid)
                .and_then(|grids| grids.get(grid_type))
                .map(String::as_str)
                .unwrap_or("");

            if comparable_path(source_path) == comparable_path(old_path) {
                continue;
            }

            let target_path = if source_path == REMOVE {
                REMOVE.to_owned()
            } else if grid_type == "Icon" && !shortcut_icons.contains_key(appid) {
                // ? Icons of Steam games can only replace the one in the library cache.
                if old_path.is_empty() {
                    REMOVE.to_owned()
                } else {
                    old_path.replace("\\", "/")
                }
            } else {
                grids_dir
                    .join(get_grid_filename(appid, grid_type, source_path)?)
                    .to_string_lossy()
                    .replace("\\", "/")
            };

            res.push(ChangedPath {
                appId: appid.to_owned(),
                gridType: grid_type.to_owned(),
                oldPath: old_path.replace("\\", "/"),
                targetPath: target_path,
                sourcePath: source_path.replace("\\", "/"),
                originalPath: String::new(),
            });
        }
    }

    return Ok(res);
}

/// Copies all new images next to their targets, without touching any existing image.
fn stage_images(changed_paths: &[ChangedPath]) -> Result<Vec<(PathBuf, &ChangedPath)>, String> {
    let mut staged: Vec<(PathBuf, &ChangedPath)> = Vec::new();

    for changed_path in changed_paths {
        let (source, target) = (&changed_path.sourcePath, &changed_path.targetPath);

        if target == REMOVE || comparable_path(source) == comparable_path(target) {
            continue;
        }

        let temp_path = with_suffix(target, ".sarm-tmp");
        let copy_res = match Path::new(target).parent() {
            Some(parent) => fs::create_dir_all(parent).and_then(|_| fs::copy(source, &temp_path)),
            None => Err(io::ErrorKind::InvalidInput.into()),
        };
        staged.push((temp_path, changed_path));

        let error = match copy_res {
            Ok(0) => "file is empty".to_owned(),
            Ok(_) => continue,
            Err(err) => err.to_string(),
        };

        for (temp_path, _) in &staged {
            let _ = fs::remove_file(temp_path);
        }

        return Err(format!("Failed to copy {} to {}: {}", source, target, error));
    }

    return Ok(staged);
}

/// Keeps the original icon of a Steam game. An empty file means that there was none.
fn back_up_original(target: &str, backup_path: &Path) -> io::Result<()> {
    if Path::new(target).exists() {
        return fs::copy(target, backup_path).map(|_| ());
    }
    return fs::File::create(backup_path).map(|_| ());
}

/// Moves an image over the icon of a Steam game. The original one is kept.
pub fn replace_steam_icon(temp_path: &Path, target: &str) -> io::Result<()> {
    let backup_path = original_backup_path(target);
    let needs_backup = !backup_path.exists();
    let backup_res = if needs_backup {
        back_up_original(target, &backup_path)
    } else {
        Ok(())
    };

    let res = backup_res.and_then(|_| fs::rename(temp_path, target));
    if res.is_err() && needs_backup {
        let _ = fs::remove_file(&backup_path);
    }
    return res;
}

/// Brings back the original icon of a Steam game.
fn restore_original(target: &str, backup_path: &Path) -> io::Result<()> {
    if fs::metadata(backup_path)?.len() > 0 {
        return fs::rename(backup_path, target);
    }
    // ? Steam downloads missing icons again.
    remove_if_exists(Path::new(target))?;
    return remove_if_exists(backup_path);
}

/// Removes other images of the same game and type, Steam and the next start might show them instead.
fn remove_other_images(changed_paths: &[&ChangedPath], targets: &[String], grids_dir: &Path) {
    let changed_grids: Vec<(String, String)> = changed_paths
        .iter()
        // ? Icons of Steam games aren't located in this folder.
        .filter(|path| {
            path.gridType != "Icon"
                || is_in_dir(&path.targetPath, grids_dir)
                || is_in_dir(&path.oldPath, grids_dir)
        })
        .filter_map(|path| get_grid_filename(&path.appId, &path.gridType, "image.png").ok())
        .filter_map(|name| parse_grid_name(&name))
        .map(|(id, grid_type, _)| (id, grid_type))
        .collect();

    for entry in fs::read_dir(grids_dir).into_iter().flatten().flatten() {
        let Some((id, grid_type, _)) = parse_grid_name(&entry.file_name().to_string_lossy())
        else {
            continue;
        };

        if changed_grids.contains(&(id, grid_type))
            && !targets.contains(&comparable_path(&entry.path().to_string_lossy()))
        {
            // ? The change itself is done, so this isn't an error.
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Applies the image changes. An existing image is only removed once its replacement is in place.
/// Returns the changes that were applied and the errors of all others.
fn apply_image_changes(
    changed_paths: &[ChangedPath],
    grids_dir: &Path,
) -> Result<(Vec<ChangedPath>, Vec<String>), String> {
    let mut errors: Vec<String> = Vec::new();
    let mut failed: Vec<&ChangedPath> = Vec::new();

    for (temp_path, changed_path) in stage_images(changed_paths)? {
        let target = &changed_path.targetPath;
        let replace_res = if is_in_dir(target, grids_dir) {
            fs::rename(&temp_path, target)
        } else {
            replace_steam_icon(&temp_path, target)
        };

        if let Err(err) = replace_res {
            let _ = fs::remove_file(&temp_path);
            errors.push(format!("Failed to replace {}: {}", target, err));
            failed.push(changed_path);
        }
    }

    let targets: Vec<String> = changed_paths
        .iter()
        .map(|changed_path| comparable_path(&changed_path.targetPath))
        .collect();

    for changed_path in changed_paths {
        let old_path = &changed_path.oldPath;

        if targets.contains(&comparable_path(old_path))
            || failed.contains(&changed_path)
        {
            continue;
        }

        let backup_path = original_backup_path(old_path);
        let remove_res = if is_in_dir(old_path, grids_dir) {
            remove_if_exists(Path::new(old_path))
        } else if changed_path.sourcePath == REMOVE && !old_path.is_empty() && backup_path.exists()
        {
            restore_original(old_path, &backup_path)
        } else {
            Ok(())
        };

        if let Err(err) = remove_res {
            errors.push(format!("Failed to remove {}: {}", old_path, err));
            // ? Steam might prefer the old image if both exist. Without the new one, saving can be repeated.
            let target = &changed_path.targetPath;
            if target != REMOVE && comparable_path(target) != comparable_path(&changed_path.sourcePath)
            {
                let _ = fs::remove_file(target);
            }
            failed.push(changed_path);
        }
    }

    let applied: Vec<&ChangedPath> = changed_paths
        .iter()
        .filter(|changed_path| !failed.contains(changed_path))
        .collect();
    remove_other_images(&applied, &targets, grids_dir);
    let applied = applied.into_iter().cloned().collect();

    return Ok((applied, errors));
}

/// Writes or removes the logo position configs.
fn apply_logo_positions(
    logo_positions: &Map<String, Value>,
    grids_dir: &Path,
) -> Result<(), String> {
    for (appid, logo_position) in logo_positions {
        let config_path: PathBuf = grids_dir.join(format!("{}.json", appid));

        let res = match logo_position.as_str() {
            Some(REMOVE) => remove_if_exists(&config_path),
            Some(contents) => fs::write(&config_path, contents),
            None => Err(io::ErrorKind::InvalidData.into()),
        };

        res.map_err(|err| format!("Failed to save logo position of {}: {}", appid, err))?;
    }

    return Ok(());
}

/// Gets the new icon of every shortcut whose icon was changed.
fn get_changed_shortcut_icons(
    changed_paths: &[ChangedPath],
    shortcut_icons: &Map<String, Value>,
    original_shortcut_icons: &Map<String, Value>,
) -> HashMap<String, String> {
    let mut changed_icons: HashMap<String, String> = HashMap::new();

    for (appid, icon) in shortcut_icons {
        let icon = icon.as_str().unwrap_or("");
        let original_icon = original_shortcut_icons.get(appid).and_then(Value::as_str);

        if icon != original_icon.unwrap_or("") {
            changed_icons.insert(appid.to_owned(), icon.to_owned());
        }
    }

    // ? The grid folder's copy wins, the source might get deleted later on.
    for changed_path in changed_paths {
        if changed_path.gridType == "Icon" && shortcut_icons.contains_key(&changed_path.appId) {
            let icon = if changed_path.targetPath == REMOVE {
                ""
            } else {
                changed_path.targetPath.as_str()
            };
            changed_icons.insert(changed_path.appId.to_owned(), icon.to_owned());
        }
    }

    return changed_icons;
}

/// Sets the icons in the shortcuts.vdf. Reads the current file first, since Steam might have changed it in the meantime.
fn update_shortcut_icons(
    shortcuts_path: &Path,
    changed_icons: &HashMap<String, String>,
) -> Result<(), String> {
    if !shortcuts_path.exists() {
        return Ok(());
    }

    let mut shortcuts = open_shortcuts_vdf(shortcuts_path);
    let shortcuts_map = shortcuts
        .as_object_mut()
        .ok_or("shortcuts.vdf has an unexpected format")?;

    for (_, shortcut) in shortcuts_map.iter_mut() {
        let Some(shortcut_map) = shortcut.as_object_mut() else {
            continue;
        };
        let appid = shortcut_map
            .get("appid")
            .and_then(Value::as_u64)
            .map(|appid| appid.to_string());

        if let Some(icon) = appid.and_then(|appid| changed_icons.get(&appid)) {
            shortcut_map.insert("icon".to_owned(), Value::String(icon.to_owned()));
        }
    }

    return write_shortcuts_vdf(shortcuts_path, &json!({ "shortcuts": shortcuts }));
}

#[tauri::command]
/// Applies the changes the user has made.
pub async fn save_changes(
    app_handle: AppHandle,
    steam_path: String,
    steam_active_user_id: String,
    current_art: String,
    original_art: String,
    shortcut_icons: Map<String, Value>,
    original_shortcut_icons: Map<String, Value>,
    changed_logo_positions: Map<String, Value>,
) -> String {
    let current_art_dict: GridImageCache = serde_json::from_str(current_art.as_str()).unwrap();
    let original_art_dict: GridImageCache = serde_json::from_str(original_art.as_str()).unwrap();

    let grids_dir: PathBuf = PathBuf::from(file_paths::get_grids_directory(
        &app_handle,
        steam_path.to_owned(),
        steam_active_user_id.clone(),
    ));
    let shortcuts_path: PathBuf = PathBuf::from(file_paths::get_shortcuts_path(
        &app_handle,
        steam_path,
        steam_active_user_id,
    ));

    let save_res = filter_paths(
        &grids_dir,
        &current_art_dict,
        &original_art_dict,
        &shortcut_icons,
    )
    .and_then(|changed_paths| {
        let (applied, mut errors) = apply_image_changes(&changed_paths, &grids_dir)?;

        // ? The frontend only takes over the logo positions if everything was saved.
        if errors.is_empty() {
            if let Err(err) = apply_logo_positions(&changed_logo_positions, &grids_dir) {
                errors.push(err);
            }
        }

        let mut changed_icons =
            get_changed_shortcut_icons(&applied, &shortcut_icons, &original_shortcut_icons);
        // ? The shortcut keeps its icon if the new one couldn't be copied.
        for changed_path in &changed_paths {
            if changed_path.gridType == "Icon" && !applied.contains(changed_path) {
                changed_icons.remove(&changed_path.appId);
            }
        }
        if !changed_icons.is_empty() {
            if let Err(err) = update_shortcut_icons(&shortcuts_path, &changed_icons) {
                errors.push(err);
            }
        }

        let applied = applied
            .into_iter()
            .map(|mut changed_path| {
                let old_path = &changed_path.oldPath;
                if changed_path.gridType == "Icon" && !is_in_dir(old_path, &grids_dir) {
                    changed_path.originalPath = get_original_path(old_path);
                }
                return changed_path;
            })
            .collect::<Vec<ChangedPath>>();

        return Ok((applied, errors));
    });

    match save_res {
        Ok((changed_paths, errors)) => {
            for changed_path in &changed_paths {
                logger::log_core(
                    &app_handle,
                    format!(
                        "Saved {} of {}: {} -> {}.",
                        changed_path.gridType,
                        changed_path.appId,
                        changed_path.sourcePath,
                        changed_path.targetPath
                    )
                    .as_str(),
                    0,
                );
            }

            if !errors.is_empty() {
                let message = errors.join("; ");
                logger::log_core(&app_handle, &message, 2);
                return error_response(&message, &changed_paths);
            }

            return json!(changed_paths).to_string();
        }
        Err(err) => {
            logger::log_core(&app_handle, &err, 2);
            return error_response(&err, &[]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Steam-like directory with the grids of a user.
    struct TestDir {
        root: PathBuf,
        grids: PathBuf,
    }

    impl TestDir {
        /// The path contains "grid" on purpose, the name of the folder must not matter.
        fn new(name: &str) -> TestDir {
            let root =
                std::env::temp_dir().join(format!("sarm-ingrid-{}-{}", name, std::process::id()));
            let _ = fs::remove_dir_all(&root);
            let grids = root.join("config/grid");
            fs::create_dir_all(&grids).unwrap();
            return TestDir { root, grids };
        }

        fn write(&self, name: &str, contents: &str) -> String {
            let path = self.root.join(name);
            fs::write(&path, contents).unwrap();
            return path.to_string_lossy().replace("\\", "/");
        }

        fn read(&self, name: &str) -> Option<String> {
            return fs::read_to_string(self.root.join(name)).ok();
        }

        fn save(
            &self,
            current: Value,
            original: Value,
            icons: Value,
        ) -> Result<Vec<ChangedPath>, String> {
            let current = serde_json::from_value(current).unwrap();
            let original = serde_json::from_value(original).unwrap();
            let changed =
                filter_paths(&self.grids, &current, &original, icons.as_object().unwrap())?;
            let (applied, errors) = apply_image_changes(&changed, &self.grids)?;
            assert!(errors.is_empty(), "{:?}", errors);
            return Ok(applied);
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn other_images_of_the_same_type_are_removed() {
        let dir = TestDir::new("others");
        let old = dir.write("config/grid/1p.png", "old");
        let new = dir.write("new.WEBP", "new");
        for name in ["1p.jpg", "1_hero.png", "1.json", "2p.jpg", "3p.gif", "1p.bak"] {
            dir.write(&format!("config/grid/{}", name), "other");
        }

        dir.save(
            json!({ "1": { "Capsule": "REMOVE" }, "3": { "Capsule": new } }),
            json!({ "1": { "Capsule": old }, "3": { "Capsule": "" } }),
            json!({}),
        )
        .unwrap();

        let mut names: Vec<String> = fs::read_dir(&dir.grids)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        assert_eq!(names, ["1.json", "1_hero.png", "1p.bak", "2p.jpg", "3p.jpg"]);
    }

    #[test]
    fn replaces_image_and_removes_the_old_one() {
        let dir = TestDir::new("replace");
        let old = dir.write("config/grid/1p.png", "old");
        let new = dir.write("new.webp", "new");

        let changed = dir
            .save(
                json!({ "1": { "Capsule": new } }),
                json!({ "1": { "Capsule": old } }),
                json!({}),
            )
            .unwrap();

        assert!(changed[0].targetPath.ends_with("config/grid/1p.jpg"));
        assert_eq!(dir.read("config/grid/1p.jpg").unwrap(), "new");
        assert_eq!(fs::read_dir(&dir.grids).unwrap().count(), 1);
    }

    #[test]
    fn keeps_everything_if_a_source_is_missing() {
        let dir = TestDir::new("missing");
        let old = dir.write("config/grid/1p.png", "old");
        let new = dir.write("new.png", "new");
        let missing = dir.root.join("missing.png");

        let res = dir.save(
            json!({ "1": { "Capsule": missing }, "2": { "Hero": new } }),
            json!({ "1": { "Capsule": old } }),
            json!({}),
        );

        assert!(res.unwrap_err().contains("missing.png"));
        assert_eq!(dir.read("config/grid/1p.png").unwrap(), "old");
        assert_eq!(fs::read_dir(&dir.grids).unwrap().count(), 1);
    }

    #[test]
    fn same_file_with_other_separators_is_kept() {
        let dir = TestDir::new("same");
        let old = dir.write("config/grid/1p.png", "old");
        let mixed = old.replace("grid/1p", "grid\\1p");

        // Picking the file that is already set only counts as the same path on Windows.
        if cfg!(target_os = "windows") {
            let changed = dir
                .save(
                    json!({ "1": { "Capsule": mixed } }),
                    json!({ "1": { "Capsule": old } }),
                    json!({}),
                )
                .unwrap();
            assert!(changed.is_empty());
        }

        assert_eq!(dir.read("config/grid/1p.png").unwrap(), "old");
    }

    #[test]
    fn image_of_another_change_can_be_the_source() {
        let dir = TestDir::new("swap");
        let capsule = dir.write("config/grid/1p.png", "capsule");
        let hero = dir.write("config/grid/1_hero.png", "hero");

        dir.save(
            json!({ "1": { "Capsule": hero, "Hero": capsule } }),
            json!({ "1": { "Capsule": capsule, "Hero": hero } }),
            json!({}),
        )
        .unwrap();

        assert_eq!(dir.read("config/grid/1p.png").unwrap(), "hero");
        assert_eq!(dir.read("config/grid/1_hero.png").unwrap(), "capsule");
    }

    #[test]
    fn missing_old_image_is_no_error_and_library_cache_stays() {
        let dir = TestDir::new("gone");
        let cached = dir.write("library_600x900.jpg", "original");
        let new = dir.write("new.png", "new");
        let gone = dir.grids.join("1_hero.png");

        dir.save(
            json!({ "1": { "Capsule": "REMOVE", "Hero": new }, "2": { "Hero": "REMOVE" } }),
            json!({ "1": { "Capsule": cached, "Hero": gone }, "2": { "Hero": gone } }),
            json!({}),
        )
        .unwrap();

        assert_eq!(dir.read("library_600x900.jpg").unwrap(), "original");
        assert_eq!(dir.read("config/grid/1_hero.png").unwrap(), "new");
    }

    #[test]
    fn steam_icon_can_be_replaced_and_restored() {
        let dir = TestDir::new("icon");
        let icon = dir.write("abc.jpg", "original");
        let new = dir.write("new.png", "new");

        for source in [&new, &dir.write("newer.png", "newer")] {
            dir.save(
                json!({ "1": { "Icon": source } }),
                json!({ "1": { "Icon": icon } }),
                json!({}),
            )
            .unwrap();
        }
        assert_eq!(dir.read("abc.jpg").unwrap(), "newer");

        dir.save(
            json!({ "1": { "Icon": "REMOVE" } }),
            json!({ "1": { "Icon": icon } }),
            json!({}),
        )
        .unwrap();
        assert_eq!(dir.read("abc.jpg").unwrap(), "original");
    }

    #[test]
    fn steam_icon_that_did_not_exist_is_removed_again() {
        let dir = TestDir::new("emptyicon");
        let icon = dir
            .root
            .join("abc.jpg")
            .to_string_lossy()
            .replace("\\", "/");
        let new = dir.write("new.png", "new");

        for source in [new.as_str(), REMOVE] {
            dir.save(
                json!({ "1": { "Icon": source } }),
                json!({ "1": { "Icon": icon } }),
                json!({}),
            )
            .unwrap();
            assert_eq!(Path::new(&icon).exists(), source != REMOVE);
        }
        assert!(!original_backup_path(&icon).exists());
    }

    #[test]
    fn applied_changes_are_reported_if_another_one_fails() {
        let dir = TestDir::new("partial");
        let old = dir.write("config/grid/1p.png", "old");
        let new = dir.write("new.jpg", "new");
        // A folder with the name of the target can't be replaced by a file.
        fs::create_dir_all(dir.grids.join("2_hero.jpg/x")).unwrap();

        let changed = filter_paths(
            &dir.grids,
            &serde_json::from_value(json!({ "1": { "Capsule": new }, "2": { "Hero": new } }))
                .unwrap(),
            &serde_json::from_value(json!({ "1": { "Capsule": old } })).unwrap(),
            &Map::new(),
        )
        .unwrap();
        let (applied, errors) = apply_image_changes(&changed, &dir.grids).unwrap();

        assert_eq!(errors.len(), 1);
        assert_eq!(applied.len(), 1);
        assert_eq!(applied[0].appId, "1");
        assert_eq!(dir.read("config/grid/1p.jpg").unwrap(), "new");
        assert!(!dir.grids.join("1p.png").exists());
    }

    #[test]
    fn new_image_is_removed_if_the_old_one_stays() {
        let dir = TestDir::new("locked");
        let new = dir.write("new.jpg", "new");
        let existing = dir.write("config/grid/2p.jpg", "chosen");

        // The second one is already in place, so it must not be removed.
        for (appid, source) in [("1", &new), ("2", &existing)] {
            // A folder can't be removed like a file.
            let old = dir.grids.join(format!("{}p.png", appid));
            fs::create_dir_all(&old).unwrap();

            let changed = filter_paths(
                &dir.grids,
                &serde_json::from_value(json!({ appid: { "Capsule": source } })).unwrap(),
                &serde_json::from_value(json!({ appid: { "Capsule": old } })).unwrap(),
                &Map::new(),
            )
            .unwrap();
            let (applied, errors) = apply_image_changes(&changed, &dir.grids).unwrap();

            assert_eq!((applied.len(), errors.len()), (0, 1));
            assert!(old.exists());
        }
        assert!(!dir.grids.join("1p.jpg").exists());
        assert_eq!(dir.read("config/grid/2p.jpg").unwrap(), "chosen");
    }

    #[test]
    fn steam_icon_without_original_is_skipped() {
        let dir = TestDir::new("noicon");
        let new = dir.write("new.png", "new");

        let changed = dir
            .save(
                json!({ "1": { "Icon": new, "Capsule": new } }),
                json!({}),
                json!({}),
            )
            .unwrap();

        let icon = changed.iter().find(|path| path.gridType == "Icon").unwrap();
        assert_eq!(icon.targetPath, REMOVE);
        assert_eq!(dir.read("config/grid/1p.png").unwrap(), "new");
    }

    #[test]
    fn removing_a_missing_logo_position_is_no_error() {
        let dir = TestDir::new("logo");
        let positions = json!({ "1": "REMOVE", "2": "{}" });

        apply_logo_positions(positions.as_object().unwrap(), &dir.grids).unwrap();
        assert_eq!(dir.read("config/grid/2.json").unwrap(), "{}");
    }

    #[test]
    fn only_changes_the_icon_of_the_current_shortcuts() {
        let dir = TestDir::new("shortcuts");
        let path = dir.root.join("shortcuts.vdf");
        let new = dir.write("new.png", "new");

        // Steam added game 3 and changed game 1 while the app was open.
        let shortcuts = json!({
            "0": { "appid": 1, "icon": "old.png", "LaunchOptions": "-new" },
            "1": { "appid": 2, "icon": "keep.png" },
            "2": { "appid": 3, "icon": "" },
            "3": { "appid": 4, "icon": "remove.png" },
        });
        write_shortcuts_vdf(&path, &json!({ "shortcuts": shortcuts })).unwrap();

        let icons = json!({ "1": new, "2": "keep.png", "4": "" });
        let original = json!({ "1": "old.png", "2": "keep.png", "4": "remove.png" });
        let changed = dir
            .save(
                json!({ "1": { "Icon": new }, "4": { "Icon": "REMOVE" } }),
                json!({}),
                icons.clone(),
            )
            .unwrap();
        let changed_icons = get_changed_shortcut_icons(
            &changed,
            icons.as_object().unwrap(),
            original.as_object().unwrap(),
        );
        update_shortcut_icons(&path, &changed_icons).unwrap();

        let mut expected = shortcuts;
        let grid_icon = dir.grids.join("1_icon.jpg");
        expected["0"]["icon"] = json!(grid_icon.to_string_lossy().replace("\\", "/"));
        expected["3"]["icon"] = json!("");
        assert_eq!(open_shortcuts_vdf(&path), expected);
    }
}
