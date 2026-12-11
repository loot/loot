mod detection;
mod game_id;

pub use detection::{find_installed_games, is_installed};
pub use game_id::GameId;

pub(crate) use game_id::ALL_GAME_IDS;
