mod detection;
mod game_id;
mod helpers;
mod official_plugins;
mod validation;

use std::path::{Path, PathBuf};

pub use detection::{find_installed_games, is_installed};
pub use game_id::GameId;
pub use helpers::{describe_cycle, find_removed_plugin_names, resolve_game_file_path};
pub use official_plugins::is_official_plugin;
pub use validation::{create_dirty_edits_warning, get_tag_conflicts, read_bash_tags_file};

pub(crate) use game_id::ALL_GAME_IDS;

use crate::{Error, GameSettings};

const MASTERLIST_FILENAME: &str = "masterlist.yaml";

#[must_use]
pub fn has_plugin_file_extension(game_id: GameId, filename: &str) -> bool {
    if let Some((_, ext)) = filename.rsplit_once('.') {
        ext.eq_ignore_ascii_case("esp")
            || ext.eq_ignore_ascii_case("esm")
            || ext.eq_ignore_ascii_case("esl")
            || (game_id == GameId::OpenMW
                && (ext.eq_ignore_ascii_case("omwaddon")
                    || ext.eq_ignore_ascii_case("omwgame")
                    || ext.eq_ignore_ascii_case("omwscripts")))
    } else {
        false
    }
}

pub fn init_loot_game_folder(loot_data_path: &Path, settings: &GameSettings) -> Result<(), Error> {
    log::info!(
        "Initialising filesystem-related data for game with folder name: {}",
        settings.loot_folder_name()
    );

    if loot_data_path.is_empty() {
        return Err("LOOT data path cannot be empty".into());
    }

    let loot_game_path = get_loot_game_path(loot_data_path, settings.loot_folder_name());
    if !loot_game_path.is_dir() {
        if loot_game_path.exists() {
            return Err(format!(
                "Could not create LOOT folder for game, the path {} exists but is not a directory",
                loot_game_path.display()
            )
            .into());
        }

        if let Some(parent) = loot_game_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut legacy_game_paths = vec![loot_data_path.join(settings.loot_folder_name())];

        if settings.id() == GameId::TES5SE {
            // LOOT v0.10.0 used SkyrimSE as its folder name for Skyrim SE, so
            // migrate from that if it's present.
            legacy_game_paths.insert(0, loot_data_path.join("SkyrimSE"));
        }

        for legacy_path in legacy_game_paths {
            if legacy_path.is_dir() {
                log::info!(
                    "Found a folder for this game in the LOOT data folder, assuming that it's a legacy game folder and moving into the correct subdirectory..."
                );

                std::fs::rename(legacy_path, &loot_game_path)?;
                break;
            }
        }

        std::fs::create_dir_all(&loot_game_path)?;
    }

    let masterlist_path = get_masterlist_path(loot_data_path, settings);
    if !masterlist_path.exists()
        && let Some(games_path) = loot_game_path.parent()
    {
        // The masterlist does not exist, LOOT may already have a copy of it
        // in the default game folder for this game's ID, so try copying it from
        // there.
        copy_masterlist_from_default_game_folder(&masterlist_path, games_path, settings.id())?;
    }

    Ok(())
}

#[must_use]
pub fn get_loot_game_path(loot_data_path: &Path, game_loot_folder_name: &str) -> PathBuf {
    loot_data_path.join("games").join(game_loot_folder_name)
}

fn get_masterlist_path(loot_data_path: &Path, settings: &GameSettings) -> PathBuf {
    get_loot_game_path(loot_data_path, settings.loot_folder_name()).join(MASTERLIST_FILENAME)
}

fn copy_masterlist_from_default_game_folder(
    masterlist_path: &Path,
    games_path: &Path,
    game_id: GameId,
) -> Result<(), Error> {
    const METADATA_FILENAME: &str = "masterlist.yaml.metadata.toml";

    let default_loot_game_path = games_path.join(game_id.default_loot_folder_name());
    let default_masterlist_path = default_loot_game_path.join(MASTERLIST_FILENAME);

    if default_masterlist_path.exists() {
        log::debug!(
            "Copying masterlist from {} to {}",
            default_masterlist_path.display(),
            masterlist_path.display()
        );
        std::fs::copy(&default_masterlist_path, masterlist_path)?;
    }

    // Also remove any existing masterlist.yaml.metadata.toml as it will now
    // be incorrect.
    let metadata_path = masterlist_path
        .parent()
        .unwrap_or(Path::new(""))
        .join(METADATA_FILENAME);
    if metadata_path.exists() {
        std::fs::remove_file(&metadata_path)?;
    }

    // If the source directory has a metadata file, also copy it across.
    let default_metadata_path = default_loot_game_path.join(METADATA_FILENAME);
    if default_metadata_path.exists() {
        log::debug!(
            "Copying masterlist metadata from {} to {}",
            default_metadata_path.display(),
            metadata_path.display()
        );
        std::fs::copy(default_metadata_path, metadata_path)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    mod init_loot_game_folder {
        use super::*;
        use array_parameterized_test::parameterized_test;
        use tempfile::tempdir;

        fn settings(game_id: GameId) -> GameSettings {
            GameSettings::new(game_id, "folder".to_owned())
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_reject_an_empty_loot_data_path(game_id: GameId) {
            let temp_dir = tempdir().unwrap();

            assert_eq!(
                "LOOT data path cannot be empty",
                init_loot_game_folder(Path::new(""), &settings(game_id))
                    .unwrap_err()
                    .to_string()
            );

            let loot_game_path = temp_dir.path().join("games").join("folder");

            assert!(!loot_game_path.exists());
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_create_the_game_folder(game_id: GameId) {
            let temp_dir = tempdir().unwrap();

            init_loot_game_folder(temp_dir.path(), &settings(game_id)).unwrap();

            let loot_game_path = temp_dir.path().join("games").join("folder");

            assert!(loot_game_path.is_dir());
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_reject_a_file_at_the_game_folder_path(game_id: GameId) {
            let temp_dir = tempdir().unwrap();
            let loot_game_path = temp_dir.path().join("games").join("folder");

            std::fs::create_dir_all(loot_game_path.parent().unwrap()).unwrap();
            std::fs::write(&loot_game_path, []).unwrap();

            assert_eq!(
                format!(
                    "Could not create LOOT folder for game, the path {} exists but is not a directory",
                    loot_game_path.display()
                ),
                init_loot_game_folder(temp_dir.path(), &settings(game_id))
                    .unwrap_err()
                    .to_string()
            );
            assert!(loot_game_path.is_file());
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_move_an_existing_legacy_game_folder(game_id: GameId) {
            let temp_dir = tempdir().unwrap();
            let legacy_game_path = temp_dir.path().join("folder");

            std::fs::create_dir_all(&legacy_game_path).unwrap();
            std::fs::write(legacy_game_path.join("file.txt"), []).unwrap();

            init_loot_game_folder(temp_dir.path(), &settings(game_id)).unwrap();

            let loot_game_path = temp_dir.path().join("games").join("folder");

            assert!(!legacy_game_path.exists());
            assert!(loot_game_path.is_dir());
            assert!(loot_game_path.join("file.txt").is_file());
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_not_move_a_file_at_the_legacy_folder_path(game_id: GameId) {
            let temp_dir = tempdir().unwrap();
            let legacy_game_path = temp_dir.path().join("folder");

            std::fs::write(&legacy_game_path, []).unwrap();

            init_loot_game_folder(temp_dir.path(), &settings(game_id)).unwrap();

            let loot_game_path = temp_dir.path().join("games").join("folder");

            assert!(legacy_game_path.is_file());
            assert!(loot_game_path.is_dir());
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_create_the_games_folder_when_migrating(game_id: GameId) {
            let temp_dir = tempdir().unwrap();
            let legacy_game_path = temp_dir.path().join("folder");

            std::fs::create_dir_all(&legacy_game_path).unwrap();
            std::fs::write(legacy_game_path.join("file.txt"), []).unwrap();

            let games_path = temp_dir.path().join("games");

            assert!(!games_path.exists());

            init_loot_game_folder(temp_dir.path(), &settings(game_id)).unwrap();

            let loot_game_path = games_path.join("folder");

            assert!(!legacy_game_path.exists());
            assert!(loot_game_path.is_dir());
            assert!(loot_game_path.join("file.txt").is_file());
        }

        #[test]
        fn should_migrate_the_skyrim_se_legacy_folder() {
            let temp_dir = tempdir().unwrap();
            let legacy_game_path = temp_dir.path().join("SkyrimSE");

            std::fs::create_dir_all(&legacy_game_path).unwrap();
            std::fs::write(legacy_game_path.join("file.txt"), []).unwrap();

            let games_path = temp_dir.path().join("games");

            assert!(!games_path.exists());

            init_loot_game_folder(temp_dir.path(), &settings(GameId::TES5SE)).unwrap();

            let loot_game_path = games_path.join("folder");

            assert!(!legacy_game_path.exists());
            assert!(loot_game_path.is_dir());
            assert!(loot_game_path.join("file.txt").is_file());
        }
    }
}
