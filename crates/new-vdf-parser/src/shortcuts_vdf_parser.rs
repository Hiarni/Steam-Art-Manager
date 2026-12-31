use std::{ path::{ Path, PathBuf }, fs };
use std::io::Write;

use serde_json::{ Value, Map };

use crate::reader::Reader;
use crate::writer::Writer;
use crate::vdf_reader::read_entry_map;

/// Opens the shortcuts.vdf file and returns the values as JSON.
pub fn open_shortcuts_vdf(path: &Path) -> Value {
  let buffer = fs::read(path).expect("Path should have existed.");

  // ? Steam can leave an empty file behind.
  if buffer.is_empty() {
    return Value::Object(Map::new());
  }

  return read(&mut Reader::new(&buffer));
}

/// Reads the shortcuts.vdf file and returns the values as JSON.
fn read(reader: &mut Reader) -> Value {
  reader.seek(1, 0);

  let fake_header = reader.read_string(None);

  if fake_header != "shortcuts".to_owned() {
    panic!("Invalid Shortcuts File! File started with {} instead of \"shortcuts\"", fake_header);
  }

  return Value::Object(read_entry_map(reader, None, &None));
}

/// Appends a suffix to the file name of a path.
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
  let mut name = path.as_os_str().to_owned();
  name.push(suffix);
  return PathBuf::from(name);
}

/// Converts the shortcuts to the binary VDF format.
fn to_bytes(shortcuts: &Map<String, Value>) -> Result<Vec<u8>, String> {
  let mut buffer: Vec<u8> = vec![0; 1000];
  let mut writer: Writer = Writer::new(&mut buffer);

  write_entry_map(&mut writer, shortcuts)?;
  writer.trim();

  return Ok(buffer);
}

/// Writes the shortcuts.vdf file from JSON.
///
/// The new contents are checked and written to a temporary file first, the previous file is kept as `shortcuts.vdf.bak`.
/// If anything fails, the existing file stays untouched.
pub fn write_shortcuts_vdf(path: &Path, data: &Value) -> Result<(), String> {
  let shortcuts = data.as_object().ok_or("Shortcuts data was not an object.")?;
  let buffer = to_bytes(shortcuts)?;

  if Some(&read(&mut Reader::new(&buffer))) != shortcuts.get("shortcuts") {
    return Err("Shortcuts contain values that can't be written without loss.".to_owned());
  }

  let temp_path = with_suffix(path, ".tmp");
  let result = replace_file(path, &temp_path, &buffer);

  if result.is_err() {
    let _ = fs::remove_file(&temp_path);
  }

  return result.map_err(| err | format!("Error writing shortcuts: {}", err));
}

/// Writes the contents to the temporary file, backs up the current file, and swaps them.
fn replace_file(path: &Path, temp_path: &Path, contents: &[u8]) -> std::io::Result<()> {
  let mut file = fs::File::create(temp_path)?;
  file.write_all(contents)?;
  file.sync_all()?;
  drop(file);

  if path.exists() {
    fs::copy(path, with_suffix(path, ".bak"))?;
  }

  return fs::rename(temp_path, path);
}

/// Writes a shortcuts.vdf entry map from JSON.
fn write_entry_map(writer: &mut Writer, map: &Map<String, Value>) -> Result<(), String> {
  for (key, val) in map.into_iter() {
    write_entry_field(writer, key, val)?;
  }
  
  writer.write_uint8(0x08, true);
  return Ok(());
}

/// Writes a shortcuts.vdf entry field from JSON.
fn write_entry_field(writer: &mut Writer, key: &str, field: &Value) -> Result<(), String> {
  match field {
    Value::Number(number) => {
      let number = number.as_u64()
        .and_then(| value | u32::try_from(value).ok())
        .ok_or(format!("Value of {} was not a 32 bit number.", key))?;

      writer.write_uint8(0x02, true);
      writer.write_string(key.to_owned(), false, true);
      writer.write_uint32(number, true);
    }
    Value::String(string) => {
      writer.write_uint8(0x01, true);
      writer.write_string(key.to_owned(), false, true);
      writer.write_string(string.to_owned(), false, true);
    }
    Value::Object(field_map) => {
      writer.write_uint8(0x00, true);
      writer.write_string(key.to_owned(), false, true);
      write_entry_map(writer, field_map)?;
    }
    _ => return Err(format!("Value of {} was not an object, number or string.", key)),
  }

  return Ok(());
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  /// Creates an empty directory for a test.
  fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sarm-vdf-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    return dir;
  }

  #[test]
  fn writes_and_reads_long_values() {
    let dir = test_dir("long");
    let path = dir.join("shortcuts.vdf");

    for length in [0, 900, 1800, 40000] {
      let shortcuts = json!({ "0": { "appid": 4000000000u32, "AppName": "Pokémon ポケモン", "LaunchOptions": "x".repeat(length), "tags": { "0": "a" } } });
      write_shortcuts_vdf(&path, &json!({ "shortcuts": shortcuts })).unwrap();
      assert_eq!(open_shortcuts_vdf(&path), shortcuts);
    }

    fs::remove_dir_all(dir).unwrap();
  }

  #[test]
  fn keeps_the_previous_file_as_backup() {
    let dir = test_dir("backup");
    let path = dir.join("shortcuts.vdf");

    write_shortcuts_vdf(&path, &json!({ "shortcuts": { "0": { "appid": 1 } } })).unwrap();
    let first = fs::read(&path).unwrap();
    write_shortcuts_vdf(&path, &json!({ "shortcuts": { "0": { "appid": 2 } } })).unwrap();

    assert_eq!(fs::read(dir.join("shortcuts.vdf.bak")).unwrap(), first);
    assert!(!dir.join("shortcuts.vdf.tmp").exists());

    fs::remove_dir_all(dir).unwrap();
  }

  #[test]
  fn leaves_the_file_untouched_on_errors() {
    let dir = test_dir("error");
    let path = dir.join("shortcuts.vdf");
    fs::write(&path, b"original").unwrap();

    for value in [json!(-1), json!(5000000000u64), json!(1.5), json!(null)] {
      assert!(write_shortcuts_vdf(&path, &json!({ "shortcuts": { "0": { "appid": value } } })).is_err());
    }
    assert!(write_shortcuts_vdf(&path, &json!([])).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"original");

    fs::remove_dir_all(dir).unwrap();
  }
}
