mod detection;
mod game_id;
mod official_plugins;

pub use detection::{find_installed_games, is_installed};
pub use game_id::GameId;
pub use official_plugins::is_official_plugin;

pub(crate) use game_id::ALL_GAME_IDS;
