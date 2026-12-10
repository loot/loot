use std::path::Path;

use loot_rs::{Edge, NodeSize};

use crate::ffi;

pub(crate) fn calculate_graph_layout(
    node_sizes: Vec<ffi::NodeSize>,
    edges: Vec<ffi::Edge>,
) -> Result<Vec<ffi::NodePosition>, loot_rs::Error> {
    let node_sizes: Vec<_> = node_sizes
        .into_iter()
        .map(|n| NodeSize {
            width: n.width,
            height: n.height,
        })
        .collect();

    let edges: Vec<_> = edges
        .into_iter()
        .map(|e| Edge {
            source: e.source,
            destination: e.destination,
        })
        .collect();

    let positions = loot_rs::calculate_graph_layout(&node_sizes, &edges)?
        .into_iter()
        .map(|p| ffi::NodePosition { x: p.x, y: p.y })
        .collect();

    Ok(positions)
}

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
