use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicU8, Ordering},
    },
};

use crate::{
    Error, GameSettings, PluginItem,
    game::GameManager,
    plugin_item::{get_plugin_items, map_from_load_order_data},
    translate,
};

const GAME_LOCK_POISONED: &str = "game manager lock should not be poisoned";
const NO_CURRENT_GAME: &str = "no current game to get";

#[expect(clippy::exhaustive_enums)]
#[derive(Debug)]
pub enum QueryResult {
    PluginItems(Vec<PluginItem>),
    GetOverlappingPluginsResult(Vec<(PluginItem, bool)>),
    Err(String),
}

pub trait Query {
    fn execute_logic(&mut self) -> QueryResult;
}

pub(crate) struct GetGameDataQuery {
    game_manager: Arc<RwLock<GameManager>>,
    prelude_path: PathBuf,
    language: String,
    send_progress_update: Box<dyn Fn(String)>,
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
                        Ok(mut errors) => errors.push(e.to_string()),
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
                            Ok(mut errors) => errors.push(e.to_string()),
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
                        Ok(mut errors) => errors.push(e.to_string()),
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
                Ok(mut errors) => errors.push(e.to_string()),
                Err(e) => log::error!("Failed to lock errors mutex: {e}"),
            }
        }

        game.check_for_recovered_groups();

        match errors.lock() {
            Ok(errors) => {
                if !errors.is_empty() {
                    if let [error] = errors.as_slice() {
                        return QueryResult::Err(format!("Error getting game data: {error}"));
                    }

                    return QueryResult::Err(format!(
                        "Errors getting game data: {}",
                        errors.join("; ")
                    ));
                }
            }
            Err(e) => log::error!("Failed to lock errors mutex: {e}"),
        }

        match get_plugin_items(&game.load_order(), game, &self.language) {
            Ok(x) => QueryResult::PluginItems(x),
            Err(e) => QueryResult::Err(e.to_string()),
        }
    }
}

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
            return QueryResult::Err(e.to_string());
        }

        // get_game_data_query also tries to lock the game manager, explicitly
        // drop this lock to prevent a deadlock.
        drop(game_manager);

        self.get_game_data_query.execute_logic()
    }
}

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
            return QueryResult::Err(e.to_string());
        }

        let Some(plugin) = game.plugin(&self.plugin_name) else {
            return QueryResult::Err(format!(
                "The plugin \"{}\" is not loaded.",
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
            Err(e) => QueryResult::Err(e.to_string()),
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
            Err(e) => return QueryResult::Err(e.to_string()),
        };

        let plugins = match get_plugin_items(&plugin_names, game, &self.language) {
            Ok(x) => x,
            Err(e) => return QueryResult::Err(e.to_string()),
        };

        if !plugins.is_empty() {
            game.increment_sort_count();
            self.unapplied_change_count
                .update(Ordering::Relaxed, Ordering::Relaxed, |i| {
                    i.saturating_add(1)
                });
        }

        log::info!("Sorting operation complete.");

        QueryResult::PluginItems(plugins)
    }
}
