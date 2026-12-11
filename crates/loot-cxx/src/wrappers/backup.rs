use std::path::Path;

use crate::ffi;

pub(crate) fn create_named_load_order_backup(
    load_order: &[&str],
    backups_directory: &str,
    backup_name: &str,
) -> Result<String, loot_rs::Error> {
    loot_rs::create_named_load_order_backup(load_order, Path::new(backups_directory), backup_name)
        .map(|p| p.to_string_lossy().into_owned())
}

pub(crate) fn create_automatic_load_order_backup(
    load_order: &[&str],
    backups_directory: &str,
) -> Result<String, loot_rs::Error> {
    loot_rs::create_automatic_load_order_backup(load_order, Path::new(backups_directory))
        .map(|p| p.to_string_lossy().into_owned())
}

pub(crate) fn find_load_order_backups(
    backups_directory: &str,
) -> Result<Vec<ffi::LoadOrderBackup>, loot_rs::Error> {
    loot_rs::find_load_order_backups(Path::new(backups_directory)).map(|v| {
        v.into_iter()
            .map(|b| ffi::LoadOrderBackup {
                path: b.path.to_string_lossy().into_owned(),
                name: b.name,
                unix_timestamp_ms: b.unix_timestamp_ms,
                auto_delete: b.auto_delete,
                load_order: b.load_order,
            })
            .collect()
    })
}

pub(crate) fn create_backup_zip(
    source_dir: &str,
    zip_file_path: &str,
) -> Result<(), loot_rs::Error> {
    loot_rs::create_backup_zip(Path::new(source_dir), Path::new(zip_file_path))
}
