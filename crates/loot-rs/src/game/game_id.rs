use std::path::{Path, PathBuf};

#[cfg(test)]
use array_parameterized_test::test_parameter;

use crate::settings::default_masterlist_url;

#[cfg_attr(test, test_parameter)]
pub(crate) const ALL_GAME_IDS: [GameId; 15] = [
    GameId::TES3,
    GameId::TES4,
    GameId::Nehrim,
    GameId::TES5,
    GameId::Enderal,
    GameId::TES5SE,
    GameId::EnderalSE,
    GameId::TES5VR,
    GameId::FO3,
    GameId::FONV,
    GameId::FO4,
    GameId::FO4VR,
    GameId::Starfield,
    GameId::OpenMW,
    GameId::OblivionRemastered,
];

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

    pub(super) fn executable_name(self) -> &'static str {
        match self {
            GameId::TES3 => "Morrowind.exe",
            GameId::TES4 | GameId::Nehrim => "Oblivion.exe",
            GameId::TES5 | GameId::Enderal => "TESV.exe",
            GameId::TES5SE | GameId::EnderalSE => "SkyrimSE.exe",
            GameId::TES5VR => "SkyrimVR.exe",
            GameId::FO3 => "Fallout3.exe",
            GameId::FONV => "FalloutNV.exe",
            GameId::FO4 => "Fallout4.exe",
            GameId::FO4VR => "Fallout4VR.exe",
            GameId::Starfield => "Starfield.exe",
            GameId::OpenMW => {
                if cfg!(windows) {
                    "openmw.exe"
                } else {
                    "openmw"
                }
            }
            GameId::OblivionRemastered =>
            // This is the Steam version's executable, for the Game Pass version it's
            // OblivionRemastered/Binaries/WinGDK/OblivionRemastered-WinGDK-Shipping.exe
            {
                "OblivionRemastered/Binaries/Win64/OblivionRemastered-Win64-Shipping.exe"
            }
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
    pub(crate) fn old_default_repo_url(self) -> Option<&'static str> {
        match self {
            GameId::TES3 => Some("https://github.com/loot/morrowind.git"),
            GameId::TES4 | GameId::Nehrim => Some("https://github.com/loot/oblivion.git"),
            GameId::TES5 => Some("https://github.com/loot/skyrim.git"),
            GameId::Enderal | GameId::EnderalSE => Some("https://github.com/loot/enderal.git"),
            GameId::TES5SE => Some("https://github.com/loot/skyrimse.git"),
            GameId::TES5VR => Some("https://github.com/loot/skyrimvr.git"),
            GameId::FO3 => Some("https://github.com/loot/fallout3.git"),
            GameId::FONV => Some("https://github.com/loot/falloutnv.git"),
            GameId::FO4 => Some("https://github.com/loot/fallout4.git"),
            GameId::FO4VR => Some("https://github.com/loot/fallout4vr.git"),
            GameId::Starfield | GameId::OpenMW | GameId::OblivionRemastered => None,
        }
    }

    #[must_use]
    pub(crate) fn default_masterlist_url(self) -> String {
        default_masterlist_url(self.default_masterlist_repo_name())
    }

    pub(super) fn executable_exists(self, game_path: &Path) -> bool {
        if matches!(
            self,
            GameId::TES5
                | GameId::TES5SE
                | GameId::TES5VR
                | GameId::Enderal
                | GameId::EnderalSE
                | GameId::FO4
                | GameId::FO4VR
                // OpenMW's executable is checked because the game paths
                // /usr/bin and /usr/games may have the same data path, leading
                // to two installs being recorded when there's actually only
                // one.
                | GameId::OpenMW
        ) {
            game_path.join(self.executable_name()).exists()
        } else {
            // Don't bother checking for the games that don't share their master
            // plugin name.
            true
        }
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

#[cfg(test)]
mod tests {
    use array_parameterized_test::parameterized_test;

    use super::*;

    #[parameterized_test(ALL_GAME_IDS)]
    fn default_masterlist_url_should_be_non_empty_for_every_game_id(game_id: GameId) {
        assert_ne!("", game_id.default_masterlist_url());
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn old_default_repo_url_should_be_some_for_games_older_than_starfield_and_openmw(
        game_id: GameId,
    ) {
        if matches!(
            game_id,
            GameId::OpenMW | GameId::Starfield | GameId::OblivionRemastered
        ) {
            assert!(game_id.old_default_repo_url().is_none());
        } else {
            assert!(game_id.old_default_repo_url().is_some());
        }
    }
}
