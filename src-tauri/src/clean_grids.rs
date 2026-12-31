use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use serde_json::json;
use tauri::AppHandle;

use crate::{
    steam::local_files::file_paths, utils::logger, zip_controller::parse_grid_name,
};

#[derive(Clone, serde::Serialize)]
#[allow(non_snake_case)]
struct CleanConflicts {
    fileAName: String,
    fileAPath: String,
    fileBName: String,
    fileBPath: String,
    appid: String,
    gridType: String,
}

#[tauri::command]
/// Removes grids that are no longer needed.
pub async fn clean_grids(
    app_handle: AppHandle,
    steam_path: String,
    steam_active_user_id: String,
    preset: String,
    all_appids: String,
    selected_game_ids: String,
) -> String {
    logger::log_core(
        &app_handle,
        format!("Starting {} grid cleaning.", preset).as_str(),
        0,
    );

    let appids_arr: Vec<String> = serde_json::from_str(all_appids.as_str())
        .expect("Should have been able to deserialize appids array.");
    let game_ids_arr: Vec<String> = serde_json::from_str(selected_game_ids.as_str())
        .expect("Should have been able to deserialize selected appids array.");

    let grids_dir_path: String =
        file_paths::get_grids_directory(&app_handle, steam_path, steam_active_user_id);

    let clean_res = if preset == "clean" {
        clean_unknown_apps(Path::new(&grids_dir_path), &appids_arr)
    } else {
        clean_selected_apps(Path::new(&grids_dir_path), &game_ids_arr).map(|_| Vec::new())
    };

    if let Err(err) = clean_res {
        logger::log_core(&app_handle, &err, 2);
        return json!({ "error": err }).to_string();
    }
    let conflicts = clean_res.unwrap();

    logger::log_core(
        &app_handle,
        format!("{} grid cleaning complete.", preset).as_str(),
        0,
    );

    return serde_json::to_string(&conflicts)
        .expect("Should have been able to serialize conflict array.");
}

/// Lists the grids in the folder as (path, file name, app id, grid type). Other files are left out.
fn list_grids(grids_dir: &Path) -> Result<Vec<(PathBuf, String, String, String)>, String> {
    let mut grids = Vec::new();

    for dir_entry in fs::read_dir(grids_dir).map_err(|err| err.to_string())? {
        let entry = dir_entry.map_err(|err| err.to_string())?;
        let filename = entry.file_name().to_string_lossy().to_string();

        if !entry.file_type().is_ok_and(|file_type| file_type.is_file()) {
            continue;
        }

        if let Some((id, grid_type, _)) = parse_grid_name(&filename) {
            grids.push((entry.path(), filename, id, grid_type));
        }
    }

    return Ok(grids);
}

/// Removes all files. A file that can't be removed doesn't stop the others.
fn remove_files<'a>(paths: impl Iterator<Item = &'a PathBuf>) -> Result<(), String> {
    let errors: Vec<String> = paths
        .filter_map(|path| {
            fs::remove_file(path)
                .err()
                .map(|err| format!("Failed to delete {}: {}", path.display(), err))
        })
        .collect();

    if errors.is_empty() {
        return Ok(());
    }

    return Err(errors.join("; "));
}

/// Removes the grids of all selected apps.
fn clean_selected_apps(grids_dir: &Path, selected_appids: &[String]) -> Result<(), String> {
    let grids = list_grids(grids_dir)?;

    return remove_files(
        grids
            .iter()
            .filter(|(_, _, id, _)| selected_appids.contains(id))
            .map(|(path, _, _, _)| path),
    );
}

/// Removes the grids of all apps that aren't known, and finds apps with multiple grids of the same type.
fn clean_unknown_apps(
    grids_dir: &Path,
    known_appids: &[String],
) -> Result<Vec<CleanConflicts>, String> {
    // ? Without any apps, every grid would get deleted.
    if known_appids.is_empty() {
        return Err("The list of games is empty.".to_owned());
    }

    let (known, unknown): (Vec<_>, Vec<_>) = list_grids(grids_dir)?
        .into_iter()
        .partition(|(_, _, id, _)| known_appids.contains(id));

    remove_files(unknown.iter().map(|(path, _, _, _)| path))?;

    let mut found_grids: HashMap<(String, String), (String, String)> = HashMap::new();
    let mut conflicts: Vec<CleanConflicts> = Vec::new();

    for (path, filename, id, grid_type) in known {
        let path_str = path.to_string_lossy().to_string();

        match found_grids.get(&(id.clone(), grid_type.clone())) {
            Some((other_filename, other_path)) => conflicts.push(CleanConflicts {
                fileAPath: other_path.to_owned(),
                fileAName: other_filename.to_owned(),
                fileBPath: path_str,
                fileBName: filename,
                appid: id,
                gridType: grid_type,
            }),
            None => {
                found_grids.insert((id, grid_type), (filename, path_str));
            }
        }
    }

    return Ok(conflicts);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir(name: &str, files: &[&str]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sarm-clean-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for file in files {
            fs::write(dir.join(file), file).unwrap();
        }
        return dir;
    }

    #[test]
    fn removes_only_grids_of_unknown_apps() {
        let dir = test_dir(
            "unknown",
            &["1p.png", "1p.jpg", "1.json", "2p.png", "notes.txt", "README"],
        );

        let conflicts = clean_unknown_apps(&dir, &["1".to_owned()]).unwrap();

        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].gridType, "capsule");
        assert!(!dir.join("2p.png").exists());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 5);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn empty_game_list_removes_nothing() {
        let dir = test_dir("empty", &["1p.png"]);

        assert!(clean_unknown_apps(&dir, &[]).is_err());
        assert!(dir.join("1p.png").exists());

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn removes_selected_apps() {
        let dir = test_dir("selected", &["1p.png", "1_hero.png", "2p.png"]);

        clean_selected_apps(&dir, &["1".to_owned()]).unwrap();
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        assert!(dir.join("2p.png").exists());

        fs::remove_dir_all(dir).unwrap();
    }
}
