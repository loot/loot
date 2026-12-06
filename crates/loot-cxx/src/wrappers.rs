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
