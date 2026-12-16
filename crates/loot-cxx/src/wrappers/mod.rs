use std::path::Path;

use crate::ffi;

pub mod backup;
pub mod game_id;
pub mod game_settings;
pub mod groups_graph;
pub mod metadata_revision;
pub mod os;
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

pub fn has_plugin_file_extension(game_id: ffi::GameId, filename: &str) -> bool {
    loot_rs::has_plugin_file_extension(game_id.into(), filename)
}

pub fn resolve_game_file_path(
    game_id: ffi::GameId,
    external_data_paths: &[&str],
    data_path: &str,
    filename: &str,
) -> String {
    let external_data_paths: Vec<_> = external_data_paths.iter().map(Path::new).collect();
    loot_rs::resolve_game_file_path(
        game_id.into(),
        &external_data_paths,
        Path::new(data_path),
        filename,
    )
    .map_or_default(|p| p.to_string_lossy().into_owned())
}

pub fn is_official_plugin(game_id: ffi::GameId, plugin_name: &str) -> bool {
    loot_rs::is_official_plugin(game_id.into(), plugin_name)
}

pub fn init_loot_game_folder(
    loot_data_path: &str,
    settings: &game_settings::GameSettings,
) -> Result<(), loot_rs::Error> {
    loot_rs::init_loot_game_folder(Path::new(loot_data_path), settings.as_ref())
}

pub fn get_loot_game_path(loot_data_path: &str, game_loot_folder_name: &str) -> String {
    loot_rs::get_loot_game_path(Path::new(loot_data_path), game_loot_folder_name)
        .to_string_lossy()
        .into_owned()
}
