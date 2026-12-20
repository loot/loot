use std::path::{Path, PathBuf};

use crate::game::GameId;

use super::{GameInstall, InstallSource, LocalisedGameInstallPath, localised_game_install_path};

enum MsGameId {
    Morrowind,
    Oblivion,
    SkyrimSE,
    Fallout3,
    FalloutNV,
    Fallout4,
    Starfield,
    OblivionRemastered,
}

impl MsGameId {
    fn from_game_id(value: GameId) -> Option<Self> {
        match value {
            GameId::TES3 => Some(MsGameId::Morrowind),
            GameId::TES4 => Some(MsGameId::Oblivion),
            GameId::TES5SE => Some(MsGameId::SkyrimSE),
            GameId::FO3 => Some(MsGameId::Fallout3),
            GameId::FONV => Some(MsGameId::FalloutNV),
            GameId::FO4 => Some(MsGameId::Fallout4),
            GameId::Starfield => Some(MsGameId::Starfield),
            GameId::OblivionRemastered => Some(MsGameId::OblivionRemastered),
            GameId::Nehrim
            | GameId::TES5
            | GameId::Enderal
            | GameId::EnderalSE
            | GameId::TES5VR
            | GameId::FO4VR
            | GameId::OpenMW => None,
        }
    }

    fn game_localisation_directories(&self, base_path: &Path) -> Vec<LocalisedGameInstallPath> {
        match self {
            Self::Morrowind => vec![
                LocalisedGameInstallPath::new(base_path.join("Morrowind GOTY English"), "en"),
                LocalisedGameInstallPath::new(base_path.join("Morrowind GOTY French"), "fr"),
                LocalisedGameInstallPath::new(base_path.join("Morrowind GOTY German"), "de"),
            ],
            Self::Oblivion => vec![
                LocalisedGameInstallPath::new(base_path.join("Oblivion GOTY English"), "en"),
                LocalisedGameInstallPath::new(base_path.join("Oblivion GOTY French"), "fr"),
                LocalisedGameInstallPath::new(base_path.join("Oblivion GOTY German"), "de"),
                LocalisedGameInstallPath::new(base_path.join("Oblivion GOTY Italian"), "it"),
                LocalisedGameInstallPath::new(base_path.join("Oblivion GOTY Spanish"), "es"),
            ],
            Self::Fallout3 => vec![
                LocalisedGameInstallPath::new(base_path.join("Fallout 3 GOTY English"), "en"),
                LocalisedGameInstallPath::new(base_path.join("Fallout 3 GOTY French"), "fr"),
                LocalisedGameInstallPath::new(base_path.join("Fallout 3 GOTY German"), "de"),
                LocalisedGameInstallPath::new(base_path.join("Fallout 3 GOTY Italian"), "it"),
                LocalisedGameInstallPath::new(base_path.join("Fallout 3 GOTY Spanish"), "es"),
            ],
            Self::FalloutNV => vec![
                LocalisedGameInstallPath::new(base_path.join("Fallout New Vegas English"), "en"),
                LocalisedGameInstallPath::new(base_path.join("Fallout New Vegas French"), "fr"),
                LocalisedGameInstallPath::new(base_path.join("Fallout New Vegas German"), "de"),
                LocalisedGameInstallPath::new(base_path.join("Fallout New Vegas Italian"), "it"),
                LocalisedGameInstallPath::new(base_path.join("Fallout New Vegas Spanish"), "es"),
            ],
            Self::SkyrimSE | Self::Fallout4 | Self::Starfield | Self::OblivionRemastered => {
                vec![LocalisedGameInstallPath::new(base_path.to_path_buf(), "en")]
            }
        }
    }

    fn game_content_path(&self, xbox_gaming_root_path: &Path) -> PathBuf {
        let folder_name = match self {
            Self::Morrowind => "The Elder Scrolls III- Morrowind (PC)",
            Self::Oblivion => "The Elder Scrolls IV- Oblivion (PC)",
            Self::SkyrimSE => "The Elder Scrolls V- Skyrim Special Edition (PC)",
            Self::Fallout3 => "Fallout 3- Game of the Year Edition (PC)",
            Self::FalloutNV => "Fallout- New Vegas Ultimate Edition (PC)",
            Self::Fallout4 => "Fallout 4 (PC)",
            Self::Starfield => "Starfield",
            Self::OblivionRemastered => "The Elder Scrolls IV- Oblivion Remastered",
        };

        xbox_gaming_root_path.join(folder_name).join("Content")
    }
}

fn find_microsoft_store_game_install<P: AsRef<Path>, S: AsRef<str>>(
    game_id: GameId,
    xbox_gaming_root_paths: &[P],
    preferred_ui_languages: &[S],
) -> Option<GameInstall> {
    let ms_game_id = MsGameId::from_game_id(game_id)?;

    // Search for games installed using newer versions of the Xbox app,
    // which does not create Registry entries for the games. Instead, they
    // go in a configurable location, which can be found by looking for a
    // .GamingRoot file in the root of each mounted drive and reading the
    // location path out of that file. The game folders within that location
    // have fixed names.
    xbox_gaming_root_paths.iter().find_map(|xbox_path| {
        let location_path = ms_game_id.game_content_path(xbox_path.as_ref());
        let paths_to_check = ms_game_id.game_localisation_directories(&location_path);

        localised_game_install_path(game_id, preferred_ui_languages, paths_to_check).map(
            |install_path| GameInstall {
                game_id,
                source: InstallSource::Microsoft,
                install_path,
                local_path: None,
            },
        )
    })
}

pub(super) fn find_game_installs<P: AsRef<Path>, S: AsRef<str>>(
    game_id: GameId,
    xbox_gaming_root_paths: &[P],
    preferred_ui_languages: &[S],
) -> Vec<GameInstall> {
    find_microsoft_store_game_install(game_id, xbox_gaming_root_paths, preferred_ui_languages)
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use array_parameterized_test::{parameterized_test, test_parameter};
    use tempfile::tempdir;

    use super::*;
    use crate::game::ALL_GAME_IDS;
    use crate::game::detection::tests::{assert_game_install, create_valid_game_install};

    #[test_parameter]
    const SUPPORTED_GAME_IDS: [GameId; 8] = [
        GameId::TES3,
        GameId::TES4,
        GameId::TES5SE,
        GameId::FO3,
        GameId::FONV,
        GameId::FO4,
        GameId::Starfield,
        GameId::OblivionRemastered,
    ];

    #[expect(clippy::panic)]
    fn game_content_path(xbox_gaming_root_path: &Path, game_id: GameId) -> PathBuf {
        let game_folder = match game_id {
            GameId::TES3 => "The Elder Scrolls III- Morrowind (PC)",
            GameId::TES4 => "The Elder Scrolls IV- Oblivion (PC)",
            GameId::TES5SE => "The Elder Scrolls V- Skyrim Special Edition (PC)",
            GameId::FO3 => "Fallout 3- Game of the Year Edition (PC)",
            GameId::FONV => "Fallout- New Vegas Ultimate Edition (PC)",
            GameId::FO4 => "Fallout 4 (PC)",
            GameId::Starfield => "Starfield",
            GameId::OblivionRemastered => "The Elder Scrolls IV- Oblivion Remastered",
            GameId::Nehrim
            | GameId::TES5
            | GameId::Enderal
            | GameId::EnderalSE
            | GameId::TES5VR
            | GameId::FO4VR
            | GameId::OpenMW => panic!("Unsupported Microsoft Store game: {game_id}"),
        };

        xbox_gaming_root_path.join(game_folder).join("Content")
    }

    #[expect(clippy::panic)]
    fn create_game_install(xbox_gaming_root_path: &Path, game_id: GameId) -> PathBuf {
        let game_path = game_content_path(xbox_gaming_root_path, game_id);
        let install_path = match game_id {
            GameId::TES3 => game_path.join("Morrowind GOTY English"),
            GameId::TES4 => game_path.join("Oblivion GOTY English"),
            GameId::FO3 => game_path.join("Fallout 3 GOTY English"),
            GameId::FONV => game_path.join("Fallout New Vegas English"),
            GameId::TES5SE | GameId::FO4 | GameId::Starfield | GameId::OblivionRemastered => {
                game_path
            }
            GameId::Nehrim
            | GameId::TES5
            | GameId::Enderal
            | GameId::EnderalSE
            | GameId::TES5VR
            | GameId::FO4VR
            | GameId::OpenMW => panic!("Unsupported Microsoft Store game: {game_id}"),
        };

        create_valid_game_install(game_id, &install_path);
        install_path
    }

    fn assert_single_microsoft_install(
        installs: &[GameInstall],
        game_id: GameId,
        expected_install_path: &Path,
    ) {
        assert_eq!(1, installs.len());
        assert_game_install(
            &installs[0],
            game_id,
            InstallSource::Microsoft,
            expected_install_path,
            None,
        );
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn from_game_id_should_map_supported_games_to_microsoft_store_ids(game_id: GameId) {
        if SUPPORTED_GAME_IDS.contains(&game_id) {
            assert!(MsGameId::from_game_id(game_id).is_some());
        } else {
            assert!(MsGameId::from_game_id(game_id).is_none());
        }
    }

    mod find_game_installs {
        use super::*;

        fn create_oblivion_language_paths(xbox_gaming_root_path: &Path) -> [PathBuf; 2] {
            let content_path = game_content_path(xbox_gaming_root_path, GameId::TES4);
            let spanish_path = content_path.join("Oblivion GOTY Spanish");
            let italian_path = content_path.join("Oblivion GOTY Italian");
            create_valid_game_install(GameId::TES4, &spanish_path);
            create_valid_game_install(GameId::TES4, &italian_path);

            [spanish_path, italian_path]
        }

        #[parameterized_test(SUPPORTED_GAME_IDS)]
        fn should_find_supported_game_install_paths(game_id: GameId) {
            let tempdir = tempdir().unwrap();
            let expected_install_path = create_game_install(tempdir.path(), game_id);

            let installs = find_game_installs::<_, &str>(game_id, &[tempdir.path()], &[]);

            assert_single_microsoft_install(&installs, game_id, &expected_install_path);
        }

        #[test]
        fn should_try_localisation_directories_in_turn_when_no_preferred_languages_are_given() {
            let tempdir = tempdir().unwrap();
            let [_, italian_path] = create_oblivion_language_paths(tempdir.path());

            let installs = find_game_installs::<_, &str>(GameId::TES4, &[tempdir.path()], &[]);

            assert_single_microsoft_install(&installs, GameId::TES4, &italian_path);
        }

        #[test]
        fn should_try_localisation_directories_in_preferred_language_order() {
            let tempdir = tempdir().unwrap();
            let [spanish_path, _] = create_oblivion_language_paths(tempdir.path());

            let installs = find_game_installs(GameId::TES4, &[tempdir.path()], &["es", "it"]);

            assert_single_microsoft_install(&installs, GameId::TES4, &spanish_path);
        }

        #[test]
        fn should_try_localisation_directories_that_are_not_in_preferred_languages_last() {
            let tempdir = tempdir().unwrap();
            let [spanish_path, _] = create_oblivion_language_paths(tempdir.path());
            let content_path = game_content_path(tempdir.path(), GameId::TES4);
            let english_path = content_path.join("Oblivion GOTY English");
            create_valid_game_install(GameId::TES4, &english_path);

            let installs = find_game_installs(GameId::TES4, &[tempdir.path()], &["es"]);

            assert_single_microsoft_install(&installs, GameId::TES4, &spanish_path);
        }
    }
}
