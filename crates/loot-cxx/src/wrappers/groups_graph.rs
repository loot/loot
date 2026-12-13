use std::path::Path;

use crate::ffi;

pub(crate) fn calculate_graph_layout(
    node_sizes: Vec<ffi::NodeSize>,
    edges: Vec<ffi::Edge>,
) -> Result<Vec<ffi::NodePosition>, loot_rs::Error> {
    let node_sizes: Vec<_> = node_sizes
        .into_iter()
        .map(|n| loot_rs::NodeSize {
            width: n.width,
            height: n.height,
        })
        .collect();

    let edges: Vec<_> = edges
        .into_iter()
        .map(|e| loot_rs::Edge {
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

pub fn load_node_positions(path: &str) -> Result<Vec<ffi::NamedNodePosition>, loot_rs::Error> {
    let positions = loot_rs::load_node_positions(Path::new(path))?
        .into_iter()
        .map(|p| ffi::NamedNodePosition {
            group_name: p.group_name,
            x: p.x,
            y: p.y,
        })
        .collect();

    Ok(positions)
}

pub fn save_node_positions(
    path: &str,
    positions: Vec<ffi::NamedNodePosition>,
) -> Result<(), loot_rs::Error> {
    let positions: Vec<_> = positions
        .into_iter()
        .map(|p| loot_rs::NamedNodePosition {
            group_name: p.group_name,
            x: p.x,
            y: p.y,
        })
        .collect();

    loot_rs::save_node_positions(Path::new(path), &positions)
}
