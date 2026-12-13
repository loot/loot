use std::path::Path;

use crate::ffi;

pub mod backup;
pub mod game_id;
pub mod game_settings;
pub mod groups_graph;
pub mod metadata_revision;
pub mod settings;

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

pub fn is_official_plugin(game_id: ffi::GameId, plugin_name: &str) -> bool {
    loot_rs::is_official_plugin(game_id.into(), plugin_name)
}
