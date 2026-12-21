use crate::game::GameId;

use super::registry::{ReadRegistry, RegistryPath, RegistryRootKey};
use super::{GameInstall, InstallSource, is_valid_game_path};

fn get_registry_paths(game_id: GameId) -> Vec<RegistryPath> {
    get_gog_game_ids(game_id)
        .iter()
        .flat_map(|gog_id| {
            [
                RegistryPath::new(
                    RegistryRootKey::LocalMachine,
                    format!("Software\\GOG.com\\Games\\{gog_id}"),
                    "path",
                ),
                RegistryPath::new(
                    RegistryRootKey::LocalMachine,
                    format!(
                        "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{gog_id}_is1"
                    ),
                    "InstallLocation",
                ),
            ]
        })
        .collect()
}

pub(super) fn get_gog_game_ids(game_id: GameId) -> &'static [&'static str] {
    match game_id {
        GameId::TES3 => &[
            // Game
            "1435828767",
            // GOG Amazon Prime game
            "1432185303",
            // Package
            "1440163901",
        ],
        GameId::TES4 => &[
            // Game
            "1458058109",
            // Package
            "1242989820",
        ],
        GameId::Nehrim => &["1497007810"],
        GameId::TES5SE => &[
            // Game
            "1801825368",
            // Anniversary Upgrade DLC/patch
            "1162721350",
            // Package
            "1711230643",
        ],
        GameId::EnderalSE => &["1708684988"],
        GameId::FO3 => &["1454315831"],
        GameId::FONV => &["1454587428"],
        GameId::FO4 => &[
            // Game
            "1998527297",
            // High res texture pack
            "1408237434",
        ],
        GameId::TES5
        | GameId::Enderal
        | GameId::TES5VR
        | GameId::FO4VR
        | GameId::Starfield
        | GameId::OpenMW
        | GameId::OblivionRemastered => &[],
    }
}

#[cfg(not(windows))]
pub(super) fn get_app_data_folder_name(
    game_id: GameId,
) -> Result<Option<&'static str>, crate::Error> {
    match game_id {
        GameId::TES3 => Ok(None),
        GameId::TES4 | GameId::Nehrim => Ok(Some("Oblivion")),
        GameId::TES5SE => Ok(Some("Skyrim Special Edition GOG")),
        GameId::EnderalSE => Ok(Some("Enderal Special Edition GOG")),
        GameId::FO3 => Ok(Some("Fallout3")),
        GameId::FONV => Ok(Some("FalloutNV")),
        GameId::FO4 => Ok(Some("Fallout4")),
        GameId::TES5
        | GameId::Enderal
        | GameId::TES5VR
        | GameId::FO4VR
        | GameId::Starfield
        | GameId::OpenMW
        | GameId::OblivionRemastered => Err("Unsupported GOG game".into()),
    }
}

pub(super) fn find_game_installs<T: ReadRegistry>(
    registry: &T,
    game_id: GameId,
) -> Vec<GameInstall> {
    let registry_paths = get_registry_paths(game_id);

    registry
        .read_path_values(&registry_paths)
        .into_iter()
        .filter(|install_path| is_valid_game_path(game_id, game_id.master_filename(), install_path))
        .map(|install_path| GameInstall {
            game_id,
            source: InstallSource::Gog,
            install_path,
            local_path: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use array_parameterized_test::parameterized_test;
    use tempfile::tempdir;

    use super::*;
    use crate::game::ALL_GAME_IDS;
    use crate::game::detection::registry::TestRegistry;
    use crate::game::detection::tests::assert_game_install;
    use crate::tests::assert_eq_empty_slice;

    fn registry_with_value(game_id: GameId, value: &str) -> TestRegistry {
        let mut registry = TestRegistry::default();
        if let Some(path) = get_registry_paths(game_id).into_iter().next() {
            registry.set_string_value(path, value.to_owned());
        }
        registry
    }

    fn assert_single_gog_install(
        installs: &[GameInstall],
        game_id: GameId,
        path: &std::path::Path,
    ) {
        assert_eq!(1, installs.len());
        assert_game_install(&installs[0], game_id, InstallSource::Gog, path, None);
    }

    mod get_gog_game_ids {
        use super::*;

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_not_panic_for_any_game_id(game_id: GameId) {
            let _ = get_gog_game_ids(game_id);
        }

        #[test]
        fn should_be_defined_for_supported_games() {
            assert_eq!(get_gog_game_ids(GameId::TES3)[0], "1435828767");
            assert_eq!(get_gog_game_ids(GameId::TES4)[0], "1458058109");
            assert_eq_empty_slice!(&str, get_gog_game_ids(GameId::TES5));
        }
    }

    mod find_game_install {
        use crate::game::detection::tests::create_valid_game_install;

        use super::*;

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_return_empty_if_no_registry_entries_exist(game_id: GameId) {
            assert_eq_empty_slice!(
                GameInstall,
                find_game_installs(&TestRegistry::default(), game_id)
            );
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_ignore_invalid_registry_paths(game_id: GameId) {
            let registry = registry_with_value(game_id, "invalid");

            assert_eq_empty_slice!(GameInstall, find_game_installs(&registry, game_id));
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_find_games_at_valid_registry_paths(game_id: GameId) {
            let tempdir = tempdir().unwrap();
            create_valid_game_install(game_id, tempdir.path());
            let install_path = tempdir.path().to_string_lossy().into_owned();
            let registry = registry_with_value(game_id, &install_path);

            let installs = find_game_installs(&registry, game_id);

            if get_gog_game_ids(game_id).is_empty() {
                assert_eq_empty_slice!(GameInstall, installs);
            } else {
                assert_single_gog_install(&installs, game_id, tempdir.path());
            }
        }
    }
}
