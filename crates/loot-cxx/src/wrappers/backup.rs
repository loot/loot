use std::path::Path;

pub(crate) fn create_backup_zip(
    source_dir: &str,
    zip_file_path: &str,
) -> Result<(), loot_rs::Error> {
    loot_rs::create_backup_zip(Path::new(source_dir), Path::new(zip_file_path))
}
