use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::json;
use tempfile::tempdir;
use walkdir::WalkDir;
use zip::{ZipWriter, write::SimpleFileOptions};

use crate::{Error, translate};

#[derive(Debug, Serialize, Deserialize)]
pub struct LoadOrderBackup {
    #[serde(skip)]
    pub path: PathBuf,
    pub name: String,
    #[serde(rename = "creationTimestamp")]
    #[serde(serialize_with = "serialize_timestamp")]
    #[serde(deserialize_with = "deserialize_timestamp")]
    pub unix_timestamp_ms: i64,
    #[serde(rename = "autoDelete")]
    #[serde(default)]
    pub auto_delete: bool,
    #[serde(rename = "loadOrder")]
    pub load_order: Vec<String>,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "Clippy requires the value to be passed by ref"
)]
fn serialize_timestamp<S: Serializer>(value: &i64, serializer: S) -> Result<S::Ok, S::Error> {
    let timestamp = jiff::Timestamp::from_millisecond(*value).map_err(serde::ser::Error::custom)?;

    serializer.serialize_str(&timestamp.to_string())
}

fn deserialize_timestamp<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    let string: String = Deserialize::deserialize(deserializer)?;
    let timestamp: jiff::Timestamp = string.parse().map_err(serde::de::Error::custom)?;

    Ok(timestamp.as_millisecond())
}

pub(crate) fn create_named_load_order_backup<S: AsRef<str> + Serialize>(
    load_order: &[S],
    backups_directory: &Path,
    backup_name: &str,
) -> Result<PathBuf, Error> {
    let path = create_load_order_backup(load_order, backups_directory, backup_name, false)?;

    remove_old_load_order_backups(backups_directory);

    Ok(path)
}

pub(crate) fn create_automatic_load_order_backup<S: AsRef<str> + Serialize>(
    load_order: &[S],
    backups_directory: &Path,
) -> Result<PathBuf, Error> {
    let name = translate("Automatic Load Order Backup");
    let path = create_load_order_backup(load_order, backups_directory, &name, true)?;

    remove_old_load_order_backups(backups_directory);

    Ok(path)
}

fn create_load_order_backup<S: AsRef<str> + Serialize>(
    load_order: &[S],
    backups_directory: &Path,
    backup_name: &str,
    auto_delete: bool,
) -> Result<PathBuf, Error> {
    let now = jiff::Timestamp::now();

    // Could use the derived Serialize implementation, but that would mean
    // cloning the load order strings unnecessarily.
    let json = json!({
        "name": backup_name,
        "creationTimestamp": now.to_string(),
        "autoDelete": auto_delete,
        "loadOrder": load_order,
    });

    let filename = format!("loadorder.{}.json", now.as_millisecond());

    std::fs::create_dir_all(backups_directory).map_err(|e| {
        format!(
            "Error creating backups directory at {}: {}",
            backups_directory.display(),
            e
        )
    })?;

    let file_path = backups_directory.join(filename);
    std::fs::write(&file_path, json.to_string()).map_err(|e| {
        format!(
            "Error writing load order backup to {}: {}",
            file_path.display(),
            e
        )
    })?;

    Ok(file_path)
}

fn read_load_order_backup(backup_path: &Path) -> Result<LoadOrderBackup, Error> {
    let file = File::open(backup_path)?;
    let reader = BufReader::new(file);
    let mut value: LoadOrderBackup = serde_json::from_reader(reader)?;

    if value.name.is_empty() {
        log::error!("'name' field in load order backup is empty");
        return Err(format!(
            "'name' field is empty in load order backup at {}",
            backup_path.display()
        )
        .into());
    }

    value.path = backup_path.to_path_buf();

    Ok(value)
}

fn read_load_order_backup_for_sort(backup_path: &Path) -> Result<(bool, i64), Error> {
    let file = File::open(backup_path)?;
    let reader = BufReader::new(file);
    let value: serde_json::Value = serde_json::from_reader(reader)?;

    let auto_delete = value
        .get("autoDelete")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or_default();

    let Some(timestamp) = value
        .get("creationTimestamp")
        .and_then(serde_json::Value::as_str)
    else {
        log::error!(
            "'creationTimestamp' field is missing or not a string in load order backup at {}",
            backup_path.display()
        );
        return Err(format!(
            "Invalid or missing creationTimestamp field in load order backup at {}",
            backup_path.display()
        )
        .into());
    };

    let timestamp = match timestamp.parse::<Timestamp>() {
        Ok(t) => t,
        Err(e) => {
            log::error!(
                "'creationTimestamp' field is not a valid timestamp string in load order backup at {}: {}",
                backup_path.display(),
                e
            );
            return Err(format!(
                "Invalid creationTimestamp value in load order backup at {}: {}",
                backup_path.display(),
                e
            )
            .into());
        }
    };

    Ok((auto_delete, timestamp.as_millisecond()))
}

fn remove_old_load_order_backups(backups_directory: &Path) {
    const MAX_BACKUPS: usize = 10;

    if !backups_directory.exists() {
        return;
    }

    let mut backup_files: Vec<(i64, PathBuf)> = Vec::new();

    if let Some(old_backups_directory) = backups_directory.parent() {
        let old_bak_0 = old_backups_directory.join("loadorder.bak.0");
        let old_bak_1 = old_backups_directory.join("loadorder.bak.1");
        let old_bak_2 = old_backups_directory.join("loadorder.bak.2");

        if old_bak_2.exists() {
            backup_files.push((i64::MIN, old_bak_2));
        }
        if old_bak_1.exists() {
            backup_files.push((i64::MIN + 1, old_bak_1));
        }
        if old_bak_0.exists() {
            backup_files.push((i64::MIN + 2, old_bak_0));
        }
    }

    let dir_iter = match std::fs::read_dir(backups_directory) {
        Ok(x) => x,
        Err(e) => {
            log::error!(
                "Error reading directory {}: {}",
                backups_directory.display(),
                e
            );
            return;
        }
    };

    for entry in dir_iter.filter_map(Result::ok) {
        let path = entry.path();
        if let Ok((auto_delete, timestamp)) = read_load_order_backup_for_sort(&path)
            && auto_delete
        {
            backup_files.push((timestamp, path));
        }
    }

    backup_files.sort_by_key(|(t, _)| *t);
    backup_files.reverse();

    while backup_files.len() > MAX_BACKUPS {
        if let Some((_, v)) = backup_files.pop()
            && let Err(e) = std::fs::remove_file(&v)
        {
            log::error!("Failed to remove old backup file at {}: {}", v.display(), e);
        }
    }
}

pub(crate) fn find_load_order_backups(
    backups_directory: &Path,
) -> Result<Vec<LoadOrderBackup>, Error> {
    if !backups_directory.exists() {
        return Ok(Vec::new());
    }

    let mut backups = Vec::new();

    let dir_iter = std::fs::read_dir(backups_directory).map_err(|e| {
        format!(
            "Error reading directory {}: {}",
            backups_directory.display(),
            e
        )
    })?;

    for entry in dir_iter.filter_map(Result::ok) {
        #[expect(
            clippy::filetype_is_file,
            reason = "Backup files should be regular files, so it's fine to skip others."
        )]
        if entry.file_type().is_ok_and(|f| f.is_file()) {
            let filename = entry.file_name();
            let filename = filename.to_string_lossy();
            if filename.starts_with("loadorder.")
                && filename.ends_with(".json")
                && let Ok(backup) = read_load_order_backup(&entry.path())
            {
                backups.push(backup);
            }
        }
    }

    Ok(backups)
}

pub(crate) fn create_backup_zip(source_dir: &Path, zip_file_path: &Path) -> Result<bool, Error> {
    if !source_dir.exists() {
        log::debug!(
            "Skipping backup of {} because it does not exist",
            source_dir.display()
        );
        return Ok(false);
    }

    let temp = tempdir()?;

    create_backup(source_dir, temp.path())?;
    compress_directory(temp.path(), zip_file_path).map_err(|e| {
        format!(
            "Failed to create zip file at {}: {}",
            zip_file_path.display(),
            e
        )
    })?;

    Ok(true)
}

fn create_backup(source_dir: &Path, dest_dir: &Path) -> Result<(), Error> {
    log::trace!(
        "Creating backup of {} in {}",
        source_dir.display(),
        dest_dir.display()
    );

    for entry in WalkDir::new(source_dir)
        .into_iter()
        .filter_entry(filter_dirs_to_skip)
    {
        let entry = entry?;
        if !entry.file_type().is_file()
            || (entry.depth() == 1 && entry.file_name() == "LOOTDebugLog.txt")
        {
            log::debug!(
                "Skipping directory entry {} at depth {}",
                entry.file_name().display(),
                entry.depth()
            );
            continue;
        }

        let relative_path = entry.path().strip_prefix(source_dir)?;
        let dest_path = dest_dir.join(relative_path);

        if let Some(parent_path) = dest_path.parent() {
            std::fs::create_dir_all(parent_path)?;
        }

        std::fs::copy(entry.path(), dest_path)?;
    }

    log::info!(
        "Backup of {} created in {}",
        source_dir.display(),
        dest_dir.display()
    );
    Ok(())
}

fn filter_dirs_to_skip(e: &walkdir::DirEntry) -> bool {
    if e.file_name() == ".git" || (e.depth() == 1 && e.file_name() == "backups") {
        log::debug!(
            "Not recursing into directory {} at depth {}",
            e.file_name().display(),
            e.depth()
        );
        false
    } else {
        true
    }
}

fn compress_directory(source_dir: &Path, dest_file: &Path) -> Result<(), Error> {
    log::trace!(
        "Creating zip archive of {} at {}",
        source_dir.display(),
        dest_file.display()
    );

    if let Some(parent) = dest_file.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let file = File::create_new(dest_file)?;
    let mut writer = std::io::BufWriter::new(file);
    let mut writer = ZipWriter::new(&mut writer);
    let options = SimpleFileOptions::default();

    for entry in WalkDir::new(source_dir) {
        let entry = entry?;
        let relative_path = entry.path().strip_prefix(source_dir)?;
        if entry.path().is_file() {
            writer.start_file(relative_path.to_string_lossy(), options)?;

            let entry_file = File::open(entry.path())?;
            let mut reader = std::io::BufReader::new(entry_file);
            std::io::copy(&mut reader, &mut writer)?;
        } else if !relative_path.is_empty() {
            writer.add_directory(relative_path.to_string_lossy(), options)?;
        }
    }

    writer.finish()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{fs, thread, time::Duration};

    use tempfile::{TempDir, tempdir};

    use super::*;

    const EMPTY_FOLDER: &str = "emptyFolder";
    const GIT_FOLDER: &str = ".git";
    const DEBUG_LOG: &str = "LOOTDebugLog.txt";
    const BACKUPS_FOLDER: &str = "backups";
    const ROOT_DIR_FILE: &str = "rootFile.txt";
    const SUB_FOLDER: &str = "subFolder";
    const SUB_FOLDER_FILE: &str = "subFolderFile.txt";

    fn create_backup_test_directories() -> (TempDir, PathBuf, PathBuf) {
        let temp = tempdir().unwrap();
        let source_root = temp.path().join("source");
        let dest_root = temp.path().join("destination");

        fs::create_dir_all(source_root.join(EMPTY_FOLDER)).unwrap();
        fs::create_dir_all(source_root.join(BACKUPS_FOLDER)).unwrap();
        fs::create_dir_all(source_root.join(SUB_FOLDER).join(GIT_FOLDER)).unwrap();
        fs::create_dir_all(&dest_root).unwrap();

        fs::write(source_root.join(DEBUG_LOG), "").unwrap();
        fs::write(source_root.join(ROOT_DIR_FILE), "root file content").unwrap();
        fs::write(source_root.join(BACKUPS_FOLDER).join("LOOT-backup.zip"), "").unwrap();
        fs::write(
            source_root.join(SUB_FOLDER).join(SUB_FOLDER_FILE),
            "subfolder file content",
        )
        .unwrap();
        fs::write(
            source_root.join(SUB_FOLDER).join(GIT_FOLDER).join("config"),
            "",
        )
        .unwrap();

        (temp, source_root, dest_root)
    }

    mod serialize_timestamp {
        use super::*;

        #[test]
        fn serializes_timestamps_as_rfc3339_strings() {
            let backup = LoadOrderBackup {
                path: PathBuf::from("ignored.json"),
                name: "Test backup".to_owned(),
                unix_timestamp_ms: 0,
                auto_delete: false,
                load_order: Vec::new(),
            };

            let value = serde_json::to_value(backup).unwrap();

            assert_eq!("1970-01-01T00:00:00Z", value["creationTimestamp"]);
            assert_eq!(None, value.get("path"));
        }

        #[test]
        fn rejects_invalid_timestamp_strings() {
            let result = serde_json::from_str::<LoadOrderBackup>(
                r#"{"name":"Test","creationTimestamp":"not a timestamp","loadOrder":[]}"#,
            );

            assert_eq!(
                "failed to parse four digit integer as year: invalid digit, expected 0-9 but got n at line 1 column 52",
                result.unwrap_err().to_string()
            );
        }

        #[test]
        fn rejects_timestamps_outside_the_supported_range() {
            let backup = LoadOrderBackup {
                path: PathBuf::new(),
                name: "Test backup".to_owned(),
                unix_timestamp_ms: i64::MAX,
                auto_delete: false,
                load_order: Vec::new(),
            };

            assert_eq!(
                "parameter 'Unix timestamp milliseconds' is not in the required range of -377705023201000..=253402207200999",
                serde_json::to_value(backup).unwrap_err().to_string()
            );
        }
    }

    mod create_automatic_load_order_backup {
        use crate::tests::assert_eq_empty_slice;

        use super::*;

        #[test]
        fn preserves_an_empty_load_order() {
            let tempdir = tempdir().unwrap();

            create_automatic_load_order_backup::<&str>(&[], tempdir.path()).unwrap();

            let backups = find_load_order_backups(tempdir.path()).unwrap();
            assert_eq!(1, backups.len());
            assert_ne!(PathBuf::new(), backups[0].path);
            assert_ne!("", backups[0].name);
            assert_ne!(0, backups[0].unix_timestamp_ms);
            assert!(backups[0].auto_delete);
            assert_eq_empty_slice!(String, backups[0].load_order.as_slice());
        }

        #[test]
        fn preserves_the_load_order() {
            let tempdir = tempdir().unwrap();
            let load_order = ["Blank.esm", "Blank.esp"];

            create_automatic_load_order_backup(&load_order, tempdir.path()).unwrap();

            let backups = find_load_order_backups(tempdir.path()).unwrap();
            assert_eq!(1, backups.len());
            assert_ne!(PathBuf::new(), backups[0].path);
            assert_ne!("", backups[0].name);
            assert_ne!(0, backups[0].unix_timestamp_ms);
            assert!(backups[0].auto_delete);
            assert_eq!(backups[0].load_order, load_order);
        }

        #[test]
        fn keeps_the_ten_newest_backups() {
            let tempdir = tempdir().unwrap();

            for index in 0_u8..11_u8 {
                let plugin = format!("Plugin{index}.esp");
                create_automatic_load_order_backup(&[&plugin], tempdir.path()).unwrap();
                thread::sleep(Duration::from_millis(2));
            }

            let mut backups = find_load_order_backups(tempdir.path()).unwrap();
            backups.sort_by_key(|backup| backup.unix_timestamp_ms);

            assert_eq!(10, backups.len());
            for (index, backup) in backups.iter().enumerate() {
                assert_eq!(format!("Plugin{}.esp", index + 1), backup.load_order[0]);
            }
        }

        #[test]
        fn ignores_unreadable_entries_when_pruning() {
            let tempdir = tempdir().unwrap();
            fs::write(tempdir.path().join("unrelated.json"), "{").unwrap();

            create_automatic_load_order_backup(&["Plugin.esp"], tempdir.path()).unwrap();

            let backups = find_load_order_backups(tempdir.path()).unwrap();
            assert_eq!(1, backups.len());
            assert_eq!(backups[0].load_order, ["Plugin.esp"]);
        }
    }

    mod create_named_load_order_backup {
        use super::*;

        #[test]
        fn preserves_the_name_and_load_order_without_marking_it_for_auto_deletion() {
            let tempdir = tempdir().unwrap();
            let load_order = ["Blank.esm", "Blank.esp"];

            create_named_load_order_backup(&load_order, tempdir.path(), "Before sorting").unwrap();

            let backups = find_load_order_backups(tempdir.path()).unwrap();
            assert_eq!(1, backups.len());
            assert_eq!("Before sorting", backups[0].name);
            assert!(!backups[0].auto_delete);
            assert_eq!(backups[0].load_order, load_order);
        }

        #[test]
        fn is_not_removed_when_automatic_backups_are_trimmed() {
            let tempdir = tempdir().unwrap();
            create_named_load_order_backup(&["Manual.esp"], tempdir.path(), "Keep me").unwrap();
            thread::sleep(Duration::from_millis(2));

            for index in 0_u8..11_u8 {
                let plugin = format!("Plugin{index}.esp");
                create_automatic_load_order_backup(&[&plugin], tempdir.path()).unwrap();
                thread::sleep(Duration::from_millis(2));
            }

            let backups = find_load_order_backups(tempdir.path()).unwrap();
            assert_eq!(11, backups.len());
            assert!(backups.iter().any(|backup| backup.name == "Keep me"));
        }

        #[test]
        fn returns_an_error_when_the_backup_path_is_a_file() {
            let tempdir = tempdir().unwrap();
            let backup_path = tempdir.path().join("backups");
            fs::write(&backup_path, "").unwrap();

            #[cfg(windows)]
            let expected_err_string = format!(
                "Error creating backups directory at {}: Cannot create a file when that file already exists. (os error 183)",
                backup_path.display()
            );

            #[cfg(not(windows))]
            let expected_err_string = format!(
                "Error creating backups directory at {}: File exists (os error 17)",
                backup_path.display()
            );

            assert_eq!(
                expected_err_string,
                create_named_load_order_backup(&["Plugin.esp"], &backup_path, "Name")
                    .unwrap_err()
                    .to_string()
            );
        }
    }

    mod read_load_order_backup_for_sort {
        use super::*;

        #[test]
        fn defaults_auto_delete_to_false_when_the_field_is_not_a_boolean() {
            let tempdir = tempdir().unwrap();
            let backup_path = tempdir.path().join("backup.json");
            fs::write(
                &backup_path,
                r#"{"creationTimestamp":"2024-01-01T00:00:00Z","autoDelete":"yes"}"#,
            )
            .unwrap();

            let (auto_delete, timestamp) = read_load_order_backup_for_sort(&backup_path).unwrap();

            assert!(!auto_delete);
            assert_eq!(1_704_067_200_000, timestamp);
        }

        #[test]
        fn returns_an_error_when_the_timestamp_is_missing() {
            let tempdir = tempdir().unwrap();
            let backup_path = tempdir.path().join("backup.json");
            fs::write(&backup_path, r#"{"autoDelete":true}"#).unwrap();

            assert_eq!(
                format!(
                    "Invalid or missing creationTimestamp field in load order backup at {}",
                    backup_path.display()
                ),
                read_load_order_backup_for_sort(&backup_path)
                    .unwrap_err()
                    .to_string()
            );
        }

        #[test]
        fn returns_an_error_when_the_timestamp_is_invalid() {
            let tempdir = tempdir().unwrap();
            let backup_path = tempdir.path().join("backup.json");
            fs::write(
                &backup_path,
                r#"{"creationTimestamp":"not a timestamp","autoDelete":true}"#,
            )
            .unwrap();

            assert_eq!(
                format!(
                    "Invalid creationTimestamp value in load order backup at {}: failed to parse four digit integer as year: invalid digit, expected 0-9 but got n",
                    backup_path.display()
                ),
                read_load_order_backup_for_sort(&backup_path)
                    .unwrap_err()
                    .to_string()
            );
        }
    }

    mod remove_old_load_order_backups {
        use super::*;

        #[test]
        fn succeeds_when_the_backups_directory_does_not_exist() {
            let tempdir = tempdir().unwrap();

            remove_old_load_order_backups(&tempdir.path().join("missing"));
        }

        #[test]
        fn removes_old_legacy_backups_when_the_limit_is_exceeded() {
            let tempdir = tempdir().unwrap();
            let backups_directory = tempdir.path().join("backups");
            fs::create_dir_all(&backups_directory).unwrap();
            let legacy_paths = [
                tempdir.path().join("loadorder.bak.0"),
                tempdir.path().join("loadorder.bak.1"),
                tempdir.path().join("loadorder.bak.2"),
            ];
            for path in &legacy_paths {
                fs::write(path, "").unwrap();
            }

            for index in 0_u8..9_u8 {
                let plugin = format!("Plugin{index}.esp");
                create_automatic_load_order_backup(&[&plugin], &backups_directory).unwrap();
                thread::sleep(Duration::from_millis(2));
            }

            assert!(legacy_paths[0].exists());
            assert!(!legacy_paths[1].exists());
            assert!(!legacy_paths[2].exists());
            assert_eq!(
                9,
                find_load_order_backups(&backups_directory).unwrap().len()
            );
        }

        #[test]
        fn succeeds_if_an_old_backup_cannot_be_removed() {
            let tempdir = tempdir().unwrap();
            let backups_directory = tempdir.path().join("backups");
            fs::create_dir_all(&backups_directory).unwrap();

            let mut paths = Vec::new();
            for index in 0_u8..10_u8 {
                let plugin = format!("Plugin{index}.esp");
                paths.push(
                    create_automatic_load_order_backup(&[&plugin], &backups_directory).unwrap(),
                );
                thread::sleep(Duration::from_millis(2));
            }

            let dir_path = backups_directory.join("loadorder.bak.2");
            fs::create_dir_all(&dir_path).unwrap();
            paths.push(dir_path);

            remove_old_load_order_backups(&backups_directory);

            let mut entry_paths: Vec<_> = std::fs::read_dir(&backups_directory)
                .unwrap()
                .filter_map(Result::ok)
                .map(|p| p.path())
                .collect();

            paths.sort();
            entry_paths.sort();

            assert_eq!(entry_paths, paths);
        }
    }

    mod find_load_order_backups {
        use super::*;

        #[test]
        fn returns_an_empty_list_when_the_directory_does_not_exist() {
            let tempdir = tempdir().unwrap();

            assert!(
                find_load_order_backups(&tempdir.path().join("missing"))
                    .unwrap()
                    .is_empty()
            );
        }

        #[test]
        fn returns_an_error_when_the_path_is_not_a_directory() {
            let tempdir = tempdir().unwrap();
            let file_path = tempdir.path().join("not-a-directory");
            fs::write(&file_path, "").unwrap();

            #[cfg(windows)]
            let expected_err_string = format!(
                "Error reading directory {}: The directory name is invalid. (os error 267)",
                file_path.display()
            );

            #[cfg(not(windows))]
            let expected_err_string = format!(
                "Error reading directory {}: Not a directory (os error 20)",
                file_path.display()
            );

            assert_eq!(
                expected_err_string,
                find_load_order_backups(&file_path).unwrap_err().to_string()
            );
        }

        #[test]
        fn ignores_files_that_are_not_load_order_backups() {
            let tempdir = tempdir().unwrap();
            fs::write(tempdir.path().join("notes.json"), "{}").unwrap();
            fs::write(tempdir.path().join("loadorder.json.bak"), "{}").unwrap();
            fs::create_dir_all(tempdir.path().join("loadorder.folder.json")).unwrap();

            assert!(find_load_order_backups(tempdir.path()).unwrap().is_empty());
        }

        #[test]
        fn ignores_a_backup_with_an_empty_name() {
            let tempdir = tempdir().unwrap();
            let file_path = tempdir.path().join("loadorder.invalid.json");
            fs::write(
                &file_path,
                r#"{"name":"","creationTimestamp":"2024-01-01T00:00:00Z","loadOrder":[]}"#,
            )
            .unwrap();

            assert!(find_load_order_backups(tempdir.path()).unwrap().is_empty());
        }

        #[test]
        fn skips_files_that_contain_invalid_backup_json() {
            let tempdir = tempdir().unwrap();
            fs::write(tempdir.path().join("loadorder.invalid.json"), "{").unwrap();

            let backup_name = "manual";
            create_named_load_order_backup::<&str>(&[], tempdir.path(), backup_name).unwrap();

            let backups = find_load_order_backups(tempdir.path()).unwrap();
            assert_eq!(1, backups.len());
            assert_eq!(backup_name, backups[0].name);
        }
    }

    mod create_backup_zip {
        use super::*;

        #[test]
        fn creates_an_archive_containing_the_expected_files_compressed_with_deflate() {
            let (tempdir, source_root, _) = create_backup_test_directories();
            let archive_path = tempdir.path().join("backup.zip");

            assert!(create_backup_zip(&source_root, &archive_path).unwrap());

            assert!(archive_path.is_file());
            assert_eq!(391, fs::metadata(&archive_path).unwrap().len());

            let archive =
                zip::ZipArchive::new(BufReader::new(File::open(archive_path).unwrap())).unwrap();

            assert_eq!(3, archive.len());

            let mut entries = Vec::new();
            for i in 0..archive.len() {
                let entry = archive.by_index_data(i).unwrap();

                entries.push((
                    entry.name().unwrap().into_owned(),
                    entry.is_file(),
                    entry.compression(),
                    entry.size(),
                ));
            }

            assert_eq!(
                vec![
                    (
                        "rootFile.txt".to_owned(),
                        true,
                        zip::CompressionMethod::Deflated,
                        17
                    ),
                    (
                        "subFolder/".to_owned(),
                        false,
                        zip::CompressionMethod::Stored,
                        0
                    ),
                    (
                        Path::new("subFolder")
                            .join("subFolderFile.txt")
                            .to_string_lossy()
                            .into_owned(),
                        true,
                        zip::CompressionMethod::Deflated,
                        22
                    )
                ],
                entries
            );
        }

        #[test]
        fn returns_an_error_if_the_archive_already_exists() {
            let (tempdir, source_root, _) = create_backup_test_directories();
            let archive_path = tempdir.path().join("backup.zip");
            fs::write(&archive_path, "existing archive").unwrap();

            #[cfg(windows)]
            let expected_err_string = format!(
                "Failed to create zip file at {}: The file exists. (os error 80)",
                archive_path.display()
            );

            #[cfg(not(windows))]
            let expected_err_string = format!(
                "Failed to create zip file at {}: File exists (os error 17)",
                archive_path.display()
            );

            assert_eq!(
                expected_err_string,
                create_backup_zip(&source_root, &archive_path)
                    .unwrap_err()
                    .to_string()
            );
            assert_eq!(
                "existing archive",
                fs::read_to_string(archive_path).unwrap()
            );
        }

        #[test]
        fn returns_ok_false_when_the_source_is_missing() {
            let tempdir = tempdir().unwrap();
            let missing_source = tempdir.path().join("missing");
            let archive_path = tempdir.path().join("backup.zip");

            assert!(!create_backup_zip(&missing_source, &archive_path).unwrap());
            assert!(!archive_path.exists());
        }

        #[test]
        fn should_create_parent_directories_of_output_path() {
            let (tempdir, source_root, _) = create_backup_test_directories();
            let archive_path = tempdir.path().join("backups").join("backup.zip");

            assert!(create_backup_zip(&source_root, &archive_path).unwrap());
            assert!(archive_path.exists());
        }
    }

    mod create_backup {
        use super::*;

        #[test]
        fn recursively_copies_files() {
            let (_tempdir, source_root, dest_root) = create_backup_test_directories();

            create_backup(&source_root, &dest_root).unwrap();

            assert!(dest_root.join(ROOT_DIR_FILE).is_file());
            assert!(dest_root.join(SUB_FOLDER).join(SUB_FOLDER_FILE).is_file());
        }

        #[test]
        fn skips_the_root_debug_log() {
            let (_tempdir, source_root, dest_root) = create_backup_test_directories();

            create_backup(&source_root, &dest_root).unwrap();

            assert!(dest_root.join(ROOT_DIR_FILE).is_file());
            assert!(dest_root.join(SUB_FOLDER).join(SUB_FOLDER_FILE).is_file());
            assert!(!dest_root.join(DEBUG_LOG).exists());
        }

        #[test]
        fn skips_the_root_backups_directory() {
            let (_tempdir, source_root, dest_root) = create_backup_test_directories();

            create_backup(&source_root, &dest_root).unwrap();

            assert!(dest_root.join(ROOT_DIR_FILE).is_file());
            assert!(dest_root.join(SUB_FOLDER).join(SUB_FOLDER_FILE).is_file());
            assert!(!dest_root.join(BACKUPS_FOLDER).exists());
        }

        #[test]
        fn skips_dot_git_directories() {
            let (_tempdir, source_root, dest_root) = create_backup_test_directories();

            create_backup(&source_root, &dest_root).unwrap();

            assert!(dest_root.join(ROOT_DIR_FILE).is_file());
            assert!(dest_root.join(SUB_FOLDER).join(SUB_FOLDER_FILE).is_file());
            assert!(!dest_root.join(SUB_FOLDER).join(GIT_FOLDER).exists());
        }

        #[test]
        fn skips_empty_directories() {
            let (_tempdir, source_root, dest_root) = create_backup_test_directories();

            create_backup(&source_root, &dest_root).unwrap();

            assert!(dest_root.join(ROOT_DIR_FILE).is_file());
            assert!(dest_root.join(SUB_FOLDER).join(SUB_FOLDER_FILE).is_file());
            assert!(!dest_root.join(EMPTY_FOLDER).exists());
        }

        #[test]
        fn returns_an_error_when_the_source_directory_does_not_exist() {
            let tempdir = tempdir().unwrap();
            let missing_source = tempdir.path().join("missing");
            let destination = tempdir.path().join("destination");

            let expected = format!("{}: i/o error for operation", missing_source.display());
            assert_eq!(
                expected,
                create_backup(&missing_source, &destination)
                    .unwrap_err()
                    .to_string()
            );
        }
    }
}
