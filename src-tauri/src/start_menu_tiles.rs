use crate::logger;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, ImageReader};
use serde_json::{Map, Value};

use tauri::{AppHandle, Manager};

#[cfg(target_os = "windows")]
// Gets the app tiles directory. (Windows)
fn get_app_tiles_dir(app_handle: &AppHandle) -> Option<PathBuf> {
    let data_dir: PathBuf = app_handle.path().data_dir().ok()?;
    return Some(data_dir.join("Microsoft/Windows/Start Menu/Programs/Steam"));
}

#[cfg(target_os = "linux")]
// Gets the app tiles directory. (Linux)
fn get_app_tiles_dir(app_handle: &AppHandle) -> Option<PathBuf> {
    let data_dir: PathBuf = app_handle.path().data_dir().ok()?;
    return Some(data_dir.join("applications"));
}

#[cfg(target_os = "windows")]
// Gets the app info from the shortcut file. (Windows)
fn get_appinfo_from_shortcut(shortcut_path: &Path) -> Option<(String, String)> {
    if shortcut_path.extension()? != "url" {
        return None;
    }

    let file_contents = fs::read_to_string(shortcut_path).ok()?;

    let appid = file_contents
        .lines()
        .find_map(|line| line.strip_prefix("URL=steam://rungameid/"))?;
    let tile_path = file_contents
        .lines()
        .find_map(|line| line.strip_prefix("IconFile="))?;

    return Some((appid.trim().to_owned(), tile_path.trim().to_owned()));
}

#[cfg(target_os = "linux")]
// Gets the app info from the shortcut file. (Linux)
fn get_appinfo_from_shortcut(shortcut_path: &Path) -> Option<(String, String)> {
    if shortcut_path.extension()? != "desktop" {
        return None;
    }

    let file_contents = fs::read_to_string(shortcut_path).ok()?;
    if !file_contents.contains("steam://rungameid") {
        return None;
    }

    let appid = file_contents
        .lines()
        .find_map(|line| line.strip_prefix("Icon=steam_icon_"))?
        .trim();

    // ? The icons are next to the applications directory.
    let icons_dir = shortcut_path.parent()?.parent()?.join("icons/hicolor");
    let tile_path = icons_dir.join(format!("ICON_SIZE/apps/steam_icon_{}.png", appid));

    return Some((appid.to_owned(), tile_path.to_str()?.to_owned()));
}

#[tauri::command(async)]
/// Gets a map containing all the apps with start menu tiles.
pub fn get_apps_with_tiles(app_handle: AppHandle) -> String {
    logger::log_core(&app_handle, "Getting app tiles...", 0);

    let mut app_tiles: Map<String, Value> = Map::new();

    // ? The directory doesn't exist if the user never created a shortcut.
    let entries = get_app_tiles_dir(&app_handle).and_then(|dir| fs::read_dir(dir).ok());

    for entry in entries.into_iter().flatten().flatten() {
        if let Some((appid, tile_path)) = get_appinfo_from_shortcut(&entry.path()) {
            app_tiles.insert(appid, Value::String(tile_path));
        }
    }

    logger::log_core(
        &app_handle,
        format!("Found {} apps with tiles.", app_tiles.len()).as_str(),
        0,
    );

    return Value::Object(app_tiles).to_string();
}

/// Replaces a file. The current one is kept if anything goes wrong.
fn replace_file(
    dest: &Path,
    write: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let mut temp_name = dest.as_os_str().to_owned();
    temp_name.push(".sarm-tmp");
    let temp_path = PathBuf::from(temp_name);

    let result =
        write(&temp_path).and_then(|_| fs::rename(&temp_path, dest).map_err(|e| e.to_string()));
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }

    return result;
}

/// Reads an image. The format is determined by its content.
fn read_image(path: &Path) -> Result<DynamicImage, String> {
    return ImageReader::open(path)
        .and_then(|reader| reader.with_guessed_format())
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string());
}

#[cfg_attr(target_os = "linux", allow(dead_code))]
// Writes the app tile as an icon file. (Windows)
fn write_ico_tile(tile_dest: &Path, image_src: &Path) -> Result<(), String> {
    let is_ico = image_src
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ico"));

    return replace_file(tile_dest, |temp_path| {
        if is_ico {
            return fs::copy(image_src, temp_path)
                .map(|_| ())
                .map_err(|e| e.to_string());
        }

        let mut img = read_image(image_src)?;
        // ? Icon files can't contain anything bigger.
        if img.width() > 256 || img.height() > 256 {
            img = img.resize(256, 256, FilterType::Lanczos3);
        }

        return DynamicImage::ImageRgba8(img.to_rgba8())
            .save_with_format(temp_path, ImageFormat::Ico)
            .map_err(|e| e.to_string());
    });
}

#[cfg(target_os = "windows")]
// Writes the app tile to the shortcut file. (Windows)
fn write_app_tile(tile_path: &str, icon_path: &str) -> Result<(), String> {
    return write_ico_tile(Path::new(tile_path), Path::new(icon_path));
}

#[cfg(target_os = "linux")]
// Writes the app tile to the shortcut file. (Linux)
fn write_app_tile(tile_path: &str, icon_path: &str) -> Result<(), String> {
    let img = read_image(Path::new(icon_path))?;

    for size in [16, 24, 32, 48, 64, 96, 128, 256] {
        let sized_dest =
            PathBuf::from(tile_path.replace("ICON_SIZE", format!("{size}x{size}").as_str()));
        if let Some(parent) = sized_dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }

        let scaled = img.resize(size, size, FilterType::Lanczos3);
        replace_file(&sized_dest, |temp_path| {
            scaled
                .save_with_format(temp_path, ImageFormat::Png)
                .map_err(|e| e.to_string())
        })?;
    }

    return Ok(());
}

#[tauri::command(async)]
/// Writes the new icons to the start menu tiles. Returns the ids that failed.
pub fn write_app_tiles(
    app_handle: AppHandle,
    new_tiles_str: String,
    tile_paths_str: String,
) -> Result<String, String> {
    logger::log_core(&app_handle, "Writing app tiles...", 0);

    let new_tiles: HashMap<String, String> =
        serde_json::from_str(&new_tiles_str).map_err(|e| e.to_string())?;
    let tile_paths: HashMap<String, String> =
        serde_json::from_str(&tile_paths_str).map_err(|e| e.to_string())?;

    let mut failed_ids: Vec<String> = Vec::new();

    for (appid, tile_path) in tile_paths {
        let result = match new_tiles.get(&appid) {
            Some(icon_path) => write_app_tile(&tile_path, icon_path),
            None => Err("There is no icon".to_owned()),
        };

        if let Err(error) = result {
            logger::log_core(
                &app_handle,
                format!("Failed to update the tile of {}. Error: {}", appid, error).as_str(),
                2,
            );
            failed_ids.push(appid);
        }
    }

    return serde_json::to_string(&failed_ids).map_err(|e| e.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sarm-tiles-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        return dir;
    }

    #[test]
    fn big_images_are_scaled_down_to_a_valid_icon() {
        let dir = temp_dir("big");
        let src = dir.join("icon.png");
        let dest = dir.join("tile.ico");
        DynamicImage::new_rgba8(1024, 512).save(&src).unwrap();
        fs::write(&dest, b"old").unwrap();

        write_ico_tile(&dest, &src).unwrap();

        let icon = read_image(&dest).unwrap();
        assert_eq!((icon.width(), icon.height()), (256, 128));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_old_tile_stays_if_the_image_is_broken() {
        let dir = temp_dir("broken");
        let src = dir.join("icon.png");
        let dest = dir.join("tile.ico");
        fs::write(&src, b"not an image").unwrap();
        fs::write(&dest, b"old").unwrap();

        assert!(write_ico_tile(&dest, &src).is_err());

        assert_eq!(fs::read(&dest).unwrap(), b"old");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn shortcuts_are_read_and_broken_ones_skipped() {
        let dir = temp_dir("shortcut");
        let good = dir.join("Game.url");
        let bad = dir.join("Other.url");
        fs::write(
            &good,
            "[InternetShortcut]\r\nURL=steam://rungameid/440\r\nIconFile=C:\\a.ico\r\n",
        )
        .unwrap();
        fs::write(&bad, [0xff, 0xfe, 0x00]).unwrap();

        assert_eq!(
            get_appinfo_from_shortcut(&good),
            Some(("440".to_owned(), "C:\\a.ico".to_owned()))
        );
        assert_eq!(get_appinfo_from_shortcut(&bad), None);
        fs::remove_dir_all(dir).unwrap();
    }
}
