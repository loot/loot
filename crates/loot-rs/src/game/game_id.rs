use std::path::{Path, PathBuf};

use crate::settings::default_masterlist_url;

#[expect(clippy::exhaustive_enums)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameId {
    TES3,
    TES4,
    Nehrim,
    TES5,
    Enderal,
    TES5SE,
    EnderalSE,
    TES5VR,
    FO3,
    FONV,
    FO4,
    FO4VR,
    Starfield,
    OpenMW,
    OblivionRemastered,
}

impl GameId {
    #[must_use]
    pub fn game_name(self) -> &'static str {
        match self {
            GameId::TES3 => "TES III: Morrowind",
            GameId::TES4 => "TES IV: Oblivion",
            GameId::Nehrim => "Nehrim - At Fate's Edge",
            GameId::TES5 => "TES V: Skyrim",
            GameId::Enderal => "Enderal: Forgotten Stories",
            GameId::TES5SE => "TES V: Skyrim Special Edition",
            GameId::EnderalSE => "Enderal: Forgotten Stories (Special Edition)",
            GameId::TES5VR => "TES V: Skyrim VR",
            GameId::FO3 => "Fallout 3",
            GameId::FONV => "Fallout: New Vegas",
            GameId::FO4 => "Fallout 4",
            GameId::FO4VR => "Fallout 4 VR",
            GameId::Starfield => "Starfield",
            GameId::OpenMW => "OpenMW",
            GameId::OblivionRemastered => "TES IV: Oblivion Remastered",
        }
    }

    #[must_use]
    pub fn master_filename(self) -> &'static str {
        match self {
            GameId::TES3 => "Morrowind.esm",
            GameId::TES4 | GameId::OblivionRemastered => "Oblivion.esm",
            GameId::Nehrim => "Nehrim.esm",
            GameId::TES5
            | GameId::TES5SE
            | GameId::TES5VR
            | GameId::Enderal
            | GameId::EnderalSE => "Skyrim.esm",
            GameId::FO3 => "Fallout3.esm",
            GameId::FONV => "FalloutNV.esm",
            GameId::FO4 | GameId::FO4VR => "Fallout4.esm",
            GameId::Starfield => "Starfield.esm",
            // This isn't actually a master file, but it's hardcoded to load first,
            // and the value is only used to check the game is installed and to
            // skip fully loading this file before sorting - and omwscripts files
            // don't get loaded anyway.
            GameId::OpenMW => "builtin.omwscripts",
        }
    }

    #[must_use]
    pub fn default_loot_folder_name(self) -> &'static str {
        match self {
            GameId::TES3 => "Morrowind",
            GameId::TES4 => "Oblivion",
            GameId::Nehrim => "Nehrim",
            GameId::TES5 => "Skyrim",
            GameId::Enderal => "Enderal",
            GameId::TES5SE => "Skyrim Special Edition",
            GameId::EnderalSE => "Enderal Special Edition",
            GameId::TES5VR => "Skyrim VR",
            GameId::FO3 => "Fallout3",
            GameId::FONV => "FalloutNV",
            GameId::FO4 => "Fallout4",
            GameId::FO4VR => "Fallout4VR",
            GameId::Starfield => "Starfield",
            GameId::OpenMW => "OpenMW",
            GameId::OblivionRemastered => "Oblivion Remastered",
        }
    }

    #[must_use]
    pub fn default_masterlist_repo_name(self) -> &'static str {
        match self {
            GameId::TES3 | GameId::OpenMW => "morrowind",
            GameId::TES4 | GameId::Nehrim | GameId::OblivionRemastered => "oblivion",
            GameId::TES5 => "skyrim",
            GameId::Enderal | GameId::EnderalSE => "enderal",
            GameId::TES5SE | GameId::TES5VR => "skyrimse",
            GameId::FO3 => "fallout3",
            GameId::FONV => "falloutnv",
            GameId::FO4 | GameId::FO4VR => "fallout4",
            GameId::Starfield => "starfield",
        }
    }

    #[must_use]
    pub(crate) fn default_masterlist_url(self) -> String {
        default_masterlist_url(self.default_masterlist_repo_name())
    }

    #[must_use]
    pub fn data_path(self, game_path: &Path) -> PathBuf {
        match self {
            GameId::TES3 => game_path.join("Data Files"),
            GameId::TES4
            | GameId::Nehrim
            | GameId::TES5
            | GameId::Enderal
            | GameId::TES5SE
            | GameId::EnderalSE
            | GameId::TES5VR
            | GameId::FO3
            | GameId::FONV
            | GameId::FO4
            | GameId::FO4VR
            | GameId::Starfield => game_path.join("Data"),
            // OpenMW's data path is the same as the executable path.
            GameId::OpenMW => openmw_data_path(game_path),
            GameId::OblivionRemastered => game_path
                .join("OblivionRemastered")
                .join("Content")
                .join("Dev")
                .join("ObvData")
                .join("Data"),
        }
    }

    #[must_use]
    pub(crate) fn minimum_header_version(self) -> f32 {
        match self {
            GameId::TES3 | GameId::OpenMW => 1.2,
            GameId::TES4 | GameId::Nehrim | GameId::OblivionRemastered => 0.8,
            GameId::TES5 | GameId::Enderal | GameId::FO3 => 0.94,
            GameId::TES5SE | GameId::EnderalSE | GameId::TES5VR => 1.7,
            GameId::FONV => 1.32,
            GameId::FO4 | GameId::FO4VR => 0.95,
            GameId::Starfield => 0.96,
        }
    }
}

impl std::fmt::Display for GameId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.default_loot_folder_name())
    }
}

#[cfg(windows)]
fn openmw_data_path(game_path: &Path) -> PathBuf {
    game_path.join("resources\\vfs")
}

#[cfg(not(windows))]
fn openmw_data_path(game_path: &Path) -> PathBuf {
    let usr_share_games_path = Path::new("/usr/share/games/openmw/resources/vfs");
    let flatpak_usr_share_games_path = Path::new("/run/host/usr/share/games/openmw/resources/vfs");

    match game_path.to_string_lossy().as_ref() {
        // Ubuntu, Debian
        "/usr/games" => usr_share_games_path.to_path_buf(),
        // Ubuntu, Debian from inside a Flatpak sandbox
        "/run/host/usr/games" => flatpak_usr_share_games_path.to_path_buf(),
        "/usr/bin" => {
            if usr_share_games_path.exists() {
                // Arch
                usr_share_games_path.to_path_buf()
            } else {
                // OpenSUSE
                "/usr/share/openmw/resources/vfs".into()
            }
        }
        "/run/host/usr/bin" => {
            if flatpak_usr_share_games_path.exists() {
                // Arch from inside a Flatpak sandbox
                flatpak_usr_share_games_path.to_path_buf()
            } else {
                // OpenSUSE from inside a Flatpak sandbox
                "/run/host/usr/share/openmw/resources/vfs".into()
            }
        }
        path_str if path_str.ends_with("/app/org.openmw.OpenMW/current/active/files/bin") => {
            // Flatpak
            game_path.join("../share/games/openmw/resources/vfs")
        }
        _ => game_path.join("resources/vfs"),
    }
}
