use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use crate::game::GameManager;
use crate::plugin_item::{get_plugin_items, map_from_load_order_data};
use crate::{Error, GameSettings, PluginItem, translate};

const GAME_LOCK_POISONED: &str = "game manager lock should not be poisoned";
const NO_CURRENT_GAME: &str = "no current game to get";

#[expect(clippy::exhaustive_enums)]
#[derive(Debug)]
pub enum QueryResult {
    PluginItems(Vec<PluginItem>),
    GetOverlappingPluginsResult(Vec<(PluginItem, bool)>),
    Err(String),
}

pub trait Query: std::fmt::Debug {
    fn execute_logic(&mut self) -> QueryResult;
}

pub(crate) struct GetGameDataQuery {
    game_manager: Arc<RwLock<GameManager>>,
    prelude_path: PathBuf,
    language: String,
    send_progress_update: Box<dyn Fn(String)>,
}

impl std::fmt::Debug for GetGameDataQuery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GetGameDataQuery")
            .field("game_manager", &self.game_manager)
            .field("prelude_path", &self.prelude_path)
            .field("language", &self.language)
            .finish_non_exhaustive()
    }
}

impl GetGameDataQuery {
    pub(crate) fn new(
        game_manager: Arc<RwLock<GameManager>>,
        prelude_path: PathBuf,
        language: String,
        send_progress_update: Box<dyn Fn(String)>,
    ) -> Self {
        Self {
            game_manager,
            prelude_path,
            language,
            send_progress_update,
        }
    }
}

impl Query for GetGameDataQuery {
    fn execute_logic(&mut self) -> QueryResult {
        (self.send_progress_update)(translate(
            "Parsing, merging and evaluating metadata\u{2026}",
        ));

        let Ok(game_manager) = self.game_manager.read() else {
            return QueryResult::Err(GAME_LOCK_POISONED.to_owned());
        };

        let Some(game) = game_manager.current_game() else {
            return QueryResult::Err(NO_CURRENT_GAME.to_owned());
        };

        // If the game's plugins object is empty, this is the first time loading
        // the game data, so also load the metadata lists.
        let is_first_load = game.plugins().is_empty();

        let prelude_path = self.prelude_path.as_path();
        let errors = Arc::new(Mutex::new(Vec::new()));

        let old_groups = game.masterlist_groups();

        std::thread::scope(|scope| {
            let mut handles = Vec::new();

            let e1 = Arc::clone(&errors);
            handles.push(scope.spawn(move || {
                if let Err(e) = game.load_all_installed_plugins(true) {
                    log::error!("Error loading all installed plugins: {e}");

                    match e1.lock() {
                        Ok(mut errors) => {
                            errors.push(format!("error loading installed plugins: {e}"));
                        }
                        Err(e) => log::error!("Failed to lock errors mutex: {e}"),
                    }
                }
            }));

            if is_first_load {
                let e2 = Arc::clone(&errors);
                handles.push(scope.spawn(move || {
                    if let Err(e) = game.load_metadata(prelude_path) {
                        log::error!("Error loading metadata: {e}");

                        match e2.lock() {
                            Ok(mut errors) => errors.push(format!("error loading metadata: {e}")),
                            Err(e) => log::error!("Failed to lock errors mutex: {e}"),
                        }
                    }
                }));
            }

            let e3 = Arc::clone(&errors);
            handles.push(scope.spawn(move || {
                if let Err(e) = game.load_creation_club_plugins() {
                    log::error!("Error loading creation club plugins: {e}");

                    match e3.lock() {
                        Ok(mut errors) => {
                            errors.push(format!("error loading creation club plugins: {e}"));
                        }
                        Err(e) => log::error!("Failed to lock errors mutex: {e}"),
                    }
                }
            }));

            for handle in handles {
                if let Err(e) = handle.join() {
                    log::error!("Background thread panicked: {e:?}");
                }
            }
        });

        let new_groups = game.masterlist_groups();

        if let Err(e) = game.recover_groups(&old_groups, &new_groups) {
            log::error!("Error recovering groups: {e}");

            match errors.lock() {
                Ok(mut errors) => errors.push(format!("error recovering groups: {e}")),
                Err(e) => log::error!("Failed to lock errors mutex: {e}"),
            }
        }

        game.check_for_recovered_groups();

        match errors.lock() {
            Ok(errors) => {
                if !errors.is_empty() {
                    if let [error] = errors.as_slice() {
                        return QueryResult::Err(format!("error getting game data: {error}"));
                    }

                    return QueryResult::Err(format!(
                        "errors getting game data: {}",
                        errors.join("; ")
                    ));
                }
            }
            Err(e) => log::error!("Failed to lock errors mutex: {e}"),
        }

        match get_plugin_items(&game.load_order(), game, &self.language) {
            Ok(x) => QueryResult::PluginItems(x),
            Err(e) => QueryResult::Err(format!(
                "error getting game data: error mapping plugins: {e}"
            )),
        }
    }
}

#[derive(Debug)]
pub(crate) struct ChangeGameQuery {
    game_manager: Arc<RwLock<GameManager>>,
    new_game_settings: GameSettings,
    get_game_data_query: GetGameDataQuery,
}

impl ChangeGameQuery {
    pub(crate) fn new(
        game_manager: Arc<RwLock<GameManager>>,
        new_game_settings: GameSettings,
        prelude_path: PathBuf,
        language: String,
        send_progress_update: Box<dyn Fn(String)>,
    ) -> Self {
        Self {
            game_manager: Arc::clone(&game_manager),
            new_game_settings,
            get_game_data_query: GetGameDataQuery {
                game_manager,
                prelude_path,
                language,
                send_progress_update,
            },
        }
    }
}

impl Query for ChangeGameQuery {
    fn execute_logic(&mut self) -> QueryResult {
        let Ok(mut game_manager) = self.game_manager.write() else {
            return QueryResult::Err(GAME_LOCK_POISONED.to_owned());
        };

        if let Err(e) = game_manager.set_current_game(self.new_game_settings.clone()) {
            return QueryResult::Err(format!("error changing game: {e}"));
        }

        // get_game_data_query also tries to lock the game manager, explicitly
        // drop this lock to prevent a deadlock.
        drop(game_manager);

        self.get_game_data_query.execute_logic()
    }
}

#[derive(Debug)]
pub(crate) struct GetOverlappingPluginsQuery {
    game_manager: Arc<RwLock<GameManager>>,
    language: String,
    plugin_name: String,
}

impl GetOverlappingPluginsQuery {
    pub(crate) fn new(
        game_manager: Arc<RwLock<GameManager>>,
        language: String,
        plugin_name: String,
    ) -> Self {
        Self {
            game_manager,
            language,
            plugin_name,
        }
    }
}

impl Query for GetOverlappingPluginsQuery {
    fn execute_logic(&mut self) -> QueryResult {
        log::debug!(
            "Searching for plugins that overlap with {}",
            self.plugin_name
        );

        let Ok(game_manager) = self.game_manager.read() else {
            return QueryResult::Err(GAME_LOCK_POISONED.to_owned());
        };

        let Some(game) = game_manager.current_game() else {
            return QueryResult::Err(NO_CURRENT_GAME.to_owned());
        };

        if !game.are_plugins_fully_loaded()
            && let Err(e) = game.load_all_installed_plugins(false)
        {
            return QueryResult::Err(format!(
                "error getting overlapping plugins: error loading installed plugins: {e}"
            ));
        }

        let Some(plugin) = game.plugin(&self.plugin_name) else {
            return QueryResult::Err(format!(
                "error getting overlapping plugins: the plugin \"{}\" is not loaded.",
                self.plugin_name
            ));
        };

        match map_from_load_order_data(&game.load_order(), game, |p, i, a| {
            plugin
                .do_records_overlap(p)
                .map_err(Error::from)
                .and_then(|overlap| {
                    PluginItem::new(game.settings().id(), p, game, i, a, &self.language)
                        .map(|p| (p, overlap))
                })
        }) {
            Ok(p) => QueryResult::GetOverlappingPluginsResult(p),
            Err(e) => QueryResult::Err(format!(
                "error getting overlapping plugins: error mapping plugins: {e}"
            )),
        }
    }
}

pub(crate) struct SortPluginsQuery {
    game_manager: Arc<RwLock<GameManager>>,
    language: String,
    unapplied_change_count: Arc<AtomicU8>,
    send_progress_update: Box<dyn Fn(String)>,
}

impl SortPluginsQuery {
    pub(crate) fn new(
        game_manager: Arc<RwLock<GameManager>>,
        language: String,
        unapplied_change_count: Arc<AtomicU8>,
        send_progress_update: Box<dyn Fn(String)>,
    ) -> Self {
        Self {
            game_manager,
            language,
            unapplied_change_count,
            send_progress_update,
        }
    }
}

impl std::fmt::Debug for SortPluginsQuery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SortPluginsQuery")
            .field("game_manager", &self.game_manager)
            .field("language", &self.language)
            .field("unapplied_change_count", &self.unapplied_change_count)
            .finish_non_exhaustive()
    }
}

impl Query for SortPluginsQuery {
    fn execute_logic(&mut self) -> QueryResult {
        log::info!("Beginning sorting operation.");

        (self.send_progress_update)(translate("Sorting load order\u{2026}"));

        let Ok(mut game_manager) = self.game_manager.write() else {
            return QueryResult::Err(GAME_LOCK_POISONED.to_owned());
        };

        let Some(game) = game_manager.current_game_mut() else {
            return QueryResult::Err(NO_CURRENT_GAME.to_owned());
        };

        let plugin_names = match game.sort_plugins() {
            Ok(x) => x,
            Err(e) => return QueryResult::Err(format!("error sorting plugins: {e}")),
        };

        let plugins = match get_plugin_items(&plugin_names, game, &self.language) {
            Ok(x) => x,
            Err(e) => {
                return QueryResult::Err(format!(
                    "error sorting plugins: error mapping plugins: {e}"
                ));
            }
        };

        game.increment_sort_count();
        self.unapplied_change_count
            .update(Ordering::Relaxed, Ordering::Relaxed, |i| {
                i.saturating_add(1)
            });

        log::info!("Sorting operation complete.");

        QueryResult::PluginItems(plugins)
    }
}

#[cfg(test)]
mod tests {
    use tempfile::{TempDir, tempdir};

    use crate::GameId;
    use crate::tests::BLANK_ESP;

    use super::*;

    struct Fixture {
        _temp: TempDir,
        game_manager: GameManager,
    }

    impl Fixture {
        fn copy_plugin(&self, filename: &str) -> PathBuf {
            self.copy_plugin_as(filename, filename)
        }

        fn copy_plugin_as(&self, source_filename: &str, destination_filename: &str) -> PathBuf {
            crate::tests::copy_plugin_as(
                self.game_manager.current_game().unwrap().settings(),
                source_filename,
                destination_filename,
            )
        }
    }

    fn create_game_manager() -> Fixture {
        let temp = tempdir().unwrap();
        let fixture = crate::tests::GameFixture::new(GameId::TES5SE, temp.path());

        let mut game_manager = GameManager::new(fixture.loot_data_path);
        game_manager.set_current_game(fixture.settings).unwrap();

        Fixture {
            _temp: temp,
            game_manager,
        }
    }

    mod get_game_data_query {
        use std::path::Path;

        use libloot::metadata::{File, PluginMetadata};

        use super::*;

        #[test]
        fn should_error_if_there_is_no_current_game() {
            let tempdir = tempdir().unwrap();
            let game_manager =
                Arc::new(RwLock::new(GameManager::new(tempdir.path().to_path_buf())));
            let updates = Arc::new(Mutex::new(Vec::new()));
            let send_progress_update = {
                let updates = Arc::clone(&updates);
                Box::new(move |s| updates.lock().unwrap().push(s))
            };
            let mut query = GetGameDataQuery::new(
                game_manager,
                PathBuf::default(),
                "en".to_owned(),
                send_progress_update,
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => assert_eq!("no current game to get", e),
                r => panic!("Expected error, got {r:?}"),
            }

            assert_eq!(
                vec!["Parsing, merging and evaluating metadata\u{2026}"],
                *updates.lock().unwrap()
            );
        }

        #[test]
        fn should_load_installed_plugins() {
            let fixture = create_game_manager();

            fixture.copy_plugin(BLANK_ESP);

            let game_manager = Arc::new(RwLock::new(fixture.game_manager));

            let mut query = GetGameDataQuery::new(
                Arc::clone(&game_manager),
                PathBuf::default(),
                "en".to_owned(),
                Box::new(|_| {}),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            let plugin_items = match query.execute_logic() {
                QueryResult::PluginItems(p) => p,
                r => panic!("Expected plugin items, got {r:?}"),
            };

            assert_eq!(1, plugin_items.len());
            assert_eq!(BLANK_ESP, plugin_items[0].name);

            assert_eq!(
                BLANK_ESP,
                game_manager
                    .read()
                    .unwrap()
                    .current_game()
                    .unwrap()
                    .plugin(BLANK_ESP)
                    .unwrap()
                    .name()
            );
        }

        #[test]
        fn should_load_creation_club_plugins() {
            let fixture = create_game_manager();

            fixture.copy_plugin(BLANK_ESP);

            let game_manager = Arc::new(RwLock::new(fixture.game_manager));

            let mut query = GetGameDataQuery::new(
                Arc::clone(&game_manager),
                PathBuf::default(),
                "en".to_owned(),
                Box::new(|_| {}),
            );

            let ccc_path = game_manager
                .read()
                .unwrap()
                .current_game()
                .unwrap()
                .settings()
                .game_path()
                .join("Skyrim.ccc");

            std::fs::write(&ccc_path, BLANK_ESP).unwrap();

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::PluginItems(_) => {}
                r => panic!("Expected plugin items, got {r:?}"),
            };

            assert!(
                game_manager
                    .read()
                    .unwrap()
                    .current_game()
                    .unwrap()
                    .is_creation_club_plugin(BLANK_ESP.to_owned())
            );
        }

        #[test]
        fn should_load_metadata_on_first_load() {
            let fixture = create_game_manager();

            fixture.copy_plugin(BLANK_ESP);

            let game_manager = Arc::new(RwLock::new(fixture.game_manager));

            let mut query = GetGameDataQuery::new(
                Arc::clone(&game_manager),
                PathBuf::default(),
                "en".to_owned(),
                Box::new(|_| {}),
            );

            let masterlist_path = game_manager
                .read()
                .unwrap()
                .current_game()
                .unwrap()
                .masterlist_path();

            std::fs::write(&masterlist_path, "bash_tags: [A]").unwrap();

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::PluginItems(p) => p,
                r => panic!("Expected plugin items, got {r:?}"),
            };

            assert_eq!(
                vec!["A".to_owned()],
                game_manager
                    .read()
                    .unwrap()
                    .current_game()
                    .unwrap()
                    .known_bash_tags()
            );

            std::fs::write(&masterlist_path, "bash_tags: [B]").unwrap();

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::PluginItems(p) => p,
                r => panic!("Expected plugin items, got {r:?}"),
            };

            assert_eq!(
                vec!["A".to_owned()],
                game_manager
                    .read()
                    .unwrap()
                    .current_game()
                    .unwrap()
                    .known_bash_tags()
            );
        }

        #[test]
        fn should_error_if_loading_plugins_fails() {
            let fixture = create_game_manager();

            let data_path = fixture
                .game_manager
                .current_game()
                .unwrap()
                .settings()
                .data_path();

            std::fs::remove_dir_all(&data_path).unwrap();
            std::fs::write(&data_path, "").unwrap();

            let mut query = GetGameDataQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                PathBuf::default(),
                "en".to_owned(),
                Box::new(|_| {}),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => {
                    #[cfg(windows)]
                    let expected_err = "error getting game data: error loading installed plugins: The directory name is invalid. (os error 267)";

                    #[cfg(not(windows))]
                    let expected_err = "error getting game data: error loading installed plugins: Not a directory (os error 20)";

                    assert_eq!(expected_err, e);
                }
                r => panic!("Expected error, got {r:?}"),
            }
        }

        #[test]
        fn should_error_if_loading_creation_club_plugins_fails() {
            let fixture = create_game_manager();

            let ccc_path = fixture
                .game_manager
                .current_game()
                .unwrap()
                .settings()
                .game_path()
                .join("Skyrim.ccc");

            std::fs::create_dir_all(&ccc_path).unwrap();

            let mut query = GetGameDataQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                PathBuf::default(),
                "en".to_owned(),
                Box::new(|_| {}),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => {
                    #[cfg(windows)]
                    let expected_err = "error getting game data: error loading creation club plugins: Access is denied. (os error 5)";

                    #[cfg(not(windows))]
                    let expected_err = "error getting game data: error loading creation club plugins: Is a directory (os error 21)";

                    assert_eq!(expected_err, e);
                }
                r => panic!("Expected error, got {r:?}"),
            }
        }

        #[test]
        fn should_error_if_recovering_groups_fails() {
            let fixture = create_game_manager();

            let masterlist_path = fixture
                .game_manager
                .current_game()
                .unwrap()
                .masterlist_path();

            std::fs::write(&masterlist_path, "groups:\n  - name: A\n").unwrap();

            fixture
                .game_manager
                .current_game()
                .unwrap()
                .load_metadata(Path::new(""))
                .unwrap();

            std::fs::write(&masterlist_path, "groups: []").unwrap();

            let userlist_path = fixture.game_manager.current_game().unwrap().userlist_path();

            std::fs::create_dir_all(&userlist_path).unwrap();

            let mut query = GetGameDataQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                PathBuf::default(),
                "en".to_owned(),
                Box::new(|_| {}),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => assert_eq!(
                    "error getting game data: error recovering groups: an I/O error occurred",
                    e
                ),
                r => panic!("Expected error, got {r:?}"),
            }
        }

        #[test]
        fn errors_if_metadata_constraint_evaluation_fails() {
            let mut fixture = create_game_manager();

            std::fs::write(
                fixture
                    .game_manager
                    .current_game()
                    .unwrap()
                    .active_plugins_file_path(),
                format!("*{BLANK_ESP}"),
            )
            .unwrap();

            fixture.copy_plugin(BLANK_ESP);

            let mut metadata = PluginMetadata::new(BLANK_ESP).unwrap();
            metadata.set_requirements(vec![
                File::new(BLANK_ESP.to_owned()).with_constraint("invalid".to_owned()),
            ]);

            fixture
                .game_manager
                .current_game_mut()
                .unwrap()
                .add_user_metadata(metadata);

            let mut query = GetGameDataQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                PathBuf::default(),
                "en".to_owned(),
                Box::new(|_| {}),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => {
                    assert_eq!(
                        "error getting game data: error mapping plugins: failed to evaluate condition",
                        e
                    );
                }
                r => panic!("Expected error, got {r:?}"),
            }
        }

        #[test]
        fn should_report_all_errors_if_multiple_threads_error() {
            let fixture = create_game_manager();

            let data_path = fixture
                .game_manager
                .current_game()
                .unwrap()
                .settings()
                .data_path();

            std::fs::remove_dir_all(&data_path).unwrap();
            std::fs::write(&data_path, "").unwrap();

            let ccc_path = fixture
                .game_manager
                .current_game()
                .unwrap()
                .settings()
                .game_path()
                .join("Skyrim.ccc");

            std::fs::create_dir_all(&ccc_path).unwrap();

            let mut query = GetGameDataQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                PathBuf::default(),
                "en".to_owned(),
                Box::new(|_| {}),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => {
                    let expected_prefix = "errors getting game data: ";
                    assert_eq!(expected_prefix, &e[..expected_prefix.len()]);

                    let mut errors: Vec<_> = e[expected_prefix.len()..].split("; ").collect();
                    errors.sort_unstable();

                    assert_eq!(2, errors.len());

                    #[cfg(windows)]
                    let expected_err =
                        "error loading creation club plugins: Access is denied. (os error 5)";

                    #[cfg(not(windows))]
                    let expected_err =
                        "error loading creation club plugins: Is a directory (os error 21)";

                    assert_eq!(expected_err, errors[0]);

                    #[cfg(windows)]
                    let expected_err = "error loading installed plugins: The directory name is invalid. (os error 267)";

                    #[cfg(not(windows))]
                    let expected_err =
                        "error loading installed plugins: Not a directory (os error 20)";

                    assert_eq!(expected_err, errors[1]);
                }
                r => panic!("Expected error, got {r:?}"),
            }
        }
    }

    mod change_game_query {
        use super::*;

        #[test]
        fn should_change_the_current_game() {
            let fixture = create_game_manager();

            let other_settings = crate::tests::GameFixture::new(
                GameId::TES4,
                &fixture
                    .game_manager
                    .current_game()
                    .unwrap()
                    .settings()
                    .game_path()
                    .parent()
                    .unwrap()
                    .join("other"),
            )
            .settings;

            crate::tests::copy_plugin_as(&other_settings, BLANK_ESP, BLANK_ESP);

            let updates = Arc::new(Mutex::new(Vec::new()));
            let send_progress_update = {
                let updates = Arc::clone(&updates);
                Box::new(move |s| updates.lock().unwrap().push(s))
            };

            let game_manager = Arc::new(RwLock::new(fixture.game_manager));

            let mut query = ChangeGameQuery::new(
                Arc::clone(&game_manager),
                other_settings,
                PathBuf::new(),
                "en".to_owned(),
                send_progress_update,
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            let plugin_items = match query.execute_logic() {
                QueryResult::PluginItems(p) => p,
                r => panic!("Expected plugin items, got {r:?}"),
            };

            assert_eq!(
                GameId::TES4,
                game_manager
                    .read()
                    .unwrap()
                    .current_game()
                    .unwrap()
                    .settings()
                    .id()
            );

            assert_eq!(1, plugin_items.len());
            assert_eq!(BLANK_ESP, plugin_items[0].name);

            assert_eq!(
                vec!["Parsing, merging and evaluating metadata\u{2026}"],
                *updates.lock().unwrap()
            );
        }

        #[test]
        fn should_error_if_new_game_is_not_installed() {
            let fixture = create_game_manager();

            let other_settings = crate::tests::GameFixture::new(
                GameId::TES4,
                &fixture
                    .game_manager
                    .current_game()
                    .unwrap()
                    .settings()
                    .game_path()
                    .parent()
                    .unwrap()
                    .join("other"),
            )
            .settings;

            std::fs::remove_dir_all(other_settings.game_path()).unwrap();

            let mut query = ChangeGameQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                other_settings,
                PathBuf::new(),
                "en".to_owned(),
                Box::new(|_| {}),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => {
                    assert_eq!(
                        "error changing game: The game with folder \"Oblivion-nonÁscii\" cannot be found.",
                        e
                    );
                }
                r => panic!("Expected error, got {r:?}"),
            }
        }
    }

    mod get_overlapping_plugins {
        use libloot::metadata::{File, PluginMetadata};

        use crate::tests::{BLANK_ESM, BLANK_MASTER_DEPENDENT_ESM};

        use super::*;

        #[test]
        fn should_error_if_there_is_no_current_game() {
            let tempdir = tempdir().unwrap();
            let game_manager =
                Arc::new(RwLock::new(GameManager::new(tempdir.path().to_path_buf())));

            let mut query = GetOverlappingPluginsQuery::new(
                game_manager,
                "en".to_owned(),
                BLANK_ESP.to_owned(),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => assert_eq!("no current game to get", e),
                r => panic!("Expected error, got {r:?}"),
            }
        }

        #[test]
        fn should_error_if_loading_plugins_fails() {
            let fixture = create_game_manager();

            let data_path = fixture
                .game_manager
                .current_game()
                .unwrap()
                .settings()
                .data_path();

            std::fs::remove_dir_all(&data_path).unwrap();
            std::fs::write(&data_path, "").unwrap();

            let mut query = GetOverlappingPluginsQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                "en".to_owned(),
                BLANK_ESP.to_owned(),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => {
                    #[cfg(windows)]
                    let expected_err = "error getting overlapping plugins: error loading installed plugins: The directory name is invalid. (os error 267)";

                    #[cfg(not(windows))]
                    let expected_err = "error getting overlapping plugins: error loading installed plugins: Not a directory (os error 20)";

                    assert_eq!(expected_err, e);
                }
                r => panic!("Expected error, got {r:?}"),
            }
        }

        #[test]
        fn should_error_if_the_given_plugin_is_not_installed() {
            let fixture = create_game_manager();

            let mut query = GetOverlappingPluginsQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                "en".to_owned(),
                BLANK_ESP.to_owned(),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => assert_eq!(
                    "error getting overlapping plugins: the plugin \"Blank.esp\" is not loaded.",
                    e
                ),
                r => panic!("Expected error, got {r:?}"),
            }
        }

        #[test]
        fn errors_if_metadata_constraint_evaluation_fails() {
            let mut fixture = create_game_manager();

            std::fs::write(
                fixture
                    .game_manager
                    .current_game()
                    .unwrap()
                    .active_plugins_file_path(),
                format!("*{BLANK_ESP}"),
            )
            .unwrap();

            fixture.copy_plugin(BLANK_ESP);

            let mut metadata = PluginMetadata::new(BLANK_ESP).unwrap();
            metadata.set_requirements(vec![
                File::new(BLANK_ESP.to_owned()).with_constraint("invalid".to_owned()),
            ]);

            fixture
                .game_manager
                .current_game_mut()
                .unwrap()
                .add_user_metadata(metadata);

            let mut query = GetOverlappingPluginsQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                "en".to_owned(),
                BLANK_ESP.to_owned(),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => {
                    assert_eq!(
                        "error getting overlapping plugins: error mapping plugins: failed to evaluate condition",
                        e
                    );
                }
                r => panic!("Expected error, got {r:?}"),
            }
        }

        #[test]
        fn should_return_plugins_and_whether_or_not_they_overlap() {
            let fixture = create_game_manager();

            fixture.copy_plugin(BLANK_ESP);
            fixture.copy_plugin(BLANK_ESM);
            fixture.copy_plugin(BLANK_MASTER_DEPENDENT_ESM);

            let mut query = GetOverlappingPluginsQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                "en".to_owned(),
                BLANK_ESM.to_owned(),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            let result = match query.execute_logic() {
                QueryResult::GetOverlappingPluginsResult(r) => r,
                r => panic!("Expected plugin items, got {r:?}"),
            };

            assert_eq!(3, result.len());
            assert_eq!(BLANK_ESP, result[2].0.name);
            assert!(!result[2].1);
            assert_eq!(BLANK_ESM, result[0].0.name);
            assert!(result[0].1);
            assert_eq!(BLANK_MASTER_DEPENDENT_ESM, result[1].0.name);
            assert!(result[1].1);
        }
    }

    mod sort_plugins_query {
        use libloot::metadata::{File, PluginMetadata};

        use super::*;

        use crate::tests::{BLANK_ESM, BLANK_MASTER_DEPENDENT_ESM};

        #[test]
        fn should_error_if_there_is_no_current_game() {
            let tempdir = tempdir().unwrap();
            let game_manager =
                Arc::new(RwLock::new(GameManager::new(tempdir.path().to_path_buf())));

            let updates = Arc::new(Mutex::new(Vec::new()));
            let send_progress_update = {
                let updates = Arc::clone(&updates);
                Box::new(move |s| updates.lock().unwrap().push(s))
            };

            let mut query = SortPluginsQuery::new(
                game_manager,
                "en".to_owned(),
                Arc::new(AtomicU8::new(0)),
                send_progress_update,
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => assert_eq!("no current game to get", e),
                r => panic!("Expected error, got {r:?}"),
            }

            assert_eq!(vec!["Sorting load order\u{2026}"], *updates.lock().unwrap());
        }

        #[test]
        fn should_error_if_sorting_errors() {
            let mut fixture = create_game_manager();

            fixture.copy_plugin(BLANK_ESM);
            fixture.copy_plugin(BLANK_MASTER_DEPENDENT_ESM);

            let mut metadata = PluginMetadata::new(BLANK_ESM).unwrap();
            metadata.set_load_after_files(vec![File::new(BLANK_MASTER_DEPENDENT_ESM.to_owned())]);

            fixture
                .game_manager
                .current_game_mut()
                .unwrap()
                .add_user_metadata(metadata);

            let mut query = SortPluginsQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                "en".to_owned(),
                Arc::new(AtomicU8::new(0)),
                Box::new(|_| {}),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            match query.execute_logic() {
                QueryResult::Err(e) => assert_eq!(
                    "error sorting plugins: found a cycle: Blank - Master Dependent.esm --[User Load After]-> Blank.esm --[Master]-> Blank - Master Dependent.esm",
                    e
                ),
                r => panic!("Expected error, got {r:?}"),
            }
        }

        #[test]
        fn should_return_plugin_items_and_increment_unapplied_changes_on_success() {
            let fixture = create_game_manager();

            fixture.copy_plugin(BLANK_ESM);
            fixture.copy_plugin(BLANK_MASTER_DEPENDENT_ESM);

            let unapplied_change_count = Arc::new(AtomicU8::new(0));

            let mut query = SortPluginsQuery::new(
                Arc::new(RwLock::new(fixture.game_manager)),
                "en".to_owned(),
                Arc::clone(&unapplied_change_count),
                Box::new(|_| {}),
            );

            #[expect(clippy::wildcard_enum_match_arm)]
            let plugin_items = match query.execute_logic() {
                QueryResult::PluginItems(p) => p,
                r => panic!("Expected plugin items, got {r:?}"),
            };

            assert_eq!(2, plugin_items.len());
            assert_eq!(BLANK_ESM, plugin_items[0].name);
            assert_eq!(BLANK_MASTER_DEPENDENT_ESM, plugin_items[1].name);

            assert_eq!(1, unapplied_change_count.load(Ordering::Relaxed));
        }
    }
}
