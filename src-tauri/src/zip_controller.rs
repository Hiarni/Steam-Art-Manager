use crate::{logger, steam::local_files::file_paths};

use std::{
    error::Error,
    fs::{self, File, read_dir},
    io::{self, BufReader, Read},
    path::{Path, PathBuf},
};

use serde_json::{Map, Value};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;
use zip::{self, write::SimpleFileOptions};

use home::home_dir;

/// The largest file that is imported from a zip.
const MAX_IMPORT_SIZE: u64 = 200 * 1024 * 1024;

/// The file types that are imported from a zip.
const IMAGE_EXTENSIONS: [&str; 8] = ["png", "jpg", "jpeg", "webp", "webm", "gif", "ico", "tga"];

/// Gets the app id, grid type and file extension from the name of a grid file.
/// Returns None for all files that don't belong to Steam's grids.
pub fn parse_grid_name(grid_name: &str) -> Option<(String, String, String)> {
    let (name, extension) = grid_name.rsplit_once('.')?;

    let (id, grid_type) = if let Some((id, grid_type)) = name.split_once('_') {
        if !["hero", "logo", "icon"].contains(&grid_type) {
            return None;
        }
        (id, grid_type)
    } else if let Some(id) = name.strip_suffix('p') {
        (id, "capsule")
    } else if extension == "json" {
        (name, "logoposition")
    } else {
        (name, "widecapsule")
    };

    if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    return Some((id.to_owned(), grid_type.to_owned(), extension.to_owned()));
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
    let (id, grid_type, extension) = parse_grid_name(&grid_name)?;

    if grid_type != "logoposition"
        && !IMAGE_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
    {
        return None;
    }

    return Some((platform.to_owned(), id, grid_name));
}

/// Writes all grids to a zip file. Returns the number of entries and of the skipped files.
fn write_grids_zip(
    grids_dir_path: &Path,
    zip_file: File,
    platform_id_map: &Map<String, Value>,
    id_name_map: &Map<String, Value>,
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

    zip_writer.finish()?.sync_all()?;

    return Ok((num_entries, num_skipped));
}

/// Generates a Grids zip file export. An existing file is only replaced if the export succeeded.
fn generate_grids_zip(
    grids_dir_path: &Path,
    zip_file_path: &Path,
    platform_id_map: &Map<String, Value>,
    id_name_map: &Map<String, Value>,
) -> Result<(usize, usize), Box<dyn Error>> {
    let mut temp_name = zip_file_path.as_os_str().to_owned();
    temp_name.push(".part");
    let temp_path = PathBuf::from(temp_name);

    let result = File::create(&temp_path)
        .map_err(Box::from)
        .and_then(|file| write_grids_zip(grids_dir_path, file, platform_id_map, id_name_map))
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

/// Sets the users grids from a Grids zip file. Returns the number of imported grids, the new shortcut icons and
/// the errors of old images that couldn't be removed.
fn set_grids_from_zip(
    grids_dir_path: &Path,
    zip_file_path: &Path,
    name_id_map: &Map<String, Value>,
) -> Result<(usize, Map<String, Value>, Vec<String>), Box<dyn Error>> {
    let mut icon_map: Map<String, Value> = Map::new();
    let mut imported_files: Vec<String> = Vec::new();

    let mut zip_reader = zip::ZipArchive::new(BufReader::new(File::open(zip_file_path)?))?;

    for i in 0..zip_reader.len() {
        let mut zip_file = zip_reader.by_index(i)?;

        if !zip_file.is_file() || zip_file.size() > MAX_IMPORT_SIZE {
            continue;
        }

        let Some((platform, appid, file_name)) = get_import_grid_name(zip_file.name(), name_id_map)
        else {
            continue;
        };

        let dest_path = grids_dir_path.join(&file_name);
        let temp_path = grids_dir_path.join(format!("{}.sarm-tmp", file_name));

        let write_res = File::create(&temp_path)
            .and_then(|mut file| {
                io::copy(&mut (&mut zip_file).take(MAX_IMPORT_SIZE), &mut file)
            })
            .and_then(|_| fs::rename(&temp_path, &dest_path));

        if let Err(err) = write_res {
            let _ = fs::remove_file(&temp_path);
            return Err(err.into());
        }

        // ? Files without a platform might belong to a shortcut, the frontend knows which ones do.
        if platform != "steam" && file_name.contains("_icon") {
            icon_map.insert(
                appid,
                Value::String(dest_path.to_string_lossy().replace("\\", "/")),
            );
        }
        imported_files.push(file_name);
    }

    let errors = remove_replaced_grids(grids_dir_path, &imported_files);

    return Ok((imported_files.len(), icon_map, errors));
}

#[tauri::command]
/// Exports the users grids to a Grids zip file.
/// Returns the number of images that don't belong to any known game, or null if it was cancelled.
pub async fn export_grids_to_zip(
    app_handle: AppHandle,
    steam_path: String,
    steam_active_user_id: String,
    platform_id_map: Map<String, Value>,
    id_name_map: Map<String, Value>,
    title: String,
) -> Result<Option<usize>, String> {
    let file_dialog = app_handle
        .dialog()
        .file()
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
pub async fn import_grids_from_zip(
    app_handle: AppHandle,
    steam_path: String,
    steam_active_user_id: String,
    name_id_map: Map<String, Value>,
    title: String,
) -> Result<(bool, Map<String, Value>), String> {
    let file_dialog = app_handle
        .dialog()
        .file()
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
            set_grids_from_zip(Path::new(&grids_dir_path), zip_path, &name_id_map)
                .map_err(|err| err.to_string());

        match import_res {
            Ok((num_imported, icon_map, errors)) => {
                for error in errors {
                    logger::log_core(&app_handle, &error, 1);
                }
                logger::log_core(
                    &app_handle,
                    format!("Successfully imported {} grids.", num_imported).as_str(),
                    0,
                );
                if num_imported == 0 {
                    return Err("The zip file contains no grids.".to_owned());
                }
                return Ok((true, icon_map));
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
    return Ok((false, Map::new()));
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
        )
        .unwrap();
        assert_eq!(num_exported, (3, 1));

        let (num_imported, icons, _) = set_grids_from_zip(
            &dir.join("other"),
            &zip_path,
            json!({ name: "77" }).as_object().unwrap(),
        )
        .unwrap();

        assert_eq!(num_imported, 3);
        assert_eq!(
            file_names(&dir.join("other")),
            ["10p.png", "77.json", "77_icon.jpg"]
        );
        assert!(icons["77"].as_str().unwrap().ends_with("77_icon.jpg"));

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
            let res = generate_grids_zip(&dir.join(grids_dir), &zip_path, &Map::new(), &Map::new());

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

        let (_, icons, errors) = set_grids_from_zip(&grids, &zip_path, &Map::new()).unwrap();
        assert!(icons["77"].as_str().unwrap().ends_with("77_icon.png"));
        assert_eq!(errors.len(), 1);
        fs::remove_dir(grids.join("10p.gif")).unwrap();
        assert_eq!(
            file_names(&grids),
            ["10.json", "10_hero.png", "10p.jpg", "11p.png", "77_icon.png"]
        );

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

        let (num_imported, _, _) =
            set_grids_from_zip(&dir.join("other"), &zip_path, &Map::new()).unwrap();
        assert_eq!(num_imported, 1);
        assert_eq!(file_names(&dir.join("other")), ["1p.png"]);

        fs::remove_dir_all(dir).unwrap();
    }
}
