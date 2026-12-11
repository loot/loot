
use std::path::Path;

use crate::ffi;

impl From<loot_rs::GameId> for ffi::GameId {
    fn from(value: loot_rs::GameId) -> Self {
        match value {
            loot_rs::GameId::TES3 => ffi::GameId::tes3,
            loot_rs::GameId::TES4 => ffi::GameId::tes4,
            loot_rs::GameId::Nehrim => ffi::GameId::nehrim,
            loot_rs::GameId::TES5 => ffi::GameId::tes5,
            loot_rs::GameId::Enderal => ffi::GameId::enderal,
            loot_rs::GameId::TES5SE => ffi::GameId::tes5se,
            loot_rs::GameId::EnderalSE => ffi::GameId::enderalse,
            loot_rs::GameId::TES5VR => ffi::GameId::tes5vr,
            loot_rs::GameId::FO3 => ffi::GameId::fo3,
            loot_rs::GameId::FONV => ffi::GameId::fonv,
            loot_rs::GameId::FO4 => ffi::GameId::fo4,
            loot_rs::GameId::FO4VR => ffi::GameId::fo4vr,
            loot_rs::GameId::Starfield => ffi::GameId::starfield,
            loot_rs::GameId::OpenMW => ffi::GameId::openmw,
            loot_rs::GameId::OblivionRemastered => ffi::GameId::oblivionRemastered,
        }
    }
}

impl From<ffi::GameId> for loot_rs::GameId {
    fn from(value: ffi::GameId) -> Self {
        match value {
            ffi::GameId::tes3 => loot_rs::GameId::TES3,
            ffi::GameId::tes4 => loot_rs::GameId::TES4,
            ffi::GameId::nehrim => loot_rs::GameId::Nehrim,
            ffi::GameId::tes5 => loot_rs::GameId::TES5,
            ffi::GameId::enderal => loot_rs::GameId::Enderal,
            ffi::GameId::tes5se => loot_rs::GameId::TES5SE,
            ffi::GameId::enderalse => loot_rs::GameId::EnderalSE,
            ffi::GameId::tes5vr => loot_rs::GameId::TES5VR,
            ffi::GameId::fo3 => loot_rs::GameId::FO3,
            ffi::GameId::fonv => loot_rs::GameId::FONV,
            ffi::GameId::fo4 => loot_rs::GameId::FO4,
            ffi::GameId::fo4vr => loot_rs::GameId::FO4VR,
            ffi::GameId::starfield => loot_rs::GameId::Starfield,
            ffi::GameId::openmw => loot_rs::GameId::OpenMW,
            ffi::GameId::oblivionRemastered => loot_rs::GameId::OblivionRemastered,
            #[expect(clippy::unreachable)]
            x => unreachable!("A game ID value is missing: {x:?}"),
        }
    }
}

pub fn game_name(game_id: ffi::GameId) -> &'static str {
    loot_rs::GameId::from(game_id).game_name()
}
pub fn master_filename(game_id: ffi::GameId) -> &'static str {
    loot_rs::GameId::from(game_id).master_filename()
}

pub fn default_loot_folder_name(game_id: ffi::GameId) -> &'static str {
    loot_rs::GameId::from(game_id).default_loot_folder_name()
}

pub fn default_masterlist_repo_name(game_id: ffi::GameId) -> &'static str {
    loot_rs::GameId::from(game_id).default_masterlist_repo_name()
}

pub fn data_path(game_id: ffi::GameId, game_path: &str) -> String {
    loot_rs::GameId::from(game_id)
        .data_path(Path::new(game_path))
        .to_string_lossy()
        .into_owned()
}
