use super::file_paths::{
    get_appinfo_path, get_libraryfolders_path, get_localconfig_path, get_shortcuts_path,
};
use crate::logger;
use new_vdf_parser::shortcuts_vdf_parser::open_shortcuts_vdf;
use new_vdf_parser::{
    appinfo_shards_parser::read_appinfo_shards, appinfo_vdf_parser::open_appinfo_vdf,
};
use steam_vdf_parser::parse_text;

use std::fs;
use std::path::PathBuf;

use keyvalues_parser::{Vdf, parse};
use serde_json::{Map, Value, json};

use tauri::AppHandle;

/// Reads the steam users from the contents of loginusers.vdf.
fn read_steam_users(contents: &str) -> Map<String, Value> {
    let mut steam_users: Map<String, Value> = Map::new();

    let vdf = match parse(contents).map(Vdf::from) {
        Ok(vdf) => vdf,
        Err(_) => return steam_users,
    };
    let Some(users) = vdf.value.get_obj() else {
        return steam_users;
    };

    for (id_64, blocks) in users.iter() {
        let id_32 = id_64
            .parse::<u64>()
            .ok()
            .and_then(|id| id.checked_sub(76561197960265728));
        let user_block = blocks.first().and_then(|block| block.get_obj());

        if let (Some(id_32), Some(user_block)) = (id_32, user_block) {
            let mut steam_user: Map<String, Value> = Map::new();

            for (key, values) in user_block.iter() {
                if let Some(value) = values.first().and_then(|value| value.get_str()) {
                    steam_user.insert(key.to_string(), Value::String(value.to_owned()));
                }
            }

            steam_user.insert("id64".to_owned(), Value::String(id_64.to_string()));
            steam_user.insert("id32".to_owned(), Value::String(id_32.to_string()));
            steam_users.insert(id_64.to_string(), Value::Object(steam_user));
        }
    }

    return steam_users;
}

#[tauri::command]
/// Gets all steam users that have logged in on this computer.
pub fn get_steam_users(app_handle: AppHandle, steam_path: String) -> String {
    logger::log_core(
        &app_handle,
        "Checking config/loginusers.vdf for current user info.",
        0,
    );

    let loginusers_path = PathBuf::from(steam_path).join("config/loginusers.vdf");
    let contents = fs::read(loginusers_path).unwrap_or_default();
    let steam_users = read_steam_users(&String::from_utf8_lossy(&contents));

    logger::log_core(
        &app_handle,
        format!("Loaded {} steam users.", steam_users.len()).as_str(),
        0,
    );

    return serde_json::to_string(&steam_users).unwrap();
}

#[tauri::command]
/// Reads the user's appinfo.vdf file.
pub async fn read_appinfo_vdf(app_handle: AppHandle, steam_path: String) -> String {
    let appinfo_path: PathBuf = PathBuf::from(get_appinfo_path(&app_handle, steam_path));

    let appinfo_vdf: Map<String, Value> = if appinfo_path.is_file() {
        open_appinfo_vdf(&appinfo_path, Some(false))
            .expect("Should have been able to read monolithic appinfo files.")
    } else {
        read_appinfo_shards(&appinfo_path.with_extension(""), Some(false))
            .expect("Should have been able to read sharded appinfo files.")
    };

    return serde_json::to_string(&appinfo_vdf)
        .expect("Should have been able to serialize AppInfo vdf to string.");
}

#[tauri::command]
/// Reads the user's shortcuts.vdf file.
pub async fn read_shortcuts_vdf(
    app_handle: AppHandle,
    steam_path: String,
    steam_active_user_id: String,
) -> String {
    let shortcuts_path = PathBuf::from(get_shortcuts_path(
        &app_handle,
        steam_path,
        steam_active_user_id,
    ));

    if shortcuts_path.as_path().exists() {
        logger::log_core(&app_handle, "shortcuts.vdf exists, reading...", 0);
        let shortcuts_array = open_shortcuts_vdf(&shortcuts_path);
        return serde_json::to_string(&shortcuts_array)
            .expect("Should have been able to serialize Shortcuts vdf to string.");
    } else {
        logger::log_core(&app_handle, "shortcuts.vdf does not exist.", 0);
        return "{}".to_owned();
    }
}

fn get_apps_dict_from_vdf(vdf: steam_vdf_parser::Vdf<'_>) -> Option<steam_vdf_parser::Obj<'_>> {
    let mut software_dict_res = vdf.get_obj(&["Software"]);
    if software_dict_res.is_none() {
        software_dict_res = vdf.get_obj(&["software"]);
        if software_dict_res.is_none() {
            return None;
        }
    }

    let software_dict = software_dict_res.expect("Software key was some, should have been fine.");

    let mut valve_dict_res = software_dict.get("Valve");
    if valve_dict_res.is_none() {
        valve_dict_res = software_dict.get("valve");
        if valve_dict_res.is_none() {
            return None;
        }
    }

    let valve_dict = valve_dict_res.expect("Valve key was some, should have been fine.");

    let mut steam_dict_res = valve_dict.get("Steam");
    if steam_dict_res.is_none() {
        steam_dict_res = valve_dict.get("steam");
        if steam_dict_res.is_none() {
            return None;
        }
    }

    let steam_dict = steam_dict_res.expect("Steam key was some, should have been fine.");

    let mut apps_dict_res = steam_dict.get("Apps");
    if apps_dict_res.is_none() {
        apps_dict_res = steam_dict.get("apps");
        if apps_dict_res.is_none() {
            return None;
        }
    }

    let apps_dict = apps_dict_res.expect("Apps key was some, should have been fine.");
    let owned = apps_dict
        .as_obj()
        .expect("Should have been able to get apps as obj.");

    return Some(owned.clone());
}

#[tauri::command]
/// Reads the user's localconfig.vdf file.
pub async fn read_localconfig_vdf(
    app_handle: AppHandle,
    steam_path: String,
    steam_active_user_id: String,
) -> String {
    let localconfig_path = PathBuf::from(get_localconfig_path(
        &app_handle,
        steam_path,
        steam_active_user_id,
    ));

    if localconfig_path.as_path().exists() {
        logger::log_core(&app_handle, "localconfig.vdf exists, reading...", 0);
        let localconfig_contents: String = fs::read_to_string(localconfig_path)
            .expect("localconfig.vdf should have existed.")
            .parse()
            .expect("File should have been a text file.");

        let mut data: Map<String, Value> = Map::new();

        let vdf =
            parse_text(&localconfig_contents).expect("localconfig VDF should have been parsable.");

        // Path-based access
        let Some(apps_dict) = get_apps_dict_from_vdf(vdf) else {
            logger::log_core(&app_handle, "localconfig.vdf does not contain any apps.", 0);
            return "{}".to_owned();
        };

        for (key, value) in apps_dict.iter() {
            let mut map_value = Map::new();

            let last_played_res = value.get_str(&["LastPlayed"]);
            if last_played_res.is_some() {
                let last_played = last_played_res.unwrap();
                map_value.insert(
                    String::from("lastPlayed"),
                    Value::String(last_played.to_owned()),
                );
            }

            let playtime_res = value.get_str(&["Playtime"]);
            if playtime_res.is_some() {
                let playtime = playtime_res.unwrap();
                map_value.insert(String::from("playtime"), Value::String(playtime.to_owned()));
            }

            data.insert(String::from(key.clone()), Value::Object(map_value));
        }

        return serde_json::to_string(&data)
            .expect("Should have been able to serialize localconfig vdf to string.");
    } else {
        logger::log_core(&app_handle, "localconfig.vdf does not exist.", 0);
        return "{}".to_owned();
    }
}

#[tauri::command]
/// Reads the user's localconfig.vdf file.
pub async fn get_installed_appids(app_handle: AppHandle, steam_path: String) -> String {
    let libraryfolders_path = PathBuf::from(get_libraryfolders_path(&app_handle, steam_path));

    if libraryfolders_path.as_path().exists() {
        logger::log_core(&app_handle, "libraryfolders.vdf exists, reading...", 0);
        let contents = fs::read_to_string(libraryfolders_path).unwrap_or_default();
        let appids = read_installed_appids(&contents);
        if appids.is_none() {
            logger::log_core(&app_handle, "libraryfolders.vdf can't be read.", 1);
        }

        // ? It is null if the file can't be read.
        return json!(appids).to_string();
    } else {
        logger::log_core(&app_handle, "libraryfolders.vdf does not exist.", 0);
        return "[]".to_owned();
    }
}

/// Gets the ids of all apps listed in the libraryfolders.vdf.
fn read_installed_appids(contents: &str) -> Option<Vec<String>> {
    let vdf = parse(contents).map(Vdf::from).ok()?;
    let mut appids: Vec<String> = Vec::new();

    for libraries in vdf.value.get_obj()?.0.values() {
        let apps = libraries
            .first()
            .and_then(|library| library.get_obj())
            .and_then(|library| library.get("apps"))
            .and_then(|apps| apps.first())
            .and_then(|apps| apps.get_obj());

        if let Some(apps) = apps {
            appids.extend(apps.0.keys().map(|app_id| app_id.to_string()));
        }
    }

    return Some(appids);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_library_folders_are_no_crash() {
        let contents = "\"libraryfolders\"\n{\n\t\"contentstatsid\"\t\"1\"\n\t\"0\"\n\t{\n\t\t\"apps\"\n\t\t{\n\t\t\t\"10\"\t\"5\"\n\t\t}\n\t}\n\t\"1\"\n\t{\n\t\t\"apps\"\t\"\"\n\t}\n}\n";

        assert_eq!(read_installed_appids(contents), Some(vec!["10".to_owned()]));
        assert_eq!(read_installed_appids(""), None);
        assert_eq!(read_installed_appids(&contents[..60]), None);
    }

    #[test]
    fn steam_users_with_special_names_are_read() {
        let contents = "\"users\"\n{\n\t\"76561197960265729\"\n\t{\n\t\t\"AccountName\"\t\t\"first\"\n\t\t\"PersonaName\"\t\t\"{ :} } \\\"x\\\"\"\n\t\t\"MostRecent\"\t\t\"0\"\n\t}\n\t\"76561197960265730\"\n\t{\n\t\t\"PersonaName\"\t\t\"second\"\n\t\t\"MostRecent\"\t\t\"1\"\n\t}\n}\n";

        let users = read_steam_users(contents);

        assert_eq!(users.len(), 2);
        assert_eq!(users["76561197960265729"]["PersonaName"], "{ :} } \"x\"");
        assert_eq!(users["76561197960265729"]["id32"], "1");
        assert_eq!(users["76561197960265730"]["MostRecent"], "1");
    }

    #[test]
    fn a_missing_or_broken_user_file_means_no_users() {
        assert!(read_steam_users("").is_empty());
        assert!(read_steam_users("\"users\" {").is_empty());
    }

    #[test]
    fn an_account_without_apps_has_no_apps_dict() {
        let vdf = parse_text("\"UserLocalConfigStore\"\n{\n\t\"Software\"\n\t{\n\t}\n}\n").unwrap();
        assert!(get_apps_dict_from_vdf(vdf).is_none());
    }
}
