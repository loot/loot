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
