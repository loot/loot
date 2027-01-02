use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, RwLock};

use formatx::formatx;
use jiff::ZonedDateTime;
use libloot::metadata::{Group, MessageType, PluginMetadata};

use crate::game::{GameManager, ReadRegistry, Registry, find_installed_games};
use crate::gettext::{SOURCE_LANGUAGE, set_up_translations};
use crate::groups_graph::{load_node_positions, save_node_positions};
use crate::os::{
    find_xbox_gaming_root_paths, get_executable_directory, get_local_app_data,
    get_preferred_ui_languages,
};
use crate::plugin_item::{get_plugin_items, map_from_load_order_data};
use crate::query::{
    ChangeGameQuery, GetGameDataQuery, GetOverlappingPluginsQuery, Query, SortPluginsQuery,
};
use crate::settings::{SettingsMigrationResult, find_preferred_language};
use crate::{
    Error, FilterSettings, GameId, GameSettings, GeneralSettings, HiddenMessage, Language,
    LoadOrderBackup, LootSettings, MessageSource, MetadataRevision, NamedNodePosition, PluginItem,
    SourcedMessage, WindowPosition, backups::create_backup_zip, translate,
};

const NO_CURRENT_GAME: &str = "no current game to get";

const GAME_MANAGER_LOCK_POISONED: &str = "game manager lock should not be poisoned";

#[derive(Debug)]
pub struct LootPaths {
    docs: PathBuf,
    locales: PathBuf,
    data: PathBuf,
}

impl LootPaths {
    pub fn new(
        loot_app_path: Option<PathBuf>,
        loot_data_path: Option<PathBuf>,
    ) -> Result<Self, Error> {
        let app_path = match loot_app_path {
            Some(path) => path,
            None => get_executable_directory()?,
        };

        let data_path = match loot_data_path {
            Some(path) => path,
            None => get_local_app_data()
                .ok_or("no local app data path")?
                .join("LOOT"),
        };

        #[cfg(windows)]
        {
            Ok(Self {
                docs: app_path.join("docs"),
                locales: app_path.join("resources").join("l10n"),
                data: data_path,
            })
        }

        #[cfg(target_os = "linux")]
        {
            let prefix_path = app_path.parent().map_or_default(Path::to_path_buf);
            Ok(Self {
                docs: prefix_path.join("share").join("doc").join("loot"),
                locales: prefix_path.join("share").join("locale"),
                data: data_path,
            })
        }

        #[cfg(not(any(windows, target_os = "linux")))]
        {
            let _ = app_path;
            let _ = data;
            Err("unsupported platform".into())
        }
    }

    #[must_use]
    pub fn readme_path(&self) -> &Path {
        &self.docs
    }

    #[must_use]
    pub fn locales_path(&self) -> &Path {
        &self.locales
    }

    #[must_use]
    pub fn loot_data_path(&self) -> &Path {
        &self.data
    }

    #[must_use]
    pub fn settings_path(&self) -> PathBuf {
        self.data.join("settings.toml")
    }

    #[must_use]
    pub fn themes_path(&self) -> PathBuf {
        self.data.join("themes")
    }

    #[must_use]
    pub fn log_path(&self) -> PathBuf {
        self.data.join("LOOTDebugLog.txt")
    }

    #[must_use]
    pub fn prelude_path(&self) -> PathBuf {
        self.data.join("prelude").join("prelude.yaml")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledGame {
    pub name: String,
    pub folder_name: String,
}

#[derive(Debug)]
pub struct LootState {
    paths: LootPaths,
    xbox_gaming_root_paths: Vec<PathBuf>,
    preferred_ui_languages: Vec<String>,
    init_messages: Vec<SourcedMessage>,
    settings: LootSettings,
    unapplied_change_count: Arc<AtomicU8>,
    auto_sort: bool,
    game_manager: Arc<RwLock<GameManager>>,
    registry: Box<dyn ReadRegistry>,
}

impl LootState {
    #[must_use]
    pub fn new(paths: LootPaths) -> Self {
        let loot_data_path = paths.loot_data_path().to_path_buf();
        Self {
            paths,
            xbox_gaming_root_paths: find_xbox_gaming_root_paths(),
            preferred_ui_languages: get_preferred_ui_languages(),
            init_messages: Vec::new(),
            settings: LootSettings::default(),
            unapplied_change_count: Arc::new(AtomicU8::new(0)),
            auto_sort: false,
            game_manager: Arc::new(RwLock::new(GameManager::new(loot_data_path))),
            registry: Box::new(Registry),
        }
    }

    pub fn init(
        &mut self,
        cmd_line_game: Option<&str>,
        cmd_line_game_path: Option<&Path>,
        auto_sort: bool,
    ) -> Result<(), Error> {
        let lazy_message_creators = self.load_settings();

        log::set_max_level(if self.settings.general_settings.enable_debug_logging {
            log::LevelFilter::Trace
        } else {
            log::LevelFilter::Info
        });

        let language = &self.settings.general_settings.language;
        if language != SOURCE_LANGUAGE
            && let Err(e) = set_up_translations(language, self.paths.locales_path())
        {
            log::error!("Failed to set up translations for language {language}: {e}");
        }

        for creator in lazy_message_creators {
            self.init_messages.push(creator()?);
        }

        if self.preferred_ui_languages.is_empty() && language.len() > 1 {
            self.preferred_ui_languages.push(language.clone());
        }

        self.apply_cli_options(cmd_line_game, cmd_line_game_path, auto_sort);

        let game_settings = self.settings.game_settings.clone();
        self.enrich_and_store_game_settings(game_settings)?;
        self.set_initial_game(cmd_line_game)?;

        Ok(())
    }

    #[must_use]
    pub fn is_first_run(&self) -> bool {
        self.settings.last_version.as_deref() != Some(env!("CARGO_PKG_VERSION"))
    }

    #[must_use]
    pub fn init_messages(&self) -> &[SourcedMessage] {
        &self.init_messages
    }

    #[must_use]
    pub fn get_installed_games(&self) -> Vec<InstalledGame> {
        self.settings
            .game_settings
            .iter()
            .filter(|s| {
                #[expect(
                    clippy::expect_used,
                    reason = "If the lock is poisoned, CXX's panic handler will abort the process"
                )]
                self.game_manager
                    .read()
                    .expect(GAME_MANAGER_LOCK_POISONED)
                    .is_game_installed(s)
            })
            .inspect(|s| {
                log::trace!(
                    "Recording installed game folder name: {}",
                    s.loot_folder_name()
                );
            })
            .map(|s| InstalledGame {
                name: s.name().to_owned(),
                folder_name: s.loot_folder_name().to_owned(),
            })
            .collect()
    }

    #[must_use]
    pub fn has_unapplied_changes(&self) -> bool {
        self.unapplied_change_count.load(Ordering::Relaxed) > 0
    }

    pub fn increment_unapplied_change_count(&self) {
        self.unapplied_change_count
            .update(Ordering::Relaxed, Ordering::Relaxed, |i| {
                i.saturating_add(1)
            });
    }

    pub fn decrement_unapplied_change_count(&self) {
        self.unapplied_change_count
            .update(Ordering::Relaxed, Ordering::Relaxed, |i| {
                i.saturating_sub(1)
            });
    }

    pub fn create_loot_data_backup(&self) -> Result<Option<PathBuf>, Error> {
        let timestamp = ZonedDateTime::now().strftime("%Y%m%dT%H%M%S%z");

        let backup_path = self
            .paths
            .loot_data_path()
            .join("backups")
            .join(format!("LOOT-backup-{timestamp}.zip"));

        let created = create_backup_zip(self.paths.loot_data_path(), &backup_path)?;

        if created {
            Ok(Some(backup_path))
        } else {
            Ok(None)
        }
    }

    #[must_use]
    pub fn get_current_language_locale(&self) -> &str {
        &self.settings.general_settings.language
    }

    #[must_use]
    pub fn get_theme(&self) -> &str {
        &self.settings.general_settings.theme
    }

    #[must_use]
    pub fn get_prelude_source(&self) -> &str {
        &self.settings.general_settings.prelude_source
    }

    #[must_use]
    pub fn is_auto_sort_enabled(&self) -> bool {
        self.auto_sort
    }

    #[must_use]
    pub fn is_masterlist_update_before_sort_enabled(&self) -> bool {
        self.settings.general_settings.update_masterlist_before_sort
    }

    #[must_use]
    pub fn is_loot_update_check_enabled(&self) -> bool {
        self.settings.general_settings.enable_loot_update_check
    }

    #[must_use]
    pub fn is_no_sorting_changes_dialog_enabled(&self) -> bool {
        self.settings.general_settings.use_no_sorting_changes_dialog
    }

    #[must_use]
    pub fn get_filters(&self) -> FilterSettings {
        self.settings.filters
    }

    #[must_use]
    pub fn get_main_window_position(&self) -> Option<WindowPosition> {
        self.settings.main_window_position
    }

    #[must_use]
    pub fn get_groups_editor_window_position(&self) -> Option<WindowPosition> {
        self.settings.groups_editor_window_position
    }

    #[must_use]
    pub fn get_compare_load_orders_window_position(&self) -> Option<WindowPosition> {
        self.settings.compare_load_orders_window_position
    }

    #[must_use]
    pub fn get_general_settings(&self) -> &GeneralSettings {
        &self.settings.general_settings
    }

    #[must_use]
    pub fn get_game_settings(&self) -> &[GameSettings] {
        &self.settings.game_settings
    }

    #[must_use]
    pub fn get_languages(&self) -> &[Language] {
        &self.settings.languages
    }

    pub fn store_main_window_position(&mut self, position: WindowPosition) {
        self.settings.main_window_position = Some(position);
    }

    pub fn store_groups_editor_window_position(&mut self, position: WindowPosition) {
        self.settings.groups_editor_window_position = Some(position);
    }

    pub fn store_compare_load_orders_window_position(&mut self, position: WindowPosition) {
        self.settings.compare_load_orders_window_position = Some(position);
    }

    pub fn store_filters(&mut self, filters: FilterSettings) {
        self.settings.filters = filters;
    }

    pub fn record_current_game_hidden_messages(&mut self) -> Result<(), Error> {
        let game_manager = self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?;
        let game = game_manager.current_game().ok_or(NO_CURRENT_GAME)?;

        if let Some(settings) = self
            .settings
            .game_settings
            .iter_mut()
            .find(|settings| settings.loot_folder_name() == game.settings().loot_folder_name())
        {
            settings.set_hidden_messages(game.settings().hidden_messages().to_vec());
        }

        Ok(())
    }

    pub fn record_settings(
        &mut self,
        general_settings: GeneralSettings,
        game_settings: Vec<GameSettings>,
    ) -> Result<(), Error> {
        self.settings.general_settings = general_settings;
        self.enrich_and_store_game_settings(game_settings)
    }

    pub fn update_last_game(&mut self) -> Result<(), Error> {
        self.settings.last_game = self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .map(|g| g.settings().loot_folder_name().to_owned());

        Ok(())
    }

    pub fn update_last_version(&mut self) {
        self.settings.last_version = Some(env!("CARGO_PKG_VERSION").to_owned());
    }

    pub fn save_settings(&self) -> Result<(), Error> {
        self.settings.save(&self.paths.settings_path())
    }

    #[must_use]
    pub fn loot_data_path(&self) -> &Path {
        self.paths.loot_data_path()
    }

    #[must_use]
    pub fn themes_path(&self) -> PathBuf {
        self.paths.themes_path()
    }

    #[must_use]
    pub fn prelude_path(&self) -> PathBuf {
        self.paths.prelude_path()
    }

    #[must_use]
    pub fn readme_path(&self) -> &Path {
        self.paths.readme_path()
    }

    pub fn has_current_game(&self) -> Result<bool, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .has_current_game())
    }

    pub fn current_game_id(&self) -> Result<GameId, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .settings()
            .id())
    }

    pub fn current_game_name(&self) -> Result<String, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .settings()
            .name()
            .to_owned())
    }

    pub fn current_game_folder_name(&self) -> Result<String, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .settings()
            .loot_folder_name()
            .to_owned())
    }

    pub fn does_current_game_support_light_plugins(&self) -> Result<bool, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .supports_light_plugins())
    }

    pub fn does_current_game_support_medium_plugins(&self) -> Result<bool, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .supports_medium_plugins())
    }

    pub fn current_game_hidden_messages(&self) -> Result<Vec<HiddenMessage>, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .settings()
            .hidden_messages()
            .to_vec())
    }

    pub fn plugin_has_hidden_messages(&self, plugin_name: &str) -> Result<bool, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .settings()
            .plugin_has_hidden_messages(plugin_name))
    }

    pub fn has_hidden_general_messages(&self) -> Result<bool, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .settings()
            .has_hidden_general_messages())
    }

    pub fn set_current_game_hidden_messages(
        &self,
        hidden_messages: Vec<HiddenMessage>,
    ) -> Result<(), Error> {
        self.game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game_mut()
            .ok_or(NO_CURRENT_GAME)?
            .settings_mut()
            .set_hidden_messages(hidden_messages);
        Ok(())
    }

    pub fn hide_current_game_message(
        &self,
        plugin_name: &str,
        message_text: &str,
    ) -> Result<(), Error> {
        self.game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game_mut()
            .as_mut()
            .ok_or(NO_CURRENT_GAME)?
            .settings_mut()
            .hide_message(Some(plugin_name), message_text);
        Ok(())
    }

    pub fn is_current_game_load_order_ambiguous(&self) -> Result<bool, Error> {
        self.game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .is_load_order_ambiguous()
    }

    pub fn current_game_load_order(&self) -> Result<Vec<String>, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .load_order())
    }

    pub fn current_game_load_order_as_text_table<S: AsRef<str>>(
        &self,
        plugin_names: &[S],
    ) -> Result<String, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .load_order_as_text_table(plugin_names))
    }

    pub fn find_current_game_load_order_backups(&self) -> Result<Vec<LoadOrderBackup>, Error> {
        self.game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .find_load_order_backups()
    }

    pub fn set_current_game_load_order(&self, load_order: &[&str]) -> Result<(), Error> {
        self.game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game_mut()
            .ok_or(NO_CURRENT_GAME)?
            .set_load_order(load_order)
    }

    pub fn back_up_current_load_order(&self, name: &str) -> Result<(), Error> {
        self.game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .create_load_order_backup(name)
    }

    pub fn redate_current_game_plugins(&self) -> Result<(), Error> {
        self.game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game_mut()
            .ok_or(NO_CURRENT_GAME)?
            .redate_plugins()
    }

    pub fn current_game_masterlist_source(&self) -> Result<String, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .settings()
            .masterlist_source()
            .to_owned())
    }

    pub fn current_game_masterlist_path(&self) -> Result<PathBuf, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .masterlist_path())
    }

    pub fn current_game_old_messages_path(&self) -> Result<PathBuf, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .old_messages_path())
    }

    pub fn current_game_active_plugins_file_path(&self) -> Result<PathBuf, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .active_plugins_file_path())
    }

    pub fn create_masterlist_revision_summary(&self) -> Result<MetadataRevision, Error> {
        MetadataRevision::read_for_display(
            &self
                .game_manager
                .read()
                .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
                .current_game()
                .ok_or(NO_CURRENT_GAME)?
                .masterlist_path(),
        )
    }

    pub fn current_game_plugin_count(&self) -> Result<usize, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .plugins()
            .len())
    }

    pub fn current_game_file_exists(&self, file: &str) -> Result<bool, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .file_exists(file))
    }

    pub fn current_game_general_messages(&self) -> Result<Vec<SourcedMessage>, Error> {
        self.game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .messages(
                self.get_current_language_locale(),
                self.settings
                    .general_settings
                    .warn_on_case_sensitive_game_paths,
            )
    }

    pub fn current_game_known_bash_tags(&self) -> Result<Vec<String>, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .known_bash_tags())
    }

    pub fn current_game_masterlist_groups(&self) -> Result<Vec<Group>, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .masterlist_groups())
    }

    pub fn current_game_user_groups(&self) -> Result<Vec<Group>, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .user_groups())
    }

    pub fn current_game_group_names(&self) -> Result<Vec<String>, Error> {
        Ok(self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .groups()
            .iter()
            .map(|group| group.name().to_owned())
            .collect())
    }

    pub fn current_game_user_metadata(
        &self,
        plugin_name: &str,
    ) -> Result<Option<PluginMetadata>, Error> {
        self.game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .user_metadata(plugin_name, false)
    }

    pub fn current_game_non_user_metadata(
        &self,
        plugin_name: &str,
    ) -> Result<Option<PluginMetadata>, Error> {
        let game_manager = self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?;
        let game = game_manager.current_game().ok_or(NO_CURRENT_GAME)?;

        let Some(plugin) = game.plugin(plugin_name) else {
            return Ok(None);
        };

        game.non_user_metadata(&plugin)
    }

    pub fn metadata_as_bbcode_yaml(&self, plugin_name: &str) -> Result<String, Error> {
        self.game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .metadata_as_bbcode_yaml(plugin_name)
    }

    pub fn load_current_game_metadata(&self) -> Result<(), Error> {
        let game_manager = self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?;
        let game = game_manager.current_game().ok_or(NO_CURRENT_GAME)?;

        let old_groups = game.masterlist_groups();

        game.load_metadata(&self.paths.prelude_path())?;

        let new_groups = game.masterlist_groups();

        game.recover_groups(&old_groups, &new_groups)?;

        game.check_for_recovered_groups();

        Ok(())
    }

    pub fn check_for_current_game_recovered_groups(&self) -> Result<(), Error> {
        self.game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .check_for_recovered_groups();

        Ok(())
    }

    pub fn append_current_game_message(&self, message: SourcedMessage) -> Result<(), Error> {
        self.game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .append_message(message);

        Ok(())
    }

    pub fn set_current_game_user_groups(&self, groups: Vec<Group>) -> Result<(), Error> {
        self.game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game_mut()
            .ok_or(NO_CURRENT_GAME)?
            .set_user_groups(groups);

        Ok(())
    }

    pub fn add_current_game_user_metadata(&self, metadata: PluginMetadata) -> Result<(), Error> {
        self.game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game_mut()
            .ok_or(NO_CURRENT_GAME)?
            .add_user_metadata(metadata);

        Ok(())
    }

    pub fn apply_current_game_user_metadata(&self, metadata: PluginMetadata) -> Result<(), Error> {
        let mut game_manager = self
            .game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?;
        let game = game_manager.current_game_mut().ok_or(NO_CURRENT_GAME)?;

        if metadata.has_name_only() {
            log::trace!("Erasing the existing userlist entry.");
            game.clear_user_metadata(metadata.name());
        } else {
            log::trace!("Adding new metadata to new userlist entry.");
            game.add_user_metadata(metadata);
        }

        game.save_user_metadata()
    }

    pub fn clear_current_game_user_metadata(
        &self,
        plugin_name: &str,
    ) -> Result<Option<PluginItem>, Error> {
        log::debug!("Clearing user metadata for plugin {plugin_name}");

        let mut game_manager = self
            .game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?;
        let game = game_manager.current_game_mut().ok_or(NO_CURRENT_GAME)?;

        game.clear_user_metadata(plugin_name);
        game.save_user_metadata()?;

        // Explicitly drop lock to avoid deadlock, because create_plugin_item()
        // also acquires a lock.
        let load_order = game.load_order();
        drop(game_manager);

        self.create_plugin_item(plugin_name, &load_order)
    }

    pub fn clear_all_current_game_user_metadata(&self) -> Result<Vec<PluginItem>, Error> {
        log::debug!("Clearing all user metadata.");

        let mut game_manager = self
            .game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?;
        let game = game_manager.current_game_mut().ok_or(NO_CURRENT_GAME)?;

        let userlist_plugins: Vec<_> = game
            .load_order()
            .into_iter()
            .filter(|n| game.user_metadata(n, false).is_ok_and(|m| m.is_some()))
            .collect();

        game.clear_all_user_metadata();
        game.save_user_metadata()?;

        log::trace!(
            "Re-deriving display metadata for {} plugins that had user metadata",
            userlist_plugins.len()
        );

        get_plugin_items(
            &userlist_plugins,
            game,
            &self.settings.general_settings.language,
        )
    }

    pub fn save_current_game_user_metadata(&self) -> Result<(), Error> {
        self.game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .save_user_metadata()
    }

    pub fn load_group_node_positions(&self) -> Result<Vec<NamedNodePosition>, Error> {
        let file_path = self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .group_node_positions_path();

        load_node_positions(&file_path)
    }

    pub fn save_group_node_positions(&self, positions: &[NamedNodePosition]) -> Result<(), Error> {
        let file_path = self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game()
            .ok_or(NO_CURRENT_GAME)?
            .group_node_positions_path();

        save_node_positions(&file_path, positions)
    }

    pub fn cancel_sort(&self) -> Result<Vec<(String, Option<u32>)>, Error> {
        log::trace!("User has rejected sorted load order, discarding it");

        self.decrement_unapplied_change_count();

        let mut game_manager = self
            .game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?;
        let game = game_manager.current_game_mut().ok_or(NO_CURRENT_GAME)?;

        game.decrement_sort_count();

        map_from_load_order_data(&game.load_order(), game, |p, i, _| {
            Ok((p.name().to_owned(), i))
        })
    }

    pub fn apply_sorted_load_order(&self, plugin_names: &[&str]) -> Result<(), Error> {
        self.game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .current_game_mut()
            .ok_or(NO_CURRENT_GAME)?
            .set_load_order(plugin_names)?;

        self.decrement_unapplied_change_count();
        Ok(())
    }

    pub fn create_plugin_item<S: AsRef<str>>(
        &self,
        plugin_name: &str,
        load_order: &[S],
    ) -> Result<Option<PluginItem>, Error> {
        let game_manager = self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?;
        let game = game_manager.current_game().ok_or(NO_CURRENT_GAME)?;

        if let Some(plugin) = game.plugin(plugin_name) {
            PluginItem::new(
                game.settings().id(),
                &plugin,
                game,
                game.active_load_order_index(&plugin, load_order),
                game.is_plugin_active(plugin_name),
                &self.settings.general_settings.language,
            )
            .map(Some)
        } else {
            Ok(None)
        }
    }

    pub fn create_plugin_items(&self) -> Result<Vec<PluginItem>, Error> {
        let game_manager = self
            .game_manager
            .read()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?;
        let game = game_manager.current_game().ok_or(NO_CURRENT_GAME)?;

        get_plugin_items(
            &game.load_order(),
            game,
            &self.settings.general_settings.language,
        )
    }

    pub fn create_change_game_query(
        &self,
        game_folder_name: &str,
        send_progress_update: Box<dyn Fn(String)>,
    ) -> Result<Box<dyn Query>, Error> {
        let Some(game_settings) = self
            .settings
            .game_settings
            .iter()
            .find(|s| s.loot_folder_name() == game_folder_name)
        else {
            log::error!("Could not find settings for game with folder name {game_folder_name}");
            return Err(format!(
                "Could not find settings for game with folder name \"{game_folder_name}\""
            )
            .into());
        };

        Ok(Box::new(ChangeGameQuery::new(
            Arc::clone(&self.game_manager),
            game_settings.clone(),
            self.prelude_path(),
            self.settings.general_settings.language.clone(),
            send_progress_update,
        )))
    }

    #[must_use]
    pub fn create_get_game_data_query(
        &self,
        send_progress_update: Box<dyn Fn(String)>,
    ) -> Box<dyn Query> {
        Box::new(GetGameDataQuery::new(
            Arc::clone(&self.game_manager),
            self.prelude_path(),
            self.settings.general_settings.language.clone(),
            send_progress_update,
        ))
    }

    #[must_use]
    pub fn create_get_overlapping_plugins_query(&self, plugin_name: &str) -> Box<dyn Query> {
        Box::new(GetOverlappingPluginsQuery::new(
            Arc::clone(&self.game_manager),
            self.settings.general_settings.language.clone(),
            plugin_name.to_owned(),
        ))
    }

    #[must_use]
    pub fn create_sort_plugins_query(
        &self,
        send_progress_update: Box<dyn Fn(String)>,
    ) -> Box<dyn Query> {
        Box::new(SortPluginsQuery::new(
            Arc::clone(&self.game_manager),
            self.settings.general_settings.language.clone(),
            Arc::clone(&self.unapplied_change_count),
            send_progress_update,
        ))
    }

    fn load_settings(&mut self) -> Vec<Box<dyn Fn() -> Result<SourcedMessage, Error>>> {
        let settings_path = self.paths.settings_path();

        if settings_path.exists() {
            match self
                .settings
                .load(&settings_path, &self.preferred_ui_languages)
            {
                Ok(s) => add_settings_migration_messages(s),
                Err(e) => {
                    log::error!("Failed to load settings: {e}");

                    vec![Box::new(move || {
                        // This error message contains untranslatable
                        // descriptive text. It's probably still better to
                        // include it than to leave it in the log, since the
                        // detail is necessary to help the user resolve the
                        // issue.
                        Ok(SourcedMessage::from_plain_text(
                            libloot::metadata::MessageType::Error,
                            MessageSource::Init,
                            // translators: This error is displayed when LOOT is
                            //              unable to load its own settings
                            //              file. The placeholder is for
                            //              additional detail about what went
                            //              wrong.
                            &formatx!(translate("Error: Settings parsing failed. {0}"), e)?,
                        ))
                    })]
                }
            }
        // There's no settings file on first run (e.g. on Linux, where there's
        // no installer to create one), so pick a language here instead.
        } else if let Some(language) =
            find_preferred_language(&self.preferred_ui_languages, &self.settings.languages)
        {
            self.settings.general_settings.language = language;
            Vec::new()
        } else {
            Vec::new()
        }
    }

    fn apply_cli_options(
        &mut self,
        game_folder_name: Option<&str>,
        game_path: Option<&Path>,
        auto_sort: bool,
    ) {
        let game_folder_name = game_folder_name.filter(|name| !name.is_empty());
        let game_path = game_path.filter(|path| !path.as_os_str().is_empty());

        if auto_sort && game_folder_name.is_none() {
            self.add_init_error(
                // translators: --auto-sort and --game are command-line
                //              arguments and shouldn't be translated.
                &translate("Error: --auto-sort was passed but no --game parameter was provided."),
            );
        } else {
            self.auto_sort = auto_sort;
        }

        if let Some(game_path) = game_path {
            if let Some(game_folder_name) = game_folder_name {
                #[expect(
                    clippy::expect_used,
                    reason = "If the lock is poisoned, CXX's panic handler will abort the process"
                )]
                self.game_manager
                    .write()
                    .expect(GAME_MANAGER_LOCK_POISONED)
                    .set_game_path_override(game_folder_name.to_owned(), game_path.to_path_buf());
            } else {
                self.add_init_error(&translate(
                    // translators: --game and --game-path are command-line
                    //              arguments and shouldn't be translated.
                    "Error: --game-path was passed but no --game parameter was provided.",
                ));
            }
        }
    }

    fn set_initial_game(&mut self, cli_game_value: Option<&str>) -> Result<(), Error> {
        let preferred_game = cli_game_value
            .filter(|game| !game.is_empty())
            .or_else(|| {
                (self.settings.general_settings.default_game != "auto")
                    .then_some(self.settings.general_settings.default_game.as_str())
            })
            .or_else(|| {
                self.settings
                    .last_game
                    .as_deref()
                    .filter(|game| *game != "auto")
            });

        let mut game_manager = self
            .game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?;

        let game_settings = self
            .settings
            .game_settings
            .iter()
            .find(|settings| {
                preferred_game == Some(settings.loot_folder_name())
                    && game_manager.is_game_installed(settings)
            })
            .or_else(|| {
                self.settings
                    .game_settings
                    .iter()
                    .find(|settings| game_manager.is_game_installed(settings))
            })
            .cloned();

        let Some(game_settings) = game_settings else {
            log::error!("Initial game could not be selected: no supported games were detected");

            drop(game_manager);

            self.add_init_error(&translate(
                "No supported games were detected. Try running the launcher(s) for the supported game(s) that you have installed (e.g. press \"Play\" in Steam or GOG Galaxy), then restarting LOOT.",
            ));
            return Ok(());
        };

        log::trace!(
            "Found installed game folder name: {}",
            game_settings.loot_folder_name()
        );

        let folder_name = game_settings.loot_folder_name().to_owned();

        if let Err(error) = game_manager.set_current_game(game_settings) {
            log::error!("Initial game could not be set: {error}");

            drop(game_manager);

            self.add_init_error(&formatx!(
                translate("The initial game with folder name \"{0}\" could not be set. If it is installed, try running its launcher then restarting LOOT."),
                folder_name
            )?);
        }

        Ok(())
    }

    fn add_init_error(&mut self, message: &str) {
        self.init_messages.push(SourcedMessage::from_plain_text(
            libloot::metadata::MessageType::Error,
            MessageSource::Init,
            message,
        ));
    }

    fn enrich_and_store_game_settings(
        &mut self,
        game_settings: Vec<GameSettings>,
    ) -> Result<(), Error> {
        let all_game_settings = find_installed_games(
            game_settings,
            &self.xbox_gaming_root_paths,
            &self.preferred_ui_languages,
            &self.registry,
        );

        self.game_manager
            .write()
            .map_err(|_e| GAME_MANAGER_LOCK_POISONED)?
            .update_current_game_settings(&all_game_settings)?;

        self.settings.game_settings = all_game_settings;

        Ok(())
    }
}

fn add_settings_migration_messages(
    result: SettingsMigrationResult,
) -> Vec<Box<dyn Fn() -> Result<SourcedMessage, Error>>> {
    let mut lazy_message_creators: Vec<Box<dyn Fn() -> Result<SourcedMessage, Error>>> = Vec::new();

    if result.prelude_migration_failed {
        lazy_message_creators.push(Box::new(|| Ok(SourcedMessage::from_plain_text(
            MessageType::Warn,
            MessageSource::Init,
            &translate(
                "Your masterlist prelude repository URL and branch settings could not be migrated! You can check your LOOTDebugLog.txt (you can get to it through the File menu) for more information.",
            ),
        ))));
    }

    if result.masterlist_migration_failed {
        lazy_message_creators.push(Box::new(|| Ok(SourcedMessage::from_plain_text(
            MessageType::Warn,
            MessageSource::Init,
            &translate(
                "Your masterlist repository URL and branch settings could not be migrated! You can check your LOOTDebugLog.txt (you can get to it through the File menu) for more information.",
            ),
        ))));
    }

    lazy_message_creators
}

#[cfg(test)]
mod tests {
    use super::*;

    mod loot_paths {
        use super::*;

        #[test]
        fn readme_path_should_use_the_app_path() {
            #[cfg(windows)]
            let (app_path, expected_path) =
                (PathBuf::from("app"), PathBuf::from("app").join("docs"));

            #[cfg(target_os = "linux")]
            let (app_path, expected_path) = (
                PathBuf::from("prefix").join("app"),
                PathBuf::from("prefix")
                    .join("share")
                    .join("doc")
                    .join("loot"),
            );

            let paths = LootPaths::new(Some(app_path), Some(PathBuf::new())).unwrap();

            assert_eq!(expected_path, paths.readme_path());
        }

        #[test]
        fn locales_path_should_use_the_app_path() {
            #[cfg(windows)]
            let (app_path, expected_path) = (
                PathBuf::from("app"),
                PathBuf::from("app").join("resources").join("l10n"),
            );

            #[cfg(target_os = "linux")]
            let (app_path, expected_path) = (
                PathBuf::from("prefix").join("app"),
                PathBuf::from("prefix").join("share").join("locale"),
            );

            let paths = LootPaths::new(Some(app_path), Some(PathBuf::new())).unwrap();

            assert_eq!(expected_path, paths.locales_path());
        }

        #[test]
        fn settings_path_should_use_the_data_path() {
            let data_path = PathBuf::from("data");
            let paths = LootPaths::new(Some(PathBuf::new()), Some(data_path.clone())).unwrap();

            assert_eq!(data_path.join("settings.toml"), paths.settings_path());
        }

        #[test]
        fn log_path_should_use_the_data_path() {
            let data_path = PathBuf::from("data");
            let paths = LootPaths::new(Some(PathBuf::new()), Some(data_path.clone())).unwrap();

            assert_eq!(data_path.join("LOOTDebugLog.txt"), paths.log_path());
        }

        #[test]
        fn prelude_path_should_use_the_data_path() {
            let data_path = PathBuf::from("data");
            let paths = LootPaths::new(Some(PathBuf::new()), Some(data_path.clone())).unwrap();

            assert_eq!(
                data_path.join("prelude").join("prelude.yaml"),
                paths.prelude_path()
            );
        }

        #[test]
        fn app_path_should_default_to_the_executable_directory() {
            let app_path = get_executable_directory().unwrap();
            let paths = LootPaths::new(None, Some(PathBuf::new())).unwrap();

            #[cfg(windows)]
            assert_eq!(app_path, paths.readme_path().parent().unwrap());
            #[cfg(target_os = "linux")]
            assert_eq!(
                app_path.parent().unwrap().join("share").join("locale"),
                paths.locales_path()
            );
        }

        mod loot_data_path {
            use super::*;

            #[test]
            fn should_default_to_local_app_data_slash_loot() {
                let expected_path = get_local_app_data().unwrap().join("LOOT");
                let paths = LootPaths::new(Some(PathBuf::from("app")), None).unwrap();

                assert_eq!(expected_path, paths.loot_data_path());
                assert_eq!(
                    Some("LOOT"),
                    paths.loot_data_path().file_name().and_then(|n| n.to_str())
                );
                assert!(
                    !paths
                        .loot_data_path()
                        .parent()
                        .unwrap()
                        .as_os_str()
                        .is_empty()
                );
            }

            #[test]
            fn should_use_the_given_path() {
                let data_path = PathBuf::from("foo");
                let paths = LootPaths::new(Some(PathBuf::new()), Some(data_path.clone())).unwrap();

                assert_eq!(data_path, paths.loot_data_path());
            }
        }
    }

    mod loot_state {
        use libloot::metadata::File;
        use tempfile::{TempDir, tempdir};

        use crate::game::TestRegistry;
        use crate::tests::{
            BLANK_DIFFERENT_ESM, BLANK_ESM, BLANK_ESP, BLANK_MASTER_DEPENDENT_ESM, GameFixture,
            assert_eq_empty_slice,
        };

        use super::*;

        struct Fixture {
            tempdir: TempDir,
            state: LootState,
        }

        impl Fixture {
            fn copy_plugin(&self, filename: &str) -> PathBuf {
                self.copy_plugin_as(filename, filename)
            }

            fn copy_plugin_as(&self, source_filename: &str, destination_filename: &str) -> PathBuf {
                crate::tests::copy_plugin_as(
                    self.state
                        .game_manager
                        .read()
                        .unwrap()
                        .current_game()
                        .unwrap()
                        .settings(),
                    source_filename,
                    destination_filename,
                )
            }
        }

        fn create_state() -> Fixture {
            let tempdir = tempdir().unwrap();
            let loot_app_path = tempdir.path().join("app");
            let loot_data_path = tempdir.path().join("local").join("loot");

            std::fs::create_dir_all(&loot_app_path).unwrap();
            std::fs::create_dir_all(&loot_data_path).unwrap();

            let mut state =
                LootState::new(LootPaths::new(Some(loot_app_path), Some(loot_data_path)).unwrap());

            state.registry = Box::new(TestRegistry::default());

            Fixture { tempdir, state }
        }

        fn create_initialised_state() -> Fixture {
            let mut fixture = create_state();

            fixture.state.settings.game_settings =
                vec![GameFixture::new(GameId::TES4, fixture.tempdir.path()).settings];

            fixture.state.init(None, None, false).unwrap();

            fixture
        }

        mod init {

            use crate::{get_loot_game_path, tests::assert_eq_empty_slice};

            use super::*;

            fn no_games_error() -> SourcedMessage {
                SourcedMessage::from_plain_text(
                    MessageType::Error,
                    MessageSource::Init,
                    "No supported games were detected. Try running the launcher(s) for the supported game(s) that you have installed (e.g. press \"Play\" in Steam or GOG Galaxy), then restarting LOOT.",
                )
            }

            #[test]
            fn should_not_error_if_the_language_mo_file_does_not_exist() {
                let mut fixture = create_state();

                let settings = toml::toml! {
                    language = "fr"
                };

                std::fs::write(
                    fixture.state.loot_data_path().join("settings.toml"),
                    settings.to_string(),
                )
                .unwrap();

                fixture.state.init(None, None, false).unwrap();

                assert_eq!("fr", fixture.state.get_general_settings().language);
            }

            #[test]
            #[ignore = "This test checks global state that is also modified by all other init tests, it will only reliably pass when run on its own."]
            fn should_set_log_level_to_trace_if_debug_logging_is_enabled() {
                let mut fixture = create_state();

                let settings = toml::toml! {
                    enableDebugLogging = true
                };

                std::fs::write(
                    fixture.state.loot_data_path().join("settings.toml"),
                    settings.to_string(),
                )
                .unwrap();

                fixture.state.init(None, None, false).unwrap();

                assert!(fixture.state.get_general_settings().enable_debug_logging);
                assert_eq!(log::LevelFilter::Trace, log::max_level());
            }

            #[test]
            #[ignore = "This test checks global state that is also modified by all other init tests, it will only reliably pass when run on its own."]
            fn should_set_log_level_to_info_if_debug_logging_is_disabled() {
                let mut fixture = create_state();

                let settings = toml::toml! {
                    enableDebugLogging = false
                };

                std::fs::write(
                    fixture.state.loot_data_path().join("settings.toml"),
                    settings.to_string(),
                )
                .unwrap();

                fixture.state.init(None, None, false).unwrap();

                assert!(!fixture.state.get_general_settings().enable_debug_logging);
                assert_eq!(log::LevelFilter::Info, log::max_level());
            }

            #[test]
            fn should_add_init_error_message_if_loading_settings_fails() {
                let mut fixture = create_state();

                std::fs::write(
                    fixture.state.loot_data_path().join("settings.toml"),
                    "enableDebugLogging = invalid-value",
                )
                .unwrap();

                fixture.state.init(None, None, false).unwrap();

                assert_eq!(
                    vec![
                        SourcedMessage::from_plain_text(
                            MessageType::Error,
                            MessageSource::Init,
                            "Error: Settings parsing failed. TOML parse error at line 1, column 22\n  |\n1 | enableDebugLogging = invalid-value\n  |                      ^^^^^^^^^^^^^\ninvalid float, expected `inf`\n"
                        ),
                        no_games_error()
                    ],
                    fixture.state.init_messages()
                );
            }

            #[test]
            fn should_add_init_warning_messages_if_settings_migrations_fail() {
                let mut fixture = create_state();

                let settings = toml::toml! {
                    preludeRepo = "https://loot.test/loot/prelude.git"
                    [[games]]
                    gameId = "Oblivion"
                    name = "TES IV: Oblivion"
                    folder = "Oblivion"
                    repo = "https://loot.test/loot/oblivion.git"
                };

                std::fs::write(
                    fixture.state.loot_data_path().join("settings.toml"),
                    settings.to_string(),
                )
                .unwrap();

                fixture.state.init(None, None, false).unwrap();

                assert_eq!(
                    vec![
                        SourcedMessage::from_plain_text(
                            MessageType::Warn,
                            MessageSource::Init,
                            "Your masterlist prelude repository URL and branch settings could not be migrated! You can check your LOOTDebugLog.txt (you can get to it through the File menu) for more information."
                        ),
                        SourcedMessage::from_plain_text(
                            MessageType::Warn,
                            MessageSource::Init,
                            "Your masterlist repository URL and branch settings could not be migrated! You can check your LOOTDebugLog.txt (you can get to it through the File menu) for more information."
                        ),
                        no_games_error()
                    ],
                    fixture.state.init_messages()
                );
            }

            #[test]
            fn should_set_language_to_the_first_preferred_supported_language_if_no_settings_file_exists()
             {
                let mut fixture = create_state();

                // Overwrite preferred languages to avoid variation between
                // test environments.
                fixture.state.preferred_ui_languages = vec!["fr-FR".to_owned()];

                fixture.state.init(None, None, false).unwrap();

                assert_eq!("fr", fixture.state.get_general_settings().language);
            }

            #[test]
            fn should_not_change_language_if_preferred_language_is_not_supported() {
                let mut fixture = create_state();

                // Fake LOOT's default settings only supporting languages that
                // are unlikely to be OS preferred UI languages (Latin and
                // Sanskrit).
                fixture.state.settings.general_settings.language = "la".to_owned();
                fixture.state.settings.languages = vec![Language {
                    locale: "sa".to_owned(),
                    name: "Sanskrit".to_owned(),
                }];

                fixture.state.init(None, None, false).unwrap();

                assert_eq!("la", fixture.state.get_general_settings().language);
            }

            #[test]
            fn should_add_current_language_to_preferred_if_preferred_is_empty() {
                let mut fixture = create_state();

                // Fake there being no preferred languages.
                fixture.state.preferred_ui_languages.clear();

                fixture.state.init(None, None, false).unwrap();

                assert_eq!(vec!["en".to_owned()], fixture.state.preferred_ui_languages);
            }

            #[test]
            fn should_not_add_current_language_to_preferred_if_preferred_and_language_are_empty() {
                let mut fixture = create_state();

                // Fake there being no preferred languages.
                fixture.state.preferred_ui_languages.clear();
                fixture.state.settings.general_settings.language = String::new();

                fixture.state.init(None, None, false).unwrap();

                assert_eq_empty_slice!(String, fixture.state.preferred_ui_languages);
            }

            #[test]
            fn should_add_init_error_message_if_auto_sort_is_true_and_no_game_folder_is_given() {
                let mut fixture = create_state();

                fixture.state.init(None, None, true).unwrap();

                assert_eq!(
                    vec![
                        SourcedMessage::from_plain_text(
                            MessageType::Error,
                            MessageSource::Init,
                            "Error: --auto-sort was passed but no --game parameter was provided."
                        ),
                        no_games_error()
                    ],
                    fixture.state.init_messages()
                );

                assert!(!fixture.state.auto_sort);
            }

            #[test]
            fn should_add_init_error_message_if_auto_sort_is_true_and_an_empty_game_folder_is_given()
             {
                let mut fixture = create_state();

                fixture.state.init(Some(""), None, true).unwrap();

                assert_eq!(
                    vec![
                        SourcedMessage::from_plain_text(
                            MessageType::Error,
                            MessageSource::Init,
                            "Error: --auto-sort was passed but no --game parameter was provided."
                        ),
                        no_games_error()
                    ],
                    fixture.state.init_messages()
                );

                assert!(!fixture.state.auto_sort);
            }

            #[test]
            fn should_set_auto_sort_true_if_it_and_a_game_are_given_on_cli() {
                let mut fixture = create_state();

                fixture.state.init(Some("Oblivion"), None, true).unwrap();
                assert_eq!(vec![no_games_error()], fixture.state.init_messages());

                assert!(fixture.state.auto_sort);
            }

            #[test]
            fn should_add_init_error_message_if_game_path_is_non_empty_and_game_folder_is_none() {
                let mut fixture = create_state();

                fixture
                    .state
                    .init(None, Some(Path::new("path")), false)
                    .unwrap();

                assert_eq!(
                    vec![
                        SourcedMessage::from_plain_text(
                            MessageType::Error,
                            MessageSource::Init,
                            "Error: --game-path was passed but no --game parameter was provided."
                        ),
                        no_games_error()
                    ],
                    fixture.state.init_messages()
                );

                assert_eq!(
                    None,
                    fixture
                        .state
                        .game_manager
                        .read()
                        .unwrap()
                        .game_path_override()
                );
            }

            #[test]
            fn should_add_init_error_message_if_game_path_is_non_empty_and_game_folder_is_empty() {
                let mut fixture = create_state();

                fixture
                    .state
                    .init(Some(""), Some(Path::new("path")), false)
                    .unwrap();

                assert_eq!(
                    vec![
                        SourcedMessage::from_plain_text(
                            MessageType::Error,
                            MessageSource::Init,
                            "Error: --game-path was passed but no --game parameter was provided."
                        ),
                        no_games_error()
                    ],
                    fixture.state.init_messages()
                );

                assert_eq!(
                    None,
                    fixture
                        .state
                        .game_manager
                        .read()
                        .unwrap()
                        .game_path_override()
                );
            }

            #[test]
            fn should_treat_empty_game_path_as_no_game_path() {
                let mut fixture = create_state();

                fixture
                    .state
                    .init(Some(""), Some(Path::new("")), false)
                    .unwrap();

                assert_eq!(vec![no_games_error()], fixture.state.init_messages());

                assert_eq!(
                    None,
                    fixture
                        .state
                        .game_manager
                        .read()
                        .unwrap()
                        .game_path_override()
                );
            }

            #[test]
            fn should_set_game_path_override_to_given_path_for_given_game() {
                let mut fixture = create_state();

                let game_folder = "Oblivion";
                let game_path = Path::new("C:\\Games\\Oblivion");

                fixture
                    .state
                    .init(Some(game_folder), Some(game_path), false)
                    .unwrap();

                assert_eq!(vec![no_games_error()], fixture.state.init_messages());

                assert_eq!(
                    Some(&(game_folder.to_owned(), game_path.to_owned())),
                    fixture
                        .state
                        .game_manager
                        .read()
                        .unwrap()
                        .game_path_override()
                );
            }

            // This test is Windows-only because the Registry lookups are only
            // done on Windows and all discovery on Linux uses paths relative to
            // things like the user's home directory.
            #[cfg(windows)]
            #[test]
            fn should_update_game_settings_with_found_installed_games() {
                use crate::game::{RegistryPath, RegistryRootKey};

                let mut fixture = create_state();
                let game_fixture = GameFixture::new(GameId::TES4, fixture.tempdir.path());

                let mut registry = TestRegistry::default();
                registry.set_string_value(
                    RegistryPath::new(
                        RegistryRootKey::LocalMachine,
                        "Software\\Bethesda Softworks\\Oblivion".to_owned(),
                        "Installed Path",
                    ),
                    game_fixture
                        .settings
                        .game_path()
                        .to_string_lossy()
                        .into_owned(),
                );

                fixture.state.registry = Box::new(registry);

                assert_eq_empty_slice!(GameSettings, fixture.state.get_game_settings());

                fixture.state.init(None, None, false).unwrap();

                let mut expected = GameSettings::new(GameId::TES4, "Oblivion".to_owned());
                expected.set_game_path(game_fixture.settings.game_path().to_path_buf());

                assert_eq!(vec![expected], fixture.state.get_game_settings());

                assert_eq_empty_slice!(SourcedMessage, fixture.state.init_messages());
            }

            #[test]
            fn should_add_init_error_message_if_no_supported_games_detected() {
                let mut fixture = create_state();

                fixture.state.init(None, None, false).unwrap();

                assert_eq_empty_slice!(GameSettings, fixture.state.get_game_settings());

                assert_eq!(vec![no_games_error()], fixture.state.init_messages());
            }

            #[test]
            fn should_set_initial_game_to_non_empty_cli_game_if_given() {
                let mut fixture = create_state();

                let tes3 = GameFixture::new(GameId::TES3, fixture.tempdir.path()).settings;
                let tes4 = GameFixture::new(GameId::TES4, fixture.tempdir.path()).settings;
                let tes5 = GameFixture::new(GameId::TES5, fixture.tempdir.path()).settings;
                let fo3 = GameFixture::new(GameId::FO3, fixture.tempdir.path()).settings;

                fixture.state.settings.general_settings.default_game =
                    tes5.loot_folder_name().to_owned();
                fixture.state.settings.last_game = Some(tes4.loot_folder_name().to_owned());
                fixture.state.settings.game_settings =
                    vec![tes3.clone(), tes4.clone(), tes5.clone(), fo3.clone()];

                fixture
                    .state
                    .init(Some(fo3.loot_folder_name()), None, false)
                    .unwrap();

                assert_eq!(
                    fo3.loot_folder_name(),
                    fixture.state.current_game_folder_name().unwrap()
                );
            }

            #[test]
            fn should_set_initial_game_to_default_game_if_cli_game_is_empty() {
                let mut fixture = create_state();

                let tes3 = GameFixture::new(GameId::TES3, fixture.tempdir.path()).settings;
                let tes4 = GameFixture::new(GameId::TES4, fixture.tempdir.path()).settings;
                let tes5 = GameFixture::new(GameId::TES5, fixture.tempdir.path()).settings;
                let fo3 = GameFixture::new(GameId::FO3, fixture.tempdir.path()).settings;

                fixture.state.settings.general_settings.default_game =
                    tes5.loot_folder_name().to_owned();
                fixture.state.settings.last_game = Some(tes4.loot_folder_name().to_owned());
                fixture.state.settings.game_settings =
                    vec![tes3.clone(), tes4.clone(), tes5.clone(), fo3.clone()];

                fixture.state.init(Some(""), None, false).unwrap();

                assert_eq!(
                    tes5.loot_folder_name(),
                    fixture.state.current_game_folder_name().unwrap()
                );
            }

            #[test]
            fn should_set_initial_game_to_last_game_if_cli_game_is_none_and_default_game_is_auto() {
                let mut fixture = create_state();

                let tes3 = GameFixture::new(GameId::TES3, fixture.tempdir.path()).settings;
                let tes4 = GameFixture::new(GameId::TES4, fixture.tempdir.path()).settings;
                let tes5 = GameFixture::new(GameId::TES5, fixture.tempdir.path()).settings;
                let fo3 = GameFixture::new(GameId::FO3, fixture.tempdir.path()).settings;

                fixture.state.settings.general_settings.default_game = "auto".to_owned();
                fixture.state.settings.last_game = Some(tes4.loot_folder_name().to_owned());
                fixture.state.settings.game_settings =
                    vec![tes3.clone(), tes4.clone(), tes5.clone(), fo3.clone()];

                fixture.state.init(None, None, false).unwrap();

                assert_eq!(
                    tes4.loot_folder_name(),
                    fixture.state.current_game_folder_name().unwrap()
                );
            }

            #[test]
            fn should_set_initial_game_to_first_game_if_cli_game_is_none_and_default_game_and_last_game_are_auto()
             {
                let mut fixture = create_state();

                let tes3 = GameFixture::new(GameId::TES3, fixture.tempdir.path()).settings;
                let tes4 = GameFixture::new(GameId::TES4, fixture.tempdir.path()).settings;
                let tes5 = GameFixture::new(GameId::TES5, fixture.tempdir.path()).settings;
                let fo3 = GameFixture::new(GameId::FO3, fixture.tempdir.path()).settings;

                fixture.state.settings.general_settings.default_game = "auto".to_owned();
                fixture.state.settings.last_game = Some("auto".to_owned());
                fixture.state.settings.game_settings =
                    vec![tes3.clone(), tes4.clone(), tes5.clone(), fo3.clone()];

                fixture.state.init(None, None, false).unwrap();

                assert_eq!(
                    tes3.loot_folder_name(),
                    fixture.state.current_game_folder_name().unwrap()
                );
            }

            #[test]
            fn should_set_initial_game_to_first_installed_game_if_preferred_game_is_not_installed()
            {
                let mut fixture = create_state();

                let tes3 = GameSettings::new(
                    GameId::TES3,
                    GameId::TES3.default_loot_folder_name().to_owned(),
                );
                let tes4 = GameFixture::new(GameId::TES4, fixture.tempdir.path()).settings;

                fixture.state.settings.game_settings = vec![tes3.clone(), tes4.clone()];

                fixture
                    .state
                    .init(Some(tes3.loot_folder_name()), None, false)
                    .unwrap();

                assert_eq!(
                    tes4.loot_folder_name(),
                    fixture.state.current_game_folder_name().unwrap()
                );
            }

            #[test]
            fn should_add_init_error_message_if_creating_initial_game_object_fails() {
                let mut fixture = create_state();

                let tes3 = GameFixture::new(GameId::TES3, fixture.tempdir.path()).settings;

                // Prevent LOOT game directory creation.
                let loot_game_path =
                    get_loot_game_path(fixture.state.loot_data_path(), tes3.loot_folder_name());
                std::fs::create_dir_all(loot_game_path.parent().unwrap()).unwrap();
                std::fs::write(&loot_game_path, "").unwrap();

                fixture.state.settings.game_settings = vec![tes3.clone()];

                fixture.state.init(None, None, false).unwrap();

                assert_eq!(
                    vec![SourcedMessage::from_plain_text(
                        MessageType::Error,
                        MessageSource::Init,
                        &format!(
                            "The initial game with folder name \"{}\" could not be set. If it is installed, try running its launcher then restarting LOOT.",
                            tes3.loot_folder_name()
                        )
                    )],
                    fixture.state.init_messages()
                );
            }
        }

        #[test]
        fn is_first_run_should_be_true_when_current_version_is_not_equal_to_last_version() {
            let mut fixture = create_state();

            fixture.state.settings.last_version = Some(env!("CARGO_PKG_VERSION").to_owned());
            assert!(!fixture.state.is_first_run());

            fixture.state.settings.last_version = Some("different".to_owned());
            assert!(fixture.state.is_first_run());
        }

        #[test]
        fn get_installed_games_should_return_games_from_settings_that_are_installed() {
            let mut fixture = create_state();

            let tes3 = GameSettings::new(
                GameId::TES3,
                GameId::TES3.default_loot_folder_name().to_owned(),
            );
            let tes4 = GameFixture::new(GameId::TES4, fixture.tempdir.path()).settings;
            let tes5 = GameSettings::new(
                GameId::TES5,
                GameId::TES5.default_loot_folder_name().to_owned(),
            );
            let fo3 = GameFixture::new(GameId::FO3, fixture.tempdir.path()).settings;

            fixture.state.settings.game_settings =
                vec![tes3.clone(), tes4.clone(), tes5.clone(), fo3.clone()];

            let installed_games = fixture.state.get_installed_games();

            assert_eq!(
                vec![
                    InstalledGame {
                        name: tes4.name().to_owned(),
                        folder_name: tes4.loot_folder_name().to_owned()
                    },
                    InstalledGame {
                        name: fo3.name().to_owned(),
                        folder_name: fo3.loot_folder_name().to_owned()
                    }
                ],
                installed_games
            );
        }

        #[test]
        fn unapplied_change_count_cannot_underflow() {
            let paths =
                LootPaths::new(Some(PathBuf::from("app")), Some(PathBuf::from("data"))).unwrap();

            let state = LootState::new(paths);

            assert!(!state.has_unapplied_changes());

            state.decrement_unapplied_change_count();
            assert!(!state.has_unapplied_changes());

            state.increment_unapplied_change_count();
            assert!(state.has_unapplied_changes());

            state.increment_unapplied_change_count();
            assert!(state.has_unapplied_changes());

            state.decrement_unapplied_change_count();
            assert!(state.has_unapplied_changes());

            state.decrement_unapplied_change_count();
            assert!(!state.has_unapplied_changes());
        }

        mod create_loot_data_backup {
            use std::time::Duration;

            use super::*;

            #[test]
            fn should_create_backup_zip_with_timestamp_in_name() {
                let fixture = create_state();

                let creation_time = ZonedDateTime::now();
                let path = fixture.state.create_loot_data_backup().unwrap().unwrap();

                assert!(path.exists());
                assert_eq!(
                    fixture.state.loot_data_path().join("backups"),
                    path.parent().unwrap()
                );

                let filename = path.file_name().unwrap().to_string_lossy();

                let expected_prefix = "LOOT-backup-";
                assert_eq!(expected_prefix, &filename[..expected_prefix.len()]);

                let timestamp = &filename[expected_prefix.len()..expected_prefix.len() + 20];
                let timestamp = ZonedDateTime::strptime("%Y%m%dT%H%M%S%z", timestamp).unwrap();

                // Allow for this test running over a second boundary (possibly
                // going from 23:59:59 to 00:00:00 the next day).
                let tolerance = Duration::from_secs(1);
                assert!(
                    creation_time.clone() - tolerance <= timestamp
                        && timestamp <= creation_time.clone() + tolerance,
                    "filename timestamp {timestamp} was not within {tolerance:?} of {creation_time}"
                );

                let extension = &filename[expected_prefix.len() + 20..];

                assert_eq!(".zip", extension);
            }

            #[test]
            fn should_return_none_if_loot_data_path_does_not_exist() {
                let fixture = create_state();

                std::fs::remove_dir_all(fixture.state.loot_data_path()).unwrap();

                let path = fixture.state.create_loot_data_backup().unwrap();

                assert_eq!(None, path);
            }
        }

        #[test]
        fn record_current_game_hidden_messages_should_set_hidden_messages_for_the_current_game_in_settings()
         {
            let mut fixture = create_state();

            let tes3 = GameSettings::new(
                GameId::TES3,
                GameId::TES3.default_loot_folder_name().to_owned(),
            );
            let tes4 = GameFixture::new(GameId::TES4, fixture.tempdir.path()).settings;
            let tes5 = GameFixture::new(GameId::TES5, fixture.tempdir.path()).settings;

            fixture.state.settings.game_settings = vec![tes3.clone(), tes4.clone(), tes5.clone()];

            fixture.state.init(None, None, false).unwrap();

            fixture
                .state
                .hide_current_game_message("plugin", "text")
                .unwrap();

            let expected = vec![HiddenMessage {
                plugin_name: Some("plugin".to_owned()),
                text: "text".to_owned(),
            }];

            assert_eq!(
                expected,
                fixture.state.current_game_hidden_messages().unwrap()
            );

            assert_eq!(GameId::TES3, fixture.state.get_game_settings()[0].id());
            assert_eq_empty_slice!(
                HiddenMessage,
                fixture.state.get_game_settings()[0].hidden_messages()
            );

            assert_eq!(GameId::TES4, fixture.state.get_game_settings()[1].id());
            assert_eq_empty_slice!(
                HiddenMessage,
                fixture.state.get_game_settings()[1].hidden_messages()
            );

            assert_eq!(GameId::TES5, fixture.state.get_game_settings()[2].id());
            assert_eq_empty_slice!(
                HiddenMessage,
                fixture.state.get_game_settings()[2].hidden_messages()
            );

            fixture.state.record_current_game_hidden_messages().unwrap();

            assert_eq!(GameId::TES3, fixture.state.get_game_settings()[0].id());
            assert_eq_empty_slice!(
                HiddenMessage,
                fixture.state.get_game_settings()[0].hidden_messages()
            );

            assert_eq!(GameId::TES4, fixture.state.get_game_settings()[1].id());
            assert_eq!(
                expected,
                fixture.state.get_game_settings()[1].hidden_messages()
            );

            assert_eq!(GameId::TES5, fixture.state.get_game_settings()[2].id());
            assert_eq_empty_slice!(
                HiddenMessage,
                fixture.state.get_game_settings()[2].hidden_messages()
            );
        }

        // This test is Windows-only because the Registry lookups are only
        // done on Windows and all discovery on Linux uses paths relative to
        // things like the user's home directory.
        #[cfg(windows)]
        #[test]
        fn record_settings_should_update_given_game_settings_with_installed_games() {
            use crate::game::{RegistryPath, RegistryRootKey};

            let mut fixture = create_state();

            let tes3 = GameSettings::new(
                GameId::TES3,
                GameId::TES3.default_loot_folder_name().to_owned(),
            );
            let tes4 = GameFixture::new(GameId::TES4, fixture.tempdir.path()).settings;
            let tes5 = GameFixture::new(GameId::TES5, fixture.tempdir.path()).settings;

            let mut registry = TestRegistry::default();
            registry.set_string_value(
                RegistryPath::new(
                    RegistryRootKey::LocalMachine,
                    "Software\\Bethesda Softworks\\Oblivion".to_owned(),
                    "Installed Path",
                ),
                tes4.game_path().to_string_lossy().into_owned(),
            );
            registry.set_string_value(
                RegistryPath::new(
                    RegistryRootKey::LocalMachine,
                    "Software\\Bethesda Softworks\\Skyrim".to_owned(),
                    "Installed Path",
                ),
                tes5.game_path().to_string_lossy().into_owned(),
            );

            fixture.state.registry = Box::new(registry);

            let general = GeneralSettings {
                enable_debug_logging: true,
                ..GeneralSettings::default()
            };

            let games = vec![
                tes3.clone(),
                GameSettings::new(
                    GameId::TES4,
                    GameId::TES4.default_loot_folder_name().to_owned(),
                ),
            ];

            fixture
                .state
                .record_settings(general.clone(), games)
                .unwrap();

            let mut expected_tes4 = GameSettings::new(
                GameId::TES4,
                GameId::TES4.default_loot_folder_name().to_owned(),
            );
            expected_tes4.set_game_path(tes4.game_path().to_path_buf());

            let mut expected_tes5 = GameSettings::new(
                GameId::TES5,
                GameId::TES5.default_loot_folder_name().to_owned(),
            );
            expected_tes5.set_game_path(tes5.game_path().to_path_buf());

            assert_eq!(&general, fixture.state.get_general_settings());
            assert_eq!(
                vec![tes3, expected_tes4, expected_tes5],
                fixture.state.get_game_settings()
            );
        }

        #[test]
        fn update_last_game_should_set_last_game_to_current_game_folder_name() {
            let mut fixture = create_initialised_state();

            assert_eq!(None, fixture.state.settings.last_game);

            fixture.state.update_last_game().unwrap();

            assert_eq!(
                Some(fixture.state.current_game_folder_name().unwrap()),
                fixture.state.settings.last_game
            );
        }

        #[test]
        fn update_last_version_should_set_last_version_to_current_version() {
            let mut fixture = create_state();

            assert_eq!(None, fixture.state.settings.last_version);

            fixture.state.update_last_version();

            assert_eq!(
                Some(env!("CARGO_PKG_VERSION").to_owned()),
                fixture.state.settings.last_version
            );
        }

        #[test]
        fn current_game_general_messages_should_get_messages_using_language_and_case_sensitivity_warning_settings()
         {
            let mut fixture = create_initialised_state();

            fixture.state.settings.general_settings.language = "fr".to_owned();
            fixture
                .state
                .settings
                .general_settings
                .warn_on_case_sensitive_game_paths = false;

            let masterlist_path = fixture
                .state
                .game_manager
                .write()
                .unwrap()
                .current_game_mut()
                .unwrap()
                .masterlist_path();

            std::fs::write(masterlist_path, "{globals: [{type: error, content: [{lang: en, text: a message},{lang: fr, text: un message}]}]}").unwrap();

            fixture.state.load_current_game_metadata().unwrap();

            let messages = fixture.state.current_game_general_messages().unwrap();

            let expected = vec![
                SourcedMessage::from_plain_text(
                    MessageType::Error,
                    MessageSource::MessageMetadata,
                    "un message",
                ),
                SourcedMessage::from_plain_text(
                    MessageType::Warn,
                    MessageSource::UnsortedLoadOrderCheck,
                    "You have not sorted your load order this session.",
                ),
            ];

            assert_eq!(expected, messages);

            #[cfg(not(windows))]
            {
                fixture
                    .state
                    .settings
                    .general_settings
                    .warn_on_case_sensitive_game_paths = true;

                let expected = vec![
                    SourcedMessage::from_plain_text(
                        MessageType::Error,
                        MessageSource::MessageMetadata,
                        "un message",
                    ),
                    SourcedMessage::from_plain_text(
                        MessageType::Warn,
                        MessageSource::UnsortedLoadOrderCheck,
                        "You have not sorted your load order this session.",
                    ),
                    SourcedMessage::from_plain_text(
                        MessageType::Warn,
                        MessageSource::CaseSensitivePathCheck,
                        "Test Game is installed in a case-sensitive location. This may cause issues as the game, mods and LOOT may assume that filesystem paths are not case-sensitive, which is the default on Windows.",
                    ),
                    SourcedMessage::from_plain_text(
                        MessageType::Warn,
                        MessageSource::CaseSensitivePathCheck,
                        "Test Game's local application data is stored in a case-sensitive location. This may cause issues as the game, mods and LOOT may assume that filesystem paths are not case-sensitive, which is the default on Windows.",
                    ),
                ];

                let messages = fixture.state.current_game_general_messages().unwrap();

                assert_eq!(expected, messages);
            }
        }

        #[test]
        fn current_game_user_metadata_should_not_evaluate_metadata_conditions() {
            let fixture = create_initialised_state();

            let mut metadata = PluginMetadata::new(BLANK_ESP).unwrap();
            metadata.set_load_after_files(vec![
                File::new(BLANK_ESM.to_owned()).with_condition("file(\"missing.esp\")".to_owned()),
            ]);

            fixture
                .state
                .add_current_game_user_metadata(metadata.clone())
                .unwrap();

            assert_eq!(
                Some(metadata),
                fixture.state.current_game_user_metadata(BLANK_ESP).unwrap()
            );
        }

        mod current_game_non_user_metadata {
            use libloot::metadata::{Tag, TagSuggestion};

            use crate::tests::set_plugin_description;

            use super::*;

            #[test]
            fn should_return_none_if_plugin_is_not_loaded() {
                let fixture = create_initialised_state();

                fixture.copy_plugin(BLANK_ESP);

                assert_eq!(
                    None,
                    fixture
                        .state
                        .current_game_non_user_metadata(BLANK_ESP)
                        .unwrap()
                );
            }

            #[test]
            fn should_return_non_user_metadata_if_plugin_is_loaded() {
                let fixture = create_initialised_state();

                let plugin_path = fixture.copy_plugin(BLANK_ESP);

                set_plugin_description(&plugin_path, "{{BASH:Relev}}");

                let masterlist_path = fixture
                    .state
                    .game_manager
                    .write()
                    .unwrap()
                    .current_game_mut()
                    .unwrap()
                    .masterlist_path();

                std::fs::write(
                    masterlist_path,
                    "plugins:\n  - name: Blank.esp\n    tag: [A, {name: B, condition: 'file(\"Blank.esm\")'}]\n    group: C\n",
                )
                .unwrap();

                fixture.state.load_current_game_metadata().unwrap();

                fixture
                    .state
                    .game_manager
                    .read()
                    .unwrap()
                    .current_game()
                    .unwrap()
                    .load_all_installed_plugins(true)
                    .unwrap();

                let metadata = fixture
                    .state
                    .current_game_non_user_metadata(BLANK_ESP)
                    .unwrap()
                    .unwrap();

                assert_eq!(
                    vec![
                        Tag::new("A".to_owned(), TagSuggestion::Addition),
                        Tag::new("Relev".to_owned(), TagSuggestion::Addition)
                    ],
                    metadata.tags()
                );
                assert_eq!("C", metadata.group().unwrap());
            }
        }

        mod apply_current_game_user_metadata {
            use super::*;

            #[test]
            fn should_store_and_save_user_metadata() {
                let fixture = create_initialised_state();

                let mut metadata = PluginMetadata::new(BLANK_ESP).unwrap();
                metadata.set_group("group".to_owned());

                fixture
                    .state
                    .apply_current_game_user_metadata(metadata.clone())
                    .unwrap();

                fixture.state.load_current_game_metadata().unwrap();

                let stored_metadata = fixture
                    .state
                    .current_game_user_metadata(BLANK_ESP)
                    .unwrap()
                    .unwrap();
                assert_eq!(metadata, stored_metadata);
            }

            #[test]
            fn should_clear_user_metadata_for_plugin_if_given_object_is_name_only() {
                let fixture = create_initialised_state();

                let mut metadata = PluginMetadata::new(BLANK_ESP).unwrap();
                metadata.set_group("group".to_owned());

                fixture
                    .state
                    .apply_current_game_user_metadata(metadata.clone())
                    .unwrap();

                let stored_metadata = fixture
                    .state
                    .current_game_user_metadata(BLANK_ESP)
                    .unwrap()
                    .unwrap();
                assert_eq!(metadata, stored_metadata);

                fixture
                    .state
                    .apply_current_game_user_metadata(PluginMetadata::new(BLANK_ESP).unwrap())
                    .unwrap();

                assert_eq!(
                    None,
                    fixture.state.current_game_user_metadata(BLANK_ESP).unwrap()
                );
            }
        }

        #[test]
        fn clear_current_game_user_metadata_should_clear_user_metadata_for_plugin_and_save() {
            let fixture = create_initialised_state();

            fixture.copy_plugin(BLANK_ESP);

            fixture
                .state
                .game_manager
                .read()
                .unwrap()
                .current_game()
                .unwrap()
                .load_all_installed_plugins(true)
                .unwrap();

            let mut metadata = PluginMetadata::new(BLANK_ESP).unwrap();
            metadata.set_group("group".to_owned());

            fixture
                .state
                .apply_current_game_user_metadata(metadata.clone())
                .unwrap();

            let item = fixture
                .state
                .clear_current_game_user_metadata(BLANK_ESP)
                .unwrap()
                .unwrap();

            assert_eq!(
                None,
                fixture.state.current_game_user_metadata(BLANK_ESP).unwrap()
            );
            assert_eq!(BLANK_ESP, item.name);
            assert_eq!(None, item.group);
        }

        #[test]
        fn clear_all_current_game_user_metadata_should_clear_all_user_metadata_and_save() {
            let fixture = create_initialised_state();

            fixture.copy_plugin(BLANK_ESM);
            fixture.copy_plugin(BLANK_MASTER_DEPENDENT_ESM);
            fixture.copy_plugin(BLANK_ESP);

            fixture
                .state
                .game_manager
                .read()
                .unwrap()
                .current_game()
                .unwrap()
                .load_all_installed_plugins(true)
                .unwrap();

            let mut metadata = PluginMetadata::new(BLANK_ESM).unwrap();
            metadata.set_group("group".to_owned());

            fixture
                .state
                .apply_current_game_user_metadata(metadata.clone())
                .unwrap();

            let mut metadata = PluginMetadata::new(BLANK_ESP).unwrap();
            metadata.set_group("group".to_owned());

            fixture
                .state
                .apply_current_game_user_metadata(metadata.clone())
                .unwrap();

            let items = fixture
                .state
                .clear_all_current_game_user_metadata()
                .unwrap();

            assert_eq!(2, items.len());
            assert_eq!(BLANK_ESM, items[0].name);
            assert_eq!(None, items[0].group);
            assert_eq!(BLANK_ESP, items[1].name);
            assert_eq!(None, items[1].group);
        }

        #[test]
        fn save_group_node_positions_should_use_the_correct_path() {
            let fixture = create_initialised_state();

            let positions = vec![NamedNodePosition {
                group_name: "A".to_owned(),
                x: 1.5,
                y: 2.3,
            }];

            fixture.state.save_group_node_positions(&positions).unwrap();

            assert!(
                fixture
                    .state
                    .game_manager
                    .read()
                    .unwrap()
                    .current_game()
                    .unwrap()
                    .group_node_positions_path()
                    .exists()
            );

            let saved_positions = fixture.state.load_group_node_positions().unwrap();

            assert_eq!(positions, saved_positions);
        }

        #[test]
        fn cancel_sort_should_decrement_sort_count_and_return_current_load_order_names_and_indexes()
        {
            let mut fixture = create_initialised_state();

            fixture
                .state
                .settings
                .general_settings
                .warn_on_case_sensitive_game_paths = false;

            fixture.copy_plugin(BLANK_ESM);
            fixture.copy_plugin(BLANK_MASTER_DEPENDENT_ESM);
            fixture.copy_plugin(BLANK_ESP);

            let plugins_txt_path = fixture
                .state
                .current_game_active_plugins_file_path()
                .unwrap();
            std::fs::write(plugins_txt_path, BLANK_MASTER_DEPENDENT_ESM).unwrap();

            fixture
                .state
                .game_manager
                .write()
                .unwrap()
                .current_game_mut()
                .unwrap()
                .load_all_installed_plugins(true)
                .unwrap();

            fixture
                .state
                .game_manager
                .write()
                .unwrap()
                .current_game_mut()
                .unwrap()
                .increment_sort_count();

            let plugins = fixture.state.cancel_sort().unwrap();

            assert_eq!(
                vec![
                    (BLANK_ESM.to_owned(), None),
                    (BLANK_MASTER_DEPENDENT_ESM.to_owned(), Some(0)),
                    (BLANK_ESP.to_owned(), None)
                ],
                plugins
            );

            let messages = fixture.state.current_game_general_messages().unwrap();

            assert_eq!(1, messages.len());
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[0].source);
        }

        #[test]
        fn apply_sorted_load_order_should_set_load_order_and_decrement_sort_count() {
            let mut fixture = create_initialised_state();

            fixture
                .state
                .settings
                .general_settings
                .warn_on_case_sensitive_game_paths = false;

            fixture.copy_plugin(BLANK_DIFFERENT_ESM);
            fixture.copy_plugin(BLANK_ESM);
            fixture.copy_plugin(BLANK_MASTER_DEPENDENT_ESM);
            fixture.copy_plugin(BLANK_ESP);

            let plugins_txt_path = fixture
                .state
                .current_game_active_plugins_file_path()
                .unwrap();
            std::fs::write(plugins_txt_path, BLANK_MASTER_DEPENDENT_ESM).unwrap();

            fixture
                .state
                .game_manager
                .write()
                .unwrap()
                .current_game_mut()
                .unwrap()
                .load_all_installed_plugins(true)
                .unwrap();

            fixture
                .state
                .game_manager
                .write()
                .unwrap()
                .current_game_mut()
                .unwrap()
                .increment_sort_count();

            let load_order = &[
                BLANK_ESM,
                BLANK_MASTER_DEPENDENT_ESM,
                BLANK_DIFFERENT_ESM,
                BLANK_ESP,
            ];

            fixture.state.apply_sorted_load_order(load_order).unwrap();

            assert_eq!(
                load_order,
                fixture.state.current_game_load_order().unwrap().as_slice()
            );

            assert_eq_empty_slice!(
                SourcedMessage,
                fixture.state.current_game_general_messages().unwrap()
            );
        }

        mod create_plugin_item {
            use super::*;

            #[test]
            fn should_return_some_if_plugin_is_loaded() {
                let fixture = create_initialised_state();

                fixture.copy_plugin(BLANK_ESP);

                assert_eq!(
                    None,
                    fixture
                        .state
                        .create_plugin_item(
                            BLANK_ESP,
                            &fixture.state.current_game_load_order().unwrap()
                        )
                        .unwrap()
                );
            }

            #[test]
            fn should_return_none_if_plugin_is_not_loaded() {
                let fixture = create_initialised_state();

                fixture.copy_plugin(BLANK_ESP);

                fixture
                    .state
                    .game_manager
                    .read()
                    .unwrap()
                    .current_game()
                    .unwrap()
                    .load_all_installed_plugins(true)
                    .unwrap();

                let item = fixture
                    .state
                    .create_plugin_item(
                        BLANK_ESP,
                        &fixture.state.current_game_load_order().unwrap(),
                    )
                    .unwrap()
                    .unwrap();

                assert_eq!(BLANK_ESP, item.name);
                assert!(item.is_empty);
            }
        }

        mod create_change_game_query {
            use super::*;

            #[test]
            fn should_error_if_given_game_folder_name_has_no_matching_game_settings() {
                let fixture = create_state();

                assert_eq!(
                    "Could not find settings for game with folder name \"missing\"",
                    fixture
                        .state
                        .create_change_game_query("missing", Box::new(|_| {}))
                        .unwrap_err()
                        .to_string()
                );
            }

            #[test]
            fn should_return_query_object_holding_relevant_game_settings() {
                let mut fixture = create_state();

                fixture.state.settings.game_settings = vec![
                    GameFixture::new(GameId::TES4, fixture.tempdir.path()).settings,
                    GameFixture::new(GameId::TES5, fixture.tempdir.path()).settings,
                ];

                fixture.state.init(None, None, false).unwrap();

                assert_eq!(GameId::TES4, fixture.state.current_game_id().unwrap());

                let mut query = fixture
                    .state
                    .create_change_game_query(
                        fixture.state.settings.game_settings[1].loot_folder_name(),
                        Box::new(|_| {}),
                    )
                    .unwrap();

                query.execute_logic();

                assert_eq!(GameId::TES5, fixture.state.current_game_id().unwrap());
            }
        }
    }
}
