use crate::logger;
use crate::steam::local_files::file_paths;
use crate::types::GRID_CACHE_TYPES;
use crate::types::GridInfo;
use crate::types::LIBRARY_CACHE_TYPES;
use crate::zip_controller::parse_grid_name;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::fs::DirEntry;
use std::path::PathBuf;

use serde_json::{Map, Value};
use tauri::AppHandle;

/// Adds a grid_cache file to the cache.
fn add_grid_file_to_cache(
    app_handle: &AppHandle,
    entry: DirEntry,
    filename: &str,
    shortcut_ids: &Vec<String>,
    cache_data: &mut Map<String, Value>,
    logo_configs: &mut Vec<String>,
) {
    if filename.ends_with(".json") {
        let file_path = entry.path();
        logo_configs.push(file_path.to_string_lossy().to_string());
        return;
    }

    let Some((app_id, grid_type, _)) = parse_grid_name(filename) else {
        logger::log_core(app_handle, &format!("Skipping {}.", filename), 1);
        return;
    };

    let grid_type_key = GRID_CACHE_TYPES.get(&grid_type);
    if grid_type_key.is_some()
        && (!grid_type.eq_ignore_ascii_case("icon") || shortcut_ids.contains(&app_id))
    {
        let type_key = grid_type_key.unwrap().to_owned();
        let mut cache_entry = Map::new();

        let file_path = entry.path();
        let path_str = file_path.to_str().unwrap().to_owned();

        if cache_data.contains_key(&app_id) {
            let entry = cache_data.get_mut(&app_id).unwrap();
            cache_entry = entry.as_object().unwrap().to_owned();
        }

        cache_entry.insert(type_key.to_owned(), Value::String(path_str));

        cache_data.insert(app_id, Value::Object(cache_entry));
    }
}

/// Filters the user's grids dir.
async fn filter_grids_dir(
    app_handle: &AppHandle,
    steam_path: String,
    steam_active_user_id: String,
    shortcut_ids: &Vec<String>,
) -> (Map<String, Value>, Vec<String>) {
    let mut cache_data: Map<String, Value> = Map::new();
    let mut logo_configs: Vec<String> = vec![];

    let grids_dir = file_paths::get_grids_directory(app_handle, steam_path, steam_active_user_id);

    let contents_res = fs::read_dir(grids_dir);
    if contents_res.is_err() {
        let err = contents_res.err().unwrap();
        let message = format!("Error reading grids directory. error: {}", err.to_string());

        logger::log_core(app_handle, &message, 2);

        return (cache_data, logo_configs);
    }

    let contents = contents_res.unwrap();

    for entry_res in contents {
        let entry = entry_res.unwrap();

        let file_type = entry
            .file_type()
            .expect("Couldn't get grid cache dir entry's file type.");
        let filename = entry.file_name().to_string_lossy().to_string();

        if file_type.is_dir() {
            continue;
        }

        add_grid_file_to_cache(
            &app_handle,
            entry,
            &filename,
            shortcut_ids,
            &mut cache_data,
            &mut logo_configs,
        );
    }

    return (cache_data, logo_configs);
}

/// Adds a librarycache file to the cache.
fn add_library_file_to_cache(
    file_path: PathBuf,
    app_id: &str,
    grid_type: &str,
    grid_cache_data: &mut Map<String, Value>,
    unfiltered_cache: &mut Map<String, Value>,
) {
    let grid_type_key = LIBRARY_CACHE_TYPES.get(&grid_type);
    if grid_type_key.is_some() {
        let type_key = grid_type_key.unwrap().to_owned();
        let mut library_cache_entry = Map::new();
        let mut grid_cache_entry = Map::new();

        let path_str = file_path
            .to_str()
            .expect("Couldn't convert logo_config path to str")
            .to_owned();

        if unfiltered_cache.contains_key(app_id) {
            let entry = unfiltered_cache.get_mut(app_id).unwrap();
            library_cache_entry = entry.as_object().unwrap().to_owned();
        }
        if grid_cache_data.contains_key(app_id) {
            let entry = grid_cache_data.get_mut(app_id).unwrap();
            grid_cache_entry = entry.as_object().unwrap().to_owned();
        }

        // ? A replaced icon has the same path as the original one, only its backup tells the difference.
        let backup_path = format!("{}.sarm-original", path_str);
        let original_path = match fs::metadata(&backup_path) {
            Ok(metadata) if metadata.len() == 0 => String::new(),
            Ok(_) => backup_path,
            Err(_) => path_str.clone(),
        };

        library_cache_entry.insert(type_key.to_owned(), Value::String(original_path));
        if !grid_cache_entry.contains_key(type_key) {
            grid_cache_entry.insert(type_key.to_owned(), Value::String(path_str));
        }

        unfiltered_cache.insert(app_id.to_string(), Value::Object(library_cache_entry));
        grid_cache_data.insert(app_id.to_string(), Value::Object(grid_cache_entry));
    }
}

/// Adds a librarycache folder to the cache.
fn add_library_folder_to_cache(
    parent_path: PathBuf,
    entry: DirEntry,
    dirname: &str,
    grid_info: &GridInfo,
    grid_cache_data: &mut Map<String, Value>,
    unfiltered_cache: &mut Map<String, Value>,
) {
    let app_id = dirname;

    let dir_path = parent_path.join(entry.path());

    if grid_info.capsule != "".to_string() {
        add_library_file_to_cache(
            dir_path.join(&grid_info.capsule),
            &app_id,
            "library_600x900",
            grid_cache_data,
            unfiltered_cache,
        );
    }

    if grid_info.wideCapsule != "".to_string() {
        add_library_file_to_cache(
            dir_path.join(&grid_info.wideCapsule),
            &app_id,
            "library_header",
            grid_cache_data,
            unfiltered_cache,
        );
    }

    if grid_info.hero != "".to_string() {
        add_library_file_to_cache(
            dir_path.join(&grid_info.hero),
            &app_id,
            "library_hero",
            grid_cache_data,
            unfiltered_cache,
        );
    }

    if grid_info.logo != "".to_string() {
        add_library_file_to_cache(
            dir_path.join(&grid_info.logo),
            &app_id,
            "logo",
            grid_cache_data,
            unfiltered_cache,
        );
    }

    if grid_info.icon != "".to_string() {
        add_library_file_to_cache(
            dir_path.join(&grid_info.icon),
            &app_id,
            "icon",
            grid_cache_data,
            unfiltered_cache,
        );
    }
}

/// Filters the user's library cache dir.
async fn filter_library_dir(
    app_handle: &AppHandle,
    steam_path: String,
    steam_apps: &HashMap<String, Option<GridInfo>>,
    grid_cache_data: &mut Map<String, Value>,
) -> Map<String, Value> {
    let mut unfiltered_cache: Map<String, Value> = Map::new();

    let library_dir = file_paths::get_library_cache_directory(app_handle, steam_path);

    let contents_res = fs::read_dir(&library_dir);
    if contents_res.is_err() {
        let err = contents_res.err().unwrap();
        let message = format!(
            "Error reading library directory. error: {}",
            err.to_string()
        );

        logger::log_core(app_handle, &message, 2);

        return unfiltered_cache;
    }

    let contents = contents_res.unwrap();

    for entry_res in contents {
        let entry = entry_res.unwrap();

        let file_type = entry
            .file_type()
            .expect("Couldn't get library cache dir entry's file type.");
        let filename = entry.file_name().to_string_lossy().to_string();

        if file_type.is_dir() && steam_apps.contains_key(&filename) {
            let grid_info = steam_apps.get(&filename).unwrap();

            if grid_info.is_some() {
                let info = grid_info.as_ref().unwrap();

                add_library_folder_to_cache(
                    PathBuf::from(&library_dir),
                    entry,
                    &filename,
                    info,
                    grid_cache_data,
                    &mut unfiltered_cache,
                );
            }
        }
    }

    return unfiltered_cache;
}

/// Removes all apps that only have a single image in the library cache. Images set by the user always count.
fn remove_incomplete_entries(
    grid_cache_data: &mut Map<String, Value>,
    apps_with_own_grids: &HashSet<String>,
    shortcut_ids: &[String],
) {
    grid_cache_data.retain(|app_id, entry| {
        return entry.as_object().is_some_and(|grids| grids.len() >= 2)
            || apps_with_own_grids.contains(app_id)
            || shortcut_ids.contains(app_id);
    });
}

#[tauri::command]
/// Gets the cache data for the user's grids.
pub async fn get_cache_data(
    app_handle: AppHandle,
    steam_path: String,
    steam_active_user_id: String,
    shortcut_ids: Vec<String>,
    steam_apps: HashMap<String, Option<GridInfo>>,
) -> (Map<String, Value>, Map<String, Value>, Vec<String>) {
    logger::log_core(&app_handle, "Loading Grids Cache...", 0);

    let (mut grid_cache_data, logo_configs) = filter_grids_dir(
        &app_handle,
        steam_path.clone(),
        steam_active_user_id,
        &shortcut_ids,
    )
    .await;

    let apps_with_own_grids: HashSet<String> = grid_cache_data.keys().cloned().collect();

    let unfiltered_cache =
        filter_library_dir(&app_handle, steam_path, &steam_apps, &mut grid_cache_data).await;

    remove_incomplete_entries(&mut grid_cache_data, &apps_with_own_grids, &shortcut_ids);

    logger::log_core(
        &app_handle,
        format!("Loaded grids for {} apps.", grid_cache_data.len()).as_str(),
        0,
    );

    return (unfiltered_cache, grid_cache_data, logo_configs);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn games_with_a_single_own_image_are_kept() {
        let mut cache = json!({
            "1": { "Capsule": "1p.png" },
            "2": { "Icon": "abc.jpg" },
            "3": { "Icon": "abc.jpg", "Hero": "hero.jpg" },
            "4": {},
        })
        .as_object()
        .unwrap()
        .to_owned();

        remove_incomplete_entries(
            &mut cache,
            &HashSet::from(["1".to_owned()]),
            &["4".to_owned()],
        );
        assert_eq!(cache.keys().collect::<Vec<_>>(), ["1", "3", "4"]);
    }

    #[test]
    fn replaced_icons_differ_from_the_original() {
        let dir = std::env::temp_dir().join(format!("sarm-loader-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let icon = dir.join("abc.jpg");
        let backup = dir.join("abc.jpg.sarm-original");
        let mut original_of = || {
            let (mut grids, mut unfiltered) = (Map::new(), Map::new());
            add_library_file_to_cache(icon.clone(), "1", "icon", &mut grids, &mut unfiltered);
            assert_eq!(grids["1"]["Icon"], icon.to_str().unwrap());
            return unfiltered["1"]["Icon"].as_str().unwrap().to_owned();
        };

        assert_eq!(original_of(), icon.to_str().unwrap());
        fs::write(&backup, "").unwrap();
        assert_eq!(original_of(), "");
        fs::write(&backup, "original").unwrap();
        assert_eq!(original_of(), backup.to_str().unwrap());

        fs::remove_dir_all(dir).unwrap();
    }
}
