use std::path::PathBuf;

use crate::game::is_installed;
use crate::{Error, Game, GameSettings, init_loot_game_folder};

#[derive(Debug)]
pub(crate) struct GameManager {
    current_game: Option<Game>,
    game_path_override: Option<(String, PathBuf)>,
    loot_data_path: PathBuf,
}

impl GameManager {
    pub(crate) fn new(loot_data_path: PathBuf) -> Self {
        Self {
            current_game: None,
            game_path_override: None,
            loot_data_path,
        }
    }

    #[must_use]
    pub(crate) fn has_current_game(&self) -> bool {
        self.current_game.is_some()
    }

    #[cfg(test)]
    pub(crate) fn game_path_override(&self) -> Option<&(String, PathBuf)> {
        self.game_path_override.as_ref()
    }

    pub(crate) fn set_game_path_override(&mut self, game_folder_name: String, game_path: PathBuf) {
        self.game_path_override = Some((game_folder_name, game_path));
    }

    pub(crate) fn current_game(&self) -> Option<&Game> {
        self.current_game.as_ref()
    }

    pub(crate) fn current_game_mut(&mut self) -> Option<&mut Game> {
        self.current_game.as_mut()
    }

    pub(crate) fn set_current_game(&mut self, game_settings: GameSettings) -> Result<(), Error> {
        if !self.is_game_installed(&game_settings) {
            let message = format!(
                "The game with folder \"{}\" cannot be found.",
                game_settings.loot_folder_name()
            );
            log::error!("{message}");
            return Err(message.into());
        }

        self.current_game = Some(self.create_game_object(game_settings)?);
        Ok(())
    }

    pub(crate) fn update_current_game_settings(
        &mut self,
        game_settings: &[GameSettings],
    ) -> Result<(), Error> {
        log::debug!("Detecting installed games.");

        let Some(current_game) = self.current_game.as_mut() else {
            return Ok(());
        };

        for settings in game_settings {
            if !is_game_installed(self.game_path_override.as_ref(), settings) {
                log::info!(
                    "Could not find paths for game with LOOT folder name \"{}\".",
                    settings.loot_folder_name()
                );
                continue;
            }

            if current_game.settings().loot_folder_name() != settings.loot_folder_name() {
                continue;
            }

            if game_needs_recreating(current_game, settings) {
                self.set_current_game(settings.clone())?;
            } else {
                let current_settings = current_game.settings_mut();

                current_settings.set_name(settings.name().to_owned());
                current_settings.set_minimum_header_version(settings.minimum_header_version());
                current_settings.set_masterlist_source(settings.masterlist_source().to_owned());
            }

            return Ok(());
        }

        let folder_name = current_game.settings().loot_folder_name().to_owned();

        self.current_game = None;

        let message = format!("The current game \"{folder_name}\" is not installed");

        log::error!("{message}");

        Err(message.into())
    }

    pub(crate) fn is_game_installed(&self, game_settings: &GameSettings) -> bool {
        is_game_installed(self.game_path_override.as_ref(), game_settings)
    }

    fn create_game_object(&self, mut game_settings: GameSettings) -> Result<Game, Error> {
        if let Some((folder_name, game_path)) = &self.game_path_override
            && folder_name == game_settings.loot_folder_name()
        {
            game_settings.set_game_path(game_path.clone());
        }

        init_loot_game_folder(&self.loot_data_path, &game_settings)?;
        Game::new(game_settings, self.loot_data_path.clone())
    }
}

fn game_needs_recreating(current_game: &Game, new_settings: &GameSettings) -> bool {
    let current_settings = current_game.settings();
    current_settings.game_path() != new_settings.game_path()
        || current_settings.game_local_path() != new_settings.game_local_path()
        || current_settings.master_filename() != new_settings.master_filename()
}

fn is_game_installed(
    game_path_override: Option<&(String, PathBuf)>,
    game_settings: &GameSettings,
) -> bool {
    let game_path = game_path_override
        .as_ref()
        .filter(|(folder, _)| folder == game_settings.loot_folder_name())
        .map_or_else(|| game_settings.game_path(), |(_, path)| path.as_path());

    is_installed(
        game_settings.id(),
        game_settings.loot_folder_name(),
        game_settings.master_filename(),
        game_path,
    )
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use tempfile::{TempDir, tempdir};

    use crate::GameId;

    use super::*;

    struct Fixture {
        _temp_dir: TempDir,
        game_manager: GameManager,
        loot_data_path: PathBuf,
        install_path: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let temp_dir = tempdir().unwrap();
            let install_path = temp_dir.path().join("game");
            let loot_data_path = temp_dir.path().join("loot-data");

            Self {
                _temp_dir: temp_dir,
                game_manager: GameManager::new(loot_data_path.clone()),
                loot_data_path,
                install_path,
            }
        }

        fn create_install(path: &Path, master_filename: &str) {
            std::fs::create_dir_all(path.join("Data")).unwrap();
            std::fs::write(path.join("Data").join(master_filename), []).unwrap();
            std::fs::write(path.join("TESV.exe"), []).unwrap();
        }

        fn game_settings(&self) -> GameSettings {
            Self::settings(&self.install_path, &self.install_path)
        }

        fn settings(game_path: &Path, local_path: &Path) -> GameSettings {
            let mut settings = GameSettings::new(GameId::TES5, "Skyrim".to_owned());
            settings.set_game_path(game_path.to_path_buf());
            settings.set_game_local_path(Some(local_path.to_path_buf()));
            settings
        }

        fn set_up_current_game(&mut self) {
            Self::create_install(&self.install_path, "Skyrim.esm");
            self.game_manager
                .set_current_game(self.game_settings())
                .unwrap();
        }
    }

    mod update_current_game_settings {
        use super::*;

        #[test]
        fn should_clear_the_current_game_if_it_is_no_longer_installed() {
            let mut fixture = Fixture::new();
            fixture.set_up_current_game();
            let settings = GameSettings::new(GameId::TES4, "Oblivion".to_owned());

            let error = fixture
                .game_manager
                .update_current_game_settings(&[settings])
                .unwrap_err();

            assert_eq!(
                "The current game \"Skyrim\" is not installed",
                error.to_string()
            );
            assert!(!fixture.game_manager.has_current_game());
        }

        #[test]
        fn should_recreate_the_current_game_when_the_game_path_changes() {
            let mut fixture = Fixture::new();
            fixture.set_up_current_game();

            let new_game_path = fixture.install_path.with_file_name("different");
            Fixture::create_install(&new_game_path, "Skyrim.esm");
            let new_settings = Fixture::settings(&new_game_path, &fixture.install_path);
            fixture
                .game_manager
                .update_current_game_settings(&[new_settings])
                .unwrap();

            assert_eq!(
                new_game_path,
                fixture
                    .game_manager
                    .current_game()
                    .unwrap()
                    .settings()
                    .game_path()
            );
        }

        #[test]
        fn should_recreate_the_current_game_when_the_local_path_changes() {
            let mut fixture = Fixture::new();
            fixture.set_up_current_game();

            let new_local_path = fixture.install_path.with_file_name("different-local");
            std::fs::create_dir_all(&new_local_path).unwrap();
            let new_settings = Fixture::settings(&fixture.install_path, &new_local_path);
            fixture
                .game_manager
                .update_current_game_settings(&[new_settings])
                .unwrap();

            assert_eq!(
                Some(new_local_path.as_path()),
                fixture
                    .game_manager
                    .current_game()
                    .unwrap()
                    .settings()
                    .game_local_path()
            );
        }

        #[test]
        fn should_recreate_the_current_game_when_the_master_filename_changes() {
            let mut fixture = Fixture::new();
            fixture.set_up_current_game();
            std::fs::write(fixture.install_path.join("Data").join("different.esm"), []).unwrap();

            let mut new_settings = fixture.game_settings();
            new_settings.set_master_filename("different.esm".to_owned());
            fixture
                .game_manager
                .update_current_game_settings(&[new_settings])
                .unwrap();

            assert_eq!(
                "different.esm",
                fixture
                    .game_manager
                    .current_game()
                    .unwrap()
                    .settings()
                    .master_filename()
            );
        }

        #[test]
        fn should_change_settings_without_recreating_when_game_paths_are_unchanged() {
            let mut fixture = Fixture::new();
            fixture.set_up_current_game();

            let mut new_settings = fixture.game_settings();
            new_settings.set_name("name2".to_owned());
            new_settings.set_minimum_header_version(100.0);
            new_settings.set_masterlist_source("source2".to_owned());

            fixture
                .game_manager
                .update_current_game_settings(&[new_settings])
                .unwrap();

            let current_settings = fixture.game_manager.current_game().unwrap().settings();

            assert_eq!("name2", current_settings.name());
            assert_eq!(100.0, current_settings.minimum_header_version());
            assert_eq!("source2", current_settings.masterlist_source());
        }

        #[test]
        fn should_should_not_error_when_there_is_no_current_game() {
            let settings = GameSettings::new(GameId::TES5, "Skyrim".to_owned());

            let mut game_manager = GameManager::new(PathBuf::default());

            game_manager
                .update_current_game_settings(&[settings])
                .unwrap();

            assert!(!game_manager.has_current_game());
        }
    }

    mod set_current_game {
        use super::*;
        #[test]
        fn should_reject_a_game_that_is_not_installed() {
            let mut fixture = Fixture::new();

            let settings = GameSettings::new(GameId::TES4, "missing".to_owned());

            assert_eq!(
                "The game with folder \"missing\" cannot be found.",
                fixture
                    .game_manager
                    .set_current_game(settings)
                    .unwrap_err()
                    .to_string()
            );
            assert!(!fixture.game_manager.has_current_game());
        }

        #[test]
        fn should_set_the_current_game_and_initialise_its_data() {
            let mut fixture = Fixture::new();
            fixture.set_up_current_game();

            assert_eq!(
                "Skyrim",
                fixture
                    .game_manager
                    .current_game()
                    .unwrap()
                    .settings()
                    .loot_folder_name()
            );
            assert!(crate::get_loot_game_path(&fixture.loot_data_path, "Skyrim").is_dir());
        }
    }
}
