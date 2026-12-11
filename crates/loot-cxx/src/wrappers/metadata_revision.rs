use std::path::Path;

use crate::ffi;

pub(crate) fn read_file_revision(path: &str) -> Result<ffi::MetadataRevision, loot_rs::Error> {
    let rev = loot_rs::MetadataRevision::read_for_display(Path::new(path))?;

    Ok(ffi::MetadataRevision {
        id: rev.id,
        date: rev.date,
    })
}

pub(crate) fn update_file_with_data(file_path: &str, data: &[u8]) -> Result<bool, loot_rs::Error> {
    loot_rs::update_file_with_data(Path::new(file_path), data)
}

pub(crate) fn update_file(source: &str, destination: &str) -> Result<bool, loot_rs::Error> {
    loot_rs::update_file(Path::new(source), Path::new(destination))
}
