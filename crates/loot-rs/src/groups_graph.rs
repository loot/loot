use rust_sugiyama::configure::{Config, CrossingMinimization};

use crate::Error;

#[derive(Copy, Clone, Debug)]
pub struct NodeSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Copy, Clone, Debug)]
pub struct Edge {
    pub source: usize,
    pub destination: usize,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct NodePosition {
    pub x: f64,
    pub y: f64,
}

pub fn calculate_graph_layout(
    node_sizes: &[NodeSize],
    edges: &[Edge],
) -> Result<Vec<NodePosition>, Error> {
    const VERTEX_SPACING: f64 = 30.0;

    let vertices: Vec<_> = node_sizes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            // Swap the width and height so that the spacing is correct when the
            // graph is rotated to run horizontally.
            u32::try_from(i).map(|i| (i, (n.height, n.width)))
        })
        .collect::<Result<_, _>>()?;

    let edges: Vec<_> = edges
        .iter()
        .map(|e| u32::try_from(e.source).and_then(|s| u32::try_from(e.destination).map(|d| (s, d))))
        .collect::<Result<_, _>>()?;

    let config = Config {
        vertex_spacing: VERTEX_SPACING,
        c_minimization: CrossingMinimization::Median,
        ..Config::default()
    };
    let layouts = rust_sugiyama::from_vertices_and_edges(&vertices, &edges, &config);

    let mut positions: Vec<_> = layouts
        .into_iter()
        .flat_map(|s| s.0)
        // Rotate the graph by 90 degrees to run it left to right.
        .map(|n| (n.0, NodePosition { x: n.1.1, y: n.1.0 }))
        .collect();

    positions.sort_unstable_by_key(|(id, _)| *id);

    Ok(positions.into_iter().map(|(_, p)| p).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[rustfmt::skip]
    #[expect(clippy::too_many_lines, reason = "It's test data formatted concisely.")]
    fn calculate_graph_layout_should_give_readable_positions_for_skyrim_se_masterlist_groups() {
        // These node sizes and edges were obtained by dumping the inputs and
        // output of calculate_graph_layout() when running it for
        // <https://github.com/loot/skyrimse/blob/4a3a51a2166f40b5e6a05c220407291dbfb07c3c/masterlist.yaml>.
        let nodes = [
            NodeSize { width: 73.0,  height: 41.0 },
            NodeSize { width: 113.0, height: 41.0 },
            NodeSize { width: 91.0,  height: 41.0 },
            NodeSize { width: 62.0,  height: 41.0 },
            NodeSize { width: 178.0, height: 41.0 },
            NodeSize { width: 107.0, height: 41.0 },
            NodeSize { width: 136.0, height: 41.0 },
            NodeSize { width: 76.0,  height: 41.0 },
            NodeSize { width: 47.0,  height: 41.0 },
            NodeSize { width: 87.0,  height: 41.0 },
            NodeSize { width: 108.0, height: 41.0 },
            NodeSize { width: 172.0, height: 41.0 },
            NodeSize { width: 128.0, height: 41.0 },
            NodeSize { width: 107.0, height: 41.0 },
            NodeSize { width: 69.0,  height: 41.0 },
            NodeSize { width: 114.0, height: 41.0 },
            NodeSize { width: 67.0,  height: 41.0 },
            NodeSize { width: 66.0,  height: 41.0 },
            NodeSize { width: 120.0, height: 41.0 },
            NodeSize { width: 100.0, height: 41.0 },
            NodeSize { width: 127.0, height: 41.0 },
            NodeSize { width: 54.0,  height: 41.0 },
            NodeSize { width: 112.0, height: 41.0 },
            NodeSize { width: 55.0,  height: 41.0 },
            NodeSize { width: 112.0, height: 41.0 },
            NodeSize { width: 75.0,  height: 41.0 },
            NodeSize { width: 58.0,  height: 41.0 },
            NodeSize { width: 155.0, height: 41.0 },
            NodeSize { width: 70.0,  height: 41.0 },
            NodeSize { width: 103.0, height: 41.0 },
            NodeSize { width: 43.0,  height: 41.0 },
            NodeSize { width: 50.0,  height: 41.0 },
            NodeSize { width: 118.0, height: 41.0 },
            NodeSize { width: 84.0,  height: 41.0 },
            NodeSize { width: 134.0, height: 41.0 },
            NodeSize { width: 99.0,  height: 41.0 },
            NodeSize { width: 116.0, height: 41.0 },
            NodeSize { width: 37.0,  height: 41.0 },
            NodeSize { width: 57.0,  height: 41.0 },
            NodeSize { width: 70.0,  height: 41.0 },
            NodeSize { width: 69.0,  height: 41.0 },
            NodeSize { width: 133.0, height: 41.0 },
            NodeSize { width: 26.0,  height: 41.0 },
            NodeSize { width: 144.0, height: 41.0 },
            NodeSize { width: 95.0,  height: 41.0 },
            NodeSize { width: 73.0,  height: 41.0 },
            NodeSize { width: 69.0,  height: 41.0 },
        ];
        let edges = [
            Edge { source: 1,  destination: 0 },
            Edge { source: 2,  destination: 1 },
            Edge { source: 3,  destination: 2 },
            Edge { source: 4,  destination: 3 },
            Edge { source: 5,  destination: 4 },
            Edge { source: 6,  destination: 5 },
            Edge { source: 7,  destination: 6 },
            Edge { source: 8,  destination: 7 },
            Edge { source: 9,  destination: 8 },
            Edge { source: 10, destination: 9 },
            Edge { source: 11, destination: 10 },
            Edge { source: 12, destination: 11 },
            Edge { source: 13, destination: 12 },
            Edge { source: 14, destination: 13 },
            Edge { source: 15, destination: 14 },
            Edge { source: 16, destination: 15 },
            Edge { source: 17, destination: 16 },
            Edge { source: 18, destination: 17 },
            Edge { source: 19, destination: 18 },
            Edge { source: 20, destination: 19 },
            Edge { source: 21, destination: 20 },
            Edge { source: 22, destination: 21 },
            Edge { source: 23, destination: 22 },
            Edge { source: 24, destination: 23 },
            Edge { source: 25, destination: 24 },
            Edge { source: 26, destination: 25 },
            Edge { source: 27, destination: 26 },
            Edge { source: 28, destination: 27 },
            Edge { source: 29, destination: 28 },
            Edge { source: 30, destination: 29 },
            Edge { source: 31, destination: 30 },
            Edge { source: 32, destination: 26 },
            Edge { source: 33, destination: 32 },
            Edge { source: 33, destination: 31 },
            Edge { source: 34, destination: 33 },
            Edge { source: 35, destination: 34 },
            Edge { source: 36, destination: 35 },
            Edge { source: 37, destination: 36 },
            Edge { source: 38, destination: 37 },
            Edge { source: 39, destination: 38 },
            Edge { source: 40, destination: 39 },
            Edge { source: 41, destination: 40 },
            Edge { source: 42, destination: 41 },
            Edge { source: 43, destination: 42 },
            Edge { source: 44, destination: 43 },
            Edge { source: 45, destination: 44 },
            Edge { source: 46, destination: 45 },
        ];

        let expected_positions = [
            NodePosition { x: 5588.0, y: 35.5 },
            NodePosition { x: 5465.0, y: 35.5 },
            NodePosition { x: 5333.0, y: 35.5 },
            NodePosition { x: 5226.5, y: 35.5 },
            NodePosition { x: 5076.5, y: 35.5 },
            NodePosition { x: 4904.0, y: 35.5 },
            NodePosition { x: 4752.5, y: 35.5 },
            NodePosition { x: 4616.5, y: 35.5 },
            NodePosition { x: 4525.0, y: 35.5 },
            NodePosition { x: 4428.0, y: 35.5 },
            NodePosition { x: 4300.5, y: 35.5 },
            NodePosition { x: 4130.5, y: 35.5 },
            NodePosition { x: 3950.5, y: 35.5 },
            NodePosition { x: 3803.0, y: 35.5 },
            NodePosition { x: 3685.0, y: 35.5 },
            NodePosition { x: 3563.5, y: 35.5 },
            NodePosition { x: 3443.0, y: 35.5 },
            NodePosition { x: 3346.5, y: 35.5 },
            NodePosition { x: 3223.5, y: 35.5 },
            NodePosition { x: 3083.5, y: 35.5 },
            NodePosition { x: 2940.0, y: 35.5 },
            NodePosition { x: 2819.5, y: 35.5 },
            NodePosition { x: 2706.5, y: 35.5 },
            NodePosition { x: 2593.0, y: 35.5 },
            NodePosition { x: 2479.5, y: 35.5 },
            NodePosition { x: 2356.0, y: 35.5 },
            NodePosition { x: 2259.5, y: 35.5 },
            NodePosition { x: 2123.0, y: 0.0 },
            NodePosition { x: 1980.5, y: 0.0 },
            NodePosition { x: 1864.0, y: 0.0 },
            NodePosition { x: 1761.0, y: 0.0 },
            NodePosition { x: 1650.5, y: 0.0 },
            NodePosition { x: 1650.5, y: 71.0 },
            NodePosition { x: 1519.5, y: 35.5 },
            NodePosition { x: 1380.5, y: 35.5 },
            NodePosition { x: 1234.0, y: 35.5 },
            NodePosition { x: 1096.5, y: 35.5 },
            NodePosition { x: 990.0,  y: 35.5 },
            NodePosition { x: 913.0,  y: 35.5 },
            NodePosition { x: 819.5,  y: 35.5 },
            NodePosition { x: 720.0,  y: 35.5 },
            NodePosition { x: 589.0,  y: 35.5 },
            NodePosition { x: 479.5,  y: 35.5 },
            NodePosition { x: 364.5,  y: 35.5 },
            NodePosition { x: 215.0,  y: 35.5 },
            NodePosition { x: 101.0,  y: 35.5 },
            NodePosition { x: 0.0,    y: 35.5 },
        ];

        let positions = calculate_graph_layout(&nodes, &edges).unwrap();

        assert_eq!(expected_positions, positions.as_slice());
    }
}
