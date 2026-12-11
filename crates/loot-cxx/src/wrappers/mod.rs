use std::path::Path;

use crate::ffi;

pub mod backup;
pub mod game_id;
pub mod game_settings;
pub mod metadata_revision;
pub mod settings;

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

#[expect(
    clippy::vec_box,
    reason = "Simplifies moving GameSettings objects out of the Vec"
)]
pub(crate) fn find_installed_games(
    games_settings: Vec<Box<game_settings::GameSettings>>,
    xbox_gaming_root_paths: &[&str],
    preferred_ui_languages: &[&str],
) -> Vec<Box<game_settings::GameSettings>> {
    let games_settings: Vec<_> = games_settings
        .into_iter()
        .map(loot_rs::GameSettings::from)
        .collect();

    let xbox_paths: Vec<_> = xbox_gaming_root_paths.iter().map(Path::new).collect();

    loot_rs::find_installed_games(games_settings, &xbox_paths, preferred_ui_languages)
        .into_iter()
        .map(game_settings::GameSettings::from)
        .map(Box::new)
        .collect()
}

pub fn is_installed(
    game_id: ffi::GameId,
    game_folder_name: &str,
    master_filename: &str,
    game_path: &str,
) -> bool {
    loot_rs::is_installed(
        game_id.into(),
        game_folder_name,
        master_filename,
        Path::new(game_path),
    )
}
