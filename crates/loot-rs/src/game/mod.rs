mod detection;
mod game_id;
mod helpers;
mod manager;
mod official_plugins;
mod validation;

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::fs::FileTimes;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, SystemTime};

use libloot::error::{LoadPluginsError, SortPluginsError};
use libloot::metadata::{Group, MessageType, PluginMetadata, Tag, TagSuggestion};
use libloot::{EvalMode, MergeMode, MetadataWriteOptions, Plugin, Vertex};

pub use detection::{find_installed_games, is_installed};
use formatx::formatx;
pub use game_id::GameId;
pub use helpers::{describe_cycle, find_removed_plugin_names, resolve_game_file_path};

pub use official_plugins::is_official_plugin;
pub use validation::{create_dirty_edits_warning, get_tag_conflicts, read_bash_tags_file};

pub(crate) use game_id::ALL_GAME_IDS;
pub(crate) use manager::GameManager;
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use unicase::UniCase;
pub(crate) use validation::ActivePluginCounts;

use crate::{
    Error, GameSettings, LoadOrderBackup, MessageSource, SourcedMessage,
    create_automatic_load_order_backup, create_named_load_order_backup, find_load_order_backups,
    game::validation::{
        GameInspector, PluginInspector, check_install_validity, validate_active_plugin_counts,
        validate_game_paths,
    },
    sourced_message::escape_markdown_ascii_punctuation,
    to_sourced_messages, translate,
    version::{LOOT_VERSION_MAJOR, LOOT_VERSION_MINOR, LOOT_VERSION_PATCH},
};

const MASTERLIST_FILENAME: &str = "masterlist.yaml";
const RECOVERED_GROUP_SUFFIX: &str = " (Recovered)";
const GAME_LOCK_POISONED: &str = "game lock should not be poisoned";
const CC_PLUGINS_LOCK_POISONED: &str = "Creation Club plugin lock should not be poisoned";
const MESSAGE_LOCK_POISONED: &str = "message lock should not be poisoned";
const DB_LOCK_POISONED: &str = "database lock should not be poisoned";

#[derive(Debug)]
pub struct Game {
    settings: GameSettings,
    creation_club_plugins: RwLock<HashSet<UniCase<String>>>,
    inner: RwLock<libloot::Game>,
    database: Arc<RwLock<libloot::Database>>,
    messages: Mutex<Vec<SourcedMessage>>,
    loot_data_path: PathBuf,
    sort_count: usize,
    plugins_fully_loaded: AtomicBool,
}

impl Game {
    pub fn new(settings: GameSettings, loot_data_path: PathBuf) -> Result<Self, Error> {
        let inner = if let Some(local_path) = settings.game_local_path() {
            libloot::Game::with_local_path(settings.id().into(), settings.game_path(), local_path)?
        } else {
            libloot::Game::new(settings.id().into(), settings.game_path())?
        };
        let database = inner.database();

        Ok(Self {
            settings,
            creation_club_plugins: RwLock::new(HashSet::new()),
            inner: RwLock::new(inner),
            database,
            messages: Mutex::new(Vec::new()),
            loot_data_path,
            sort_count: 0,
            plugins_fully_loaded: AtomicBool::new(false),
        })
    }

    #[must_use]
    pub fn settings(&self) -> &GameSettings {
        &self.settings
    }

    #[must_use]
    pub fn settings_mut(&mut self) -> &mut GameSettings {
        &mut self.settings
    }

    pub fn load_creation_club_plugins(&self) -> Result<(), Error> {
        let plugins = load_creation_club_plugins(self.settings.id(), self.settings.game_path())?;
        *self
            .creation_club_plugins
            .write()
            .map_err(|_e| CC_PLUGINS_LOCK_POISONED)? = plugins;
        Ok(())
    }

    #[must_use]
    pub fn is_creation_club_plugin(&self, plugin_name: String) -> bool {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.creation_club_plugins
            .read()
            .expect(CC_PLUGINS_LOCK_POISONED)
            .contains(&UniCase::new(plugin_name))
    }

    #[must_use]
    pub fn plugin(&self, plugin_name: &str) -> Option<Arc<Plugin>> {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.inner
            .read()
            .expect(GAME_LOCK_POISONED)
            .plugin(plugin_name)
    }

    #[must_use]
    pub fn plugins(&self) -> Vec<Arc<Plugin>> {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.inner
            .read()
            .expect(GAME_LOCK_POISONED)
            .loaded_plugins()
    }

    pub fn check_install_validity(
        &self,
        plugin: &Plugin,
        metadata: &PluginMetadata,
        language: &str,
    ) -> Result<Vec<SourcedMessage>, Error> {
        check_install_validity(self, plugin, metadata, language)
    }

    pub fn redate_plugins(&mut self) -> Result<(), Error> {
        const REDATE_TIME_INTERVAL: Duration = Duration::from_secs(60);

        if !self.settings.id().should_allow_redating() {
            log::warn!(
                "Cannot redate plugins for game with folder name {}.",
                self.settings.loot_folder_name()
            );
            return Ok(());
        }

        let mut last_time: Option<SystemTime> = None;
        for plugin_name in self.load_order() {
            let Some(file_path) = self.resolve_game_file_path(&plugin_name) else {
                continue;
            };

            let this_time = std::fs::metadata(&file_path)?.modified()?;

            if last_time.is_none_or(|t| this_time >= t) {
                last_time = Some(this_time);

                log::trace!("No need to redate \"{plugin_name}\"");
            } else if let Some(last_time) = last_time.as_mut() {
                *last_time += REDATE_TIME_INTERVAL;

                let file_times = FileTimes::new().set_modified(*last_time);

                std::fs::File::options()
                    .write(true)
                    .open(file_path)?
                    .set_times(file_times)?;

                log::info!("Redated \"{plugin_name}\"");
            }
        }

        Ok(())
    }

    pub fn create_load_order_backup(&self, name: &str) -> Result<(), Error> {
        create_named_load_order_backup(&self.load_order(), &self.backups_path(), name)?;
        Ok(())
    }

    pub fn find_load_order_backups(&self) -> Result<Vec<LoadOrderBackup>, Error> {
        find_load_order_backups(&self.backups_path())
    }

    pub fn load_all_installed_plugins(&self, headers_only: bool) -> Result<(), Error> {
        let mut inner = self.inner.write().map_err(|_e| GAME_LOCK_POISONED)?;
        self.load_current_load_order_state(&mut inner);

        let installed_plugin_paths = self.find_installed_plugin_paths(&inner)?;

        // libloot can't be generic over Path/PathBuf without leaking its use of
        // rayon to load the plugins at the given paths, creating a new Vec is
        // less messy.
        let installed_plugin_paths: Vec<_> = installed_plugin_paths
            .iter()
            .map(PathBuf::as_path)
            .collect();
        inner.clear_loaded_plugins();

        if headers_only {
            inner.load_plugin_headers(&installed_plugin_paths)?;
        } else {
            inner.load_plugins(&installed_plugin_paths)?;
        }

        // Check if any plugins were removed.
        // Remove existing "removed plugin" messages before rechecking to avoid
        // duplication.
        self.remove_messages_from(&[MessageSource::RemovedPluginsCheck]);

        let installed_plugin_names: Vec<_> = installed_plugin_paths
            .iter()
            .map(|p| p.file_name().unwrap_or_default().to_string_lossy())
            .collect();
        let loaded_plugins = inner.loaded_plugins();

        #[expect(clippy::redundant_closure_for_method_calls)]
        let loaded_plugin_names: Vec<_> = loaded_plugins.iter().map(|p| p.name()).collect();

        let removed_plugins =
            find_removed_plugin_names(&installed_plugin_names, &loaded_plugin_names);

        self.append_messages(create_messages_for_removed_plugins(&removed_plugins)?);

        self.plugins_fully_loaded
            .store(!headers_only, Ordering::Relaxed);

        Ok(())
    }

    #[must_use]
    pub fn are_plugins_fully_loaded(&self) -> bool {
        self.plugins_fully_loaded.load(Ordering::Relaxed)
    }

    #[must_use]
    pub fn supports_light_plugins(&self) -> bool {
        supports_light_plugins(self.settings.id(), &self.settings.data_path())
    }

    #[must_use]
    pub fn supports_medium_plugins(&self) -> bool {
        self.settings.id() == GameId::Starfield
    }

    #[must_use]
    pub fn masterlist_path(&self) -> PathBuf {
        get_masterlist_path(&self.loot_data_path, &self.settings)
    }

    #[must_use]
    pub fn userlist_path(&self) -> PathBuf {
        self.loot_game_path().join("userlist.yaml")
    }

    #[must_use]
    pub fn group_node_positions_path(&self) -> PathBuf {
        self.loot_game_path().join("group_node_positions.bin")
    }

    #[must_use]
    pub fn active_plugins_file_path(&self) -> PathBuf {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.inner
            .read()
            .expect(GAME_LOCK_POISONED)
            .active_plugins_file_path()
            .to_owned()
    }

    #[must_use]
    pub fn old_messages_path(&self) -> PathBuf {
        self.loot_game_path().join("old_messages.json")
    }

    #[must_use]
    pub fn load_order(&self) -> Vec<String> {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.inner
            .read()
            .expect(GAME_LOCK_POISONED)
            .load_order()
            .into_iter()
            .map(str::to_owned)
            .collect()
    }

    pub fn set_load_order(&mut self, load_order: &[&str]) -> Result<(), Error> {
        create_automatic_load_order_backup(&self.load_order(), &self.backups_path())?;

        Ok(self
            .inner
            .write()
            .map_err(|_e| GAME_LOCK_POISONED)?
            .set_load_order(load_order)?)
    }

    #[must_use]
    pub fn is_plugin_active(&self, plugin_name: &str) -> bool {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.inner
            .read()
            .expect(GAME_LOCK_POISONED)
            .is_plugin_active(plugin_name)
    }

    #[must_use]
    pub fn active_load_order_index<S: AsRef<str>>(
        &self,
        plugin: &Plugin,
        load_order: &[S],
    ) -> Option<u32> {
        // Get the full load order, then count the number of active plugins until the
        // given plugin is encountered. If the plugin isn't active or in the load
        // order, return None.

        if !self.is_plugin_active(plugin.name()) {
            return None;
        }

        let mut active_plugin_count = 0;
        for other_plugin_name in load_order {
            if unicase::eq(plugin.name(), other_plugin_name.as_ref()) {
                return Some(active_plugin_count);
            }

            if let Some(other_plugin) = self.plugin(other_plugin_name.as_ref())
                && plugin.is_light_plugin() == other_plugin.is_light_plugin()
                && plugin.is_medium_plugin() == other_plugin.is_medium_plugin()
                && self.is_plugin_active(other_plugin_name.as_ref())
            {
                active_plugin_count += 1;
            }
        }

        None
    }

    pub fn is_load_order_ambiguous(&self) -> Result<bool, Error> {
        Ok(self
            .inner
            .read()
            .map_err(|_e| GAME_LOCK_POISONED)?
            .is_load_order_ambiguous()?)
    }

    pub fn sort_plugins(&mut self) -> Result<Vec<String>, Error> {
        let mut inner = self.inner.write().map_err(|_e| GAME_LOCK_POISONED)?;
        self.load_current_load_order_state(&mut inner);

        self.remove_messages_from(&[
            MessageSource::CyclicInteraction,
            MessageSource::MissingGroup,
            MessageSource::MissingMaster,
        ]);

        let load_order = inner
            .load_order()
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();

        let plugin_paths: Vec<_> = load_order
            .iter()
            .filter(|p| *p != self.settings.master_filename())
            .filter_map(|p| {
                resolve_game_file_path(
                    self.settings.id(),
                    inner.additional_data_paths(),
                    &self.settings.data_path(),
                    p,
                )
            })
            .collect();

        // This inefficiency is unavoidable without leaking libloot internals,
        // see the comment in load_all_installed_plugins() for details.
        let plugin_paths: Vec<_> = plugin_paths.iter().map(PathBuf::as_path).collect();

        #[expect(
            clippy::ref_patterns,
            reason = "I don't think there's a better way to express this combination of patterns."
        )]
        match inner.load_plugins(&plugin_paths) {
            Ok(()) => {}
            Err(ref e @ LoadPluginsError::PluginNotLoaded(ref n)) => {
                log::error!("Failed to sort plugins. Details: {e}");

                self.append_message(SourcedMessage::from_plain_text(
                    MessageType::Error,
                    MessageSource::MissingMaster,
                    &formatx!(
                        translate("Sorting failed because there is at least one installed plugin that depends on \"{0}\", which is not installed."),
                        n
                    )?
                ));

                return Err(LoadPluginsError::PluginNotLoaded(n.clone()).into());
            }
            Err(e) => {
                log::error!("Failed to sort plugins. Details: {e}");
                return Err(e.into());
            }
        }

        // TODO: Update libloot's sort_plugins() to accept a slice of T: AsRef<str> to remove this inefficiency.
        let load_order_refs: Vec<_> = load_order.iter().map(String::as_str).collect();
        #[expect(
            clippy::ref_patterns,
            reason = "I don't think there's a better way to express this combination of patterns."
        )]
        let sorted_plugins = match inner.sort_plugins(&load_order_refs) {
            Ok(x) => x,
            Err(ref e @ SortPluginsError::CycleFound(ref cycle)) => {
                log::error!("Failed to sort plugins. Details: {e}");
                self.append_message(create_sorting_cyclic_interaction_error_message(cycle)?);
                return Err(SortPluginsError::CycleFound(cycle.clone()).into());
            }
            Err(ref e @ SortPluginsError::UndefinedGroup(ref group)) => {
                log::error!("Failed to sort plugins. Details: {e}");
                self.append_message(create_sorting_undefined_group_error_message(group)?);
                return Err(SortPluginsError::UndefinedGroup(group.clone()).into());
            }
            Err(e) => {
                log::error!("Failed to sort plugins. Details: {e}");
                return Err(e.into());
            }
        };

        // Check if any plugins were removed.
        // Remove existing "removed plugin" messages before rechecking to avoid
        // duplication.
        self.remove_messages_from(&[MessageSource::RemovedPluginsCheck]);

        let removed_plugins = find_removed_plugin_names(&load_order, &sorted_plugins);

        self.append_messages(create_messages_for_removed_plugins(&removed_plugins)?);

        self.sort_count += 1;

        Ok(sorted_plugins)
    }

    pub fn increment_sort_count(&mut self) {
        self.sort_count = self.sort_count.saturating_add(1);
    }

    pub fn decrement_sort_count(&mut self) {
        self.sort_count = self.sort_count.saturating_sub(1);
    }

    pub fn messages(
        &self,
        language: &str,
        warn_on_case_sensitive_paths: bool,
    ) -> Result<Vec<SourcedMessage>, Error> {
        let metadata_messages = self
            .database
            .read()
            .map_err(|_e| DB_LOCK_POISONED)?
            .general_messages(MergeMode::WithUserMetadata, EvalMode::Evaluate)?;

        let mut messages =
            to_sourced_messages(&metadata_messages, MessageSource::MessageMetadata, language);

        messages.extend(
            self.messages
                .lock()
                .map_err(|_e| MESSAGE_LOCK_POISONED)?
                .clone(),
        );

        if self.sort_count == 0 {
            messages.push(SourcedMessage::from_plain_text(
                MessageType::Warn,
                MessageSource::UnsortedLoadOrderCheck,
                &translate("You have not sorted your load order this session."),
            ));
        }

        let mut counts = ActivePluginCounts::default();

        for plugin in self.plugins() {
            if self.is_plugin_active(plugin.name()) {
                if plugin.is_light_plugin() {
                    counts.light += 1;
                } else if plugin.is_medium_plugin() {
                    counts.medium += 1;
                } else {
                    counts.full += 1;
                }
            }
        }

        let is_mwse_installed = self.settings.id() == GameId::TES3
            && self.settings.game_path().join("MWSE.dll").exists();

        validate_active_plugin_counts(
            &mut messages,
            self.settings.id(),
            &counts,
            is_mwse_installed,
        )?;

        validate_game_paths(
            &mut messages,
            self.settings.name(),
            &self.settings.data_path(),
            self.settings.game_local_path(),
            warn_on_case_sensitive_paths,
        )?;

        Ok(messages)
    }

    pub fn append_message(&self, message: SourcedMessage) {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.messages
            .lock()
            .expect(MESSAGE_LOCK_POISONED)
            .push(message);
    }

    pub fn load_metadata(&self, prelude_path: &Path) -> Result<(), Error> {
        self.remove_messages_from(&[MessageSource::ParsingMetadataFailed]);

        let masterlist_path = self.masterlist_path();

        if masterlist_path.exists() {
            let mut db = self.database.write().map_err(|_e| DB_LOCK_POISONED)?;

            let result = if prelude_path.exists() {
                log::debug!("Parsing the prelude and masterlist.");

                db.load_masterlist_with_prelude(&masterlist_path, prelude_path)
            } else {
                log::debug!("Parsing the masterlist.");

                db.load_masterlist(&masterlist_path)
            };

            if let Err(e) = result {
                log::error!("An error occurred while parsing the metadata list(s): {e}");

                // This error message contains untranslatable descriptive text.
                // It's probably still better to include it than to leave it in
                // the log, since the detail is necessary to help the user
                // resolve the issue.
                self.append_message(SourcedMessage::from_formatted_text(
                    MessageType::Error,
                    MessageSource::ParsingMetadataFailed,
                    formatx!(
                        translate("An error occurred while parsing the metadata list(s): {0}.\n\nTry updating your masterlist to resolve the error."),
                        escape_markdown_ascii_punctuation(&e.to_string()),
                        "https://loot.github.io/"
                    )?
                ));
            }
        }

        let userlist_path = self.userlist_path();
        if userlist_path.exists() {
            log::debug!("Parsing the userlist.");

            let result = self
                .database
                .write()
                .map_err(|_e| DB_LOCK_POISONED)?
                .load_userlist(&userlist_path);

            if let Err(e) = result {
                log::error!("An error occurred while parsing the userlist: {e}");

                let doc_url = format!(
                    "https://loot-api.readthedocs.io/en/{LOOT_VERSION_MAJOR}.{LOOT_VERSION_MINOR}.{LOOT_VERSION_PATCH}/metadata/"
                );

                // This error message contains untranslatable descriptive text.
                // It's probably still better to include it than to leave it in
                // the log, since the detail is necessary to help the user
                // resolve the issue.
                self.append_message(SourcedMessage::from_formatted_text(
                    MessageType::Error,
                    MessageSource::ParsingMetadataFailed,
                    formatx!(
                        translate("An error occurred while parsing your userlist: {0}.\n\nThis probably happened because an update to LOOT changed its metadata syntax support. Your user metadata will have to be updated manually.\n\nTo do so, use 'Open LOOT Data Folder' in LOOT's File menu, then open your 'userlist.yaml' file in the relevant game folder. You can then edit the metadata it contains, with the help of the [metadata syntax documentation]({1})."),
                        escape_markdown_ascii_punctuation(&e.to_string()),
                        doc_url
                    )?
                ));
            }
        }

        Ok(())
    }

    pub(crate) fn recover_groups(
        &self,
        old_groups: &[Group],
        new_groups: &[Group],
    ) -> Result<(), Error> {
        let removed_group_names = get_removed_groups(old_groups, new_groups);

        if !removed_group_names.is_empty() {
            let userlist_path = self.userlist_path();

            let mut inner = self.inner.write().map_err(|_e| GAME_LOCK_POISONED)?;
            let recovered = recover_removed_groups(
                &mut inner,
                old_groups,
                &removed_group_names,
                &userlist_path,
            )?;

            let mut recovered_groups: Vec<_> =
                recovered.into_iter().map(|(k, v)| (k.clone(), v)).collect();
            recovered_groups.sort();

            for (old_name, new_name) in recovered_groups {
                log::debug!(
                    "The group \"{old_name}\" was removed from the masterlist but referenced by user metadata. It has been renamed to \"{new_name}\" and has been added to the userlist."
                );

                self.append_message(SourcedMessage::from_formatted_text(
                    MessageType::Warn,
                    MessageSource::RecoveredGroup,
                    formatx!(
                        translate("The group \"{0}\" has been removed from the masterlist but was referenced by user metadata. It has been renamed to \"{1}\" and reintroduced as a user group."),
                        old_name,
                        new_name
                    )?
                ));
            }
        }

        Ok(())
    }

    pub fn check_for_recovered_groups(&self) {
        let user_groups = self.user_groups();
        let recovered_group_names: Vec<_> = user_groups
            .iter()
            .filter(|g| g.name().ends_with(RECOVERED_GROUP_SUFFIX))
            .map(Group::name)
            .collect();

        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.messages
            .lock()
            .expect(MESSAGE_LOCK_POISONED)
            .retain(|m| {
                m.source != MessageSource::RecoveredGroup
                    || recovered_group_names
                        .iter()
                        .any(|r| m.text.contains(&format!("\"{r}\"")))
            });

        self.remove_messages_from(&[MessageSource::RecoveredGroupDetected]);

        if !recovered_group_names.is_empty() {
            self.append_message(SourcedMessage::from_formatted_text(
                MessageType::Warn,
                MessageSource::RecoveredGroupDetected,
                translate("One or more groups with names that end with \" (Recovered)\" were found in your group assignments. Please check your setup, and either reassign affected plugins to masterlist groups, or rename the user groups to not include the \"(Recovered)\" suffix in their names.")
            ));
        }
    }

    #[must_use]
    pub fn known_bash_tags(&self) -> Vec<String> {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.database
            .read()
            .expect(DB_LOCK_POISONED)
            .known_bash_tags(MergeMode::WithUserMetadata)
    }

    #[must_use]
    pub fn groups(&self) -> Vec<Group> {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.database
            .read()
            .expect(DB_LOCK_POISONED)
            .groups(MergeMode::WithUserMetadata)
    }

    #[must_use]
    pub fn masterlist_groups(&self) -> Vec<Group> {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.database
            .read()
            .expect(DB_LOCK_POISONED)
            .groups(MergeMode::WithoutUserMetadata)
    }

    #[must_use]
    pub fn user_groups(&self) -> Vec<Group> {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.database
            .read()
            .expect(DB_LOCK_POISONED)
            .user_groups()
            .to_vec()
    }

    pub fn masterlist_metadata(
        &self,
        plugin_name: &str,
        evaluate_conditions: bool,
    ) -> Result<Option<PluginMetadata>, Error> {
        let eval = if evaluate_conditions {
            EvalMode::Evaluate
        } else {
            EvalMode::DoNotEvaluate
        };
        let metadata = self
            .database
            .read()
            .map_err(|_e| DB_LOCK_POISONED)?
            .plugin_metadata(plugin_name, MergeMode::WithoutUserMetadata, eval)?;

        Ok(metadata)
    }

    pub fn user_metadata(
        &self,
        plugin_name: &str,
        evaluate_conditions: bool,
    ) -> Result<Option<PluginMetadata>, Error> {
        let eval = if evaluate_conditions {
            EvalMode::Evaluate
        } else {
            EvalMode::DoNotEvaluate
        };
        let metadata = self
            .database
            .read()
            .map_err(|_e| DB_LOCK_POISONED)?
            .plugin_user_metadata(plugin_name, eval)?;

        Ok(metadata)
    }

    pub fn non_user_metadata(&self, plugin: &Plugin) -> Result<Option<PluginMetadata>, Error> {
        let file_bash_tags = plugin.bash_tags();

        let masterlist_metadata = self.masterlist_metadata(plugin.name(), true)?;

        if file_bash_tags.is_empty() {
            return Ok(masterlist_metadata);
        }

        let mut metadata = PluginMetadata::new(plugin.name())?;
        let file_bash_tags = file_bash_tags
            .iter()
            .map(|t| Tag::new(t.clone(), TagSuggestion::Addition))
            .collect();
        metadata.set_tags(file_bash_tags);

        if let Some(mut masterlist_metadata) = masterlist_metadata {
            masterlist_metadata.merge_metadata(&metadata);
            return Ok(Some(masterlist_metadata));
        }

        Ok(Some(metadata))
    }

    pub fn set_user_groups(&mut self, groups: Vec<Group>) {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.database
            .write()
            .expect(DB_LOCK_POISONED)
            .set_user_groups(groups);
    }

    pub fn add_user_metadata(&mut self, metadata: PluginMetadata) {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.database
            .write()
            .expect(DB_LOCK_POISONED)
            .set_plugin_user_metadata(metadata);
    }

    pub fn clear_user_metadata(&mut self, plugin_name: &str) {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.database
            .write()
            .expect(DB_LOCK_POISONED)
            .discard_plugin_user_metadata(plugin_name);
    }

    pub fn clear_all_user_metadata(&mut self) {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.database
            .write()
            .expect(DB_LOCK_POISONED)
            .discard_all_user_metadata();
    }

    pub fn save_user_metadata(&self) -> Result<(), Error> {
        let mut options = MetadataWriteOptions::new();
        options.set_truncate(true);

        self.database
            .read()
            .map_err(|_e| DB_LOCK_POISONED)?
            .write_user_metadata(&self.userlist_path(), &options)?;
        Ok(())
    }

    #[must_use]
    pub fn load_order_as_text_table<S: AsRef<str>>(&self, load_order: &[S]) -> String {
        use std::fmt::Write;

        let mut counts = ActivePluginCounts::default();

        let mut text = String::new();
        for plugin_name in load_order {
            let Some(plugin) = self.plugin(plugin_name.as_ref()) else {
                continue;
            };

            let is_active = self.is_plugin_active(plugin_name.as_ref());

            #[expect(clippy::expect_used)]
            if is_active && plugin.is_light_plugin() {
                write!(
                    text,
                    "254 FE {:3X} {}\r\n",
                    counts.light,
                    plugin_name.as_ref()
                )
                .expect("writing to a string should be infallible");
                counts.light += 1;
            } else if is_active && plugin.is_medium_plugin() {
                write!(
                    text,
                    "253 FD {:2X} {}\r\n",
                    counts.medium,
                    plugin_name.as_ref()
                )
                .expect("writing to a string should be infallible");
                counts.medium += 1;
            } else if is_active {
                write!(
                    text,
                    "{:3} {:2X}     {}\r\n",
                    counts.full,
                    counts.full,
                    plugin_name.as_ref()
                )
                .expect("writing to a string should be infallible");
                counts.full += 1;
            } else {
                write!(text, "           {}\r\n", plugin_name.as_ref())
                    .expect("writing to a string should be infallible");
            }
        }

        text
    }

    #[must_use]
    pub fn file_exists(&self, file: &str) -> bool {
        self.resolve_game_file_path(file).is_some()
    }

    fn loot_game_path(&self) -> PathBuf {
        get_loot_game_path(&self.loot_data_path, self.settings.loot_folder_name())
    }

    fn backups_path(&self) -> PathBuf {
        self.loot_game_path().join("backups")
    }

    fn find_installed_plugin_paths(&self, inner: &libloot::Game) -> Result<Vec<PathBuf>, Error> {
        let mut found_file_paths = Vec::new();
        let mut found_filenames = HashSet::new();

        let mut record_path = |path: PathBuf| {
            let filename = UniCase::new(
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
            );
            if !found_filenames.contains(&filename) {
                found_file_paths.push(path);
                found_filenames.insert(filename.clone());
            }

            filename
        };

        let mut process_directory = |dir: &PathBuf| {
            find_files(self.settings.id(), dir.as_path(), &mut |p| {
                record_path(p);
            })
        };

        if self.settings.id() == GameId::OpenMW {
            for data_path in inner.additional_data_paths().iter().rev() {
                process_directory(data_path)?;
            }
        } else {
            for data_path in inner.additional_data_paths() {
                process_directory(data_path)?;
            }
        }

        let mut data_path_filenames = HashSet::new();

        find_files(
            self.settings.id(),
            &self.settings.data_path(),
            &mut |file_path| {
                let filename = record_path(file_path);

                if self.settings.id() == GameId::Starfield {
                    data_path_filenames.insert(filename);
                }
            },
        )?;

        let found_plugin_paths = filter_for_plugins(
            found_file_paths,
            self.settings.id(),
            inner,
            &data_path_filenames,
        );

        Ok(found_plugin_paths)
    }

    fn resolve_game_file_path(&self, plugin_name: &str) -> Option<PathBuf> {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        let inner = self.inner.read().expect(GAME_LOCK_POISONED);
        resolve_game_file_path(
            self.settings.id(),
            inner.additional_data_paths(),
            &self.settings.data_path(),
            plugin_name,
        )
    }

    fn append_messages(&self, messages: Vec<SourcedMessage>) {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.messages
            .lock()
            .expect(MESSAGE_LOCK_POISONED)
            .extend(messages);
    }

    fn remove_messages_from(&self, sources: &[MessageSource]) {
        #[expect(
            clippy::expect_used,
            reason = "The lock is poisoned if a panic has occurred, and if that happened then CXX's panic handler will have already terminated the process."
        )]
        self.messages
            .lock()
            .expect(MESSAGE_LOCK_POISONED)
            .retain(|m| !sources.contains(&m.source));
    }

    fn load_current_load_order_state(&self, inner: &mut libloot::Game) {
        self.remove_messages_from(&[MessageSource::LoadLoadOrderStateFailed]);

        if let Err(e) = inner.load_current_load_order_state() {
            log::error!("Failed to load current load order. Details: {e}");

            self.append_message(SourcedMessage::from_plain_text(
                MessageType::Error,
                MessageSource::LoadLoadOrderStateFailed,
                &translate("Failed to load the current load order, information displayed may be incorrect.")
            ));
        }
    }

    pub fn metadata_as_bbcode_yaml(&self, plugin_name: &str) -> Result<String, Error> {
        log::debug!("Copying metadata for plugin {plugin_name}");

        let masterlist_metadata = self.masterlist_metadata(plugin_name, false)?;

        let metadata = if let Some(mut user_metadata) = self.user_metadata(plugin_name, false)? {
            if let Some(masterlist_metadata) = masterlist_metadata {
                user_metadata.merge_metadata(&masterlist_metadata);
            }
            user_metadata
        } else if let Some(masterlist_metadata) = masterlist_metadata {
            masterlist_metadata
        } else {
            PluginMetadata::new(plugin_name)?
        };

        Ok(format!(
            "[spoiler][code]\n{}\n[/code][/spoiler]",
            metadata.as_yaml()
        ))
    }
}

impl GameInspector for Game {
    fn is_plugin_active(&self, plugin_name: &str) -> bool {
        Game::is_plugin_active(self, plugin_name)
    }

    fn file_exists(&self, file_name: &str) -> bool {
        Game::file_exists(self, file_name)
    }

    fn evaluate_constraint(&self, constraint: &str) -> Result<bool, Error> {
        let db = self.database.read().map_err(|_e| DB_LOCK_POISONED)?;
        Ok(db.evaluate(constraint)?)
    }

    fn supports_light_plugins(&self) -> bool {
        Game::supports_light_plugins(self)
    }

    fn game_id(&self) -> GameId {
        self.settings.id()
    }

    fn minimum_header_version(&self) -> f32 {
        self.settings.minimum_header_version()
    }

    fn is_group_defined(&self, group_name: &str) -> bool {
        self.database.read().is_ok_and(|db| {
            db.groups(MergeMode::WithUserMetadata)
                .iter()
                .any(|g| g.name() == group_name)
        })
    }

    fn read_bash_tags_file(
        &self,
        plugin_name: &str,
    ) -> Result<Vec<libloot::metadata::Tag>, crate::Error> {
        validation::read_bash_tags_file(&self.settings.data_path(), plugin_name)
    }

    fn get_plugin(&self, plugin_name: &str) -> Option<impl PluginInspector> {
        Game::plugin(self, plugin_name)
    }
}

fn supports_light_plugins(game_id: GameId, data_path: &Path) -> bool {
    match game_id {
        GameId::TES3
        | GameId::TES4
        | GameId::Nehrim
        | GameId::TES5
        | GameId::Enderal
        | GameId::FO3
        | GameId::FONV
        | GameId::FO4VR
        | GameId::OpenMW
        | GameId::OblivionRemastered => false,
        GameId::TES5SE | GameId::EnderalSE | GameId::FO4 | GameId::Starfield => true,
        // Light plugins are not supported unless an SKSEVR plugin is used.
        // This assumes that the plugin's dependencies are also installed and that
        // the game is launched with SKSEVR. The dependencies are intentionally
        // not checked to allow them to change over time without breaking this
        // check.
        GameId::TES5VR => data_path
            .join("SKSE")
            .join("Plugins")
            .join("skyrimvresl.dll")
            .exists(),
    }
}

fn load_creation_club_plugins(
    game_id: GameId,
    game_path: &Path,
) -> Result<HashSet<UniCase<String>>, Error> {
    if !game_id.had_creation_club() {
        log::debug!(
            "The current game was not part of the Creation Club while it was active, skipping loading Creation Club plugin names."
        );
        return Ok(HashSet::new());
    }

    let Some(ccc_filename) = game_id.get_ccc_filename() else {
        log::debug!(
            "The current game does not have a CCC file, the Creation Club filter will have no effect."
        );
        return Ok(HashSet::new());
    };

    let ccc_path = game_path.join(ccc_filename);

    if !ccc_path.exists() {
        log::debug!(
            "The CCC file at {} does not exist, the Creation Club filter will have no effect.",
            ccc_path.display()
        );
        return Ok(HashSet::new());
    }

    let contents = std::fs::read_to_string(ccc_path)?;

    let set = contents
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| UniCase::new(l.to_owned()))
        .collect();

    log::debug!("The following plugins will be hidden by the Creation Club filter: {set:?}");

    Ok(set)
}

fn create_messages_for_removed_plugins<T: AsRef<str>>(
    removed_plugins: &[T],
) -> Result<Vec<SourcedMessage>, Error> {
    removed_plugins
        .iter()
        .map(|p| {
            let text = formatx!(
                translate("LOOT has detected that \"{0}\" is invalid and is now ignoring it."),
                p.as_ref()
            );

            text.map(|t| {
                SourcedMessage::from_plain_text(
                    MessageType::Warn,
                    MessageSource::RemovedPluginsCheck,
                    &t,
                )
            })
            .map_err(Error::from)
        })
        .collect()
}

fn create_sorting_cyclic_interaction_error_message(
    cycle: &[Vertex],
) -> Result<SourcedMessage, Error> {
    let (Some(first), Some(last)) = (cycle.first(), cycle.last()) else {
        return Err("cannot create an error message for an empty cycle".into());
    };

    Ok(SourcedMessage::from_formatted_text(
        MessageType::Error,
        MessageSource::CyclicInteraction,
        formatx!(
            translate("Cyclic interaction detected between \"{0}\" and \"{1}\": {2}"),
            &escape_markdown_ascii_punctuation(first.name()),
            &escape_markdown_ascii_punctuation(last.name()),
            describe_cycle(cycle)
        )?,
    ))
}

fn create_sorting_undefined_group_error_message(group_name: &str) -> Result<SourcedMessage, Error> {
    Ok(SourcedMessage::from_plain_text(
        MessageType::Error,
        MessageSource::MissingGroup,
        &formatx!(translate("The group \"{0}\" does not exist."), group_name)?,
    ))
}

fn get_removed_groups<'a>(old: &'a [Group], new: &[Group]) -> Vec<&'a str> {
    let new_set: HashSet<_> = new.iter().map(Group::name).collect();

    let mut removed = Vec::new();
    for group in old {
        if !new_set.contains(group.name()) {
            removed.push(group.name());
        }
    }

    removed
}

fn recover_removed_groups(
    game: &mut libloot::Game,
    old_groups: &[Group],
    removed_group_names: &[&str],
    userlist_path: &Path,
) -> Result<HashMap<String, String>, Error> {
    let mut names_to_change: HashMap<String, String> = HashMap::new();
    let mut names_to_keep: HashSet<String> = HashSet::new();

    let db = game.database();
    let mut db = db.write().map_err(|_e| DB_LOCK_POISONED)?;

    // Get references in user groups.
    let mut user_groups = db.user_groups().to_vec();

    // Don't rename groups that already have user metadata entries.
    for group in &user_groups {
        if removed_group_names.contains(&group.name()) {
            names_to_keep.insert(group.name().to_owned());
        }
    }

    // Look for removed groups that are referenced in user metadata.
    for group in &user_groups {
        for after_group in group.after_groups() {
            if removed_group_names.contains(&after_group.as_str())
                && !names_to_keep.contains(after_group)
            {
                names_to_change.insert(
                    after_group.to_owned(),
                    format!("{after_group}{RECOVERED_GROUP_SUFFIX}"),
                );
            }
        }
    }

    // It's not currently possible to get all loaded plugin (user) metadata
    // objects from libloot, so instead attempt it by querying the user
    // metadata for each installed plugin.
    for plugin in game.loaded_plugins() {
        if let Some(mut metadata) =
            db.plugin_user_metadata(plugin.name(), EvalMode::DoNotEvaluate)?
            && let Some(group_name) = metadata.group()
            && removed_group_names.contains(&group_name)
            && !names_to_keep.contains(group_name)
        {
            let new_name = format!("{group_name}{RECOVERED_GROUP_SUFFIX}");
            names_to_change.insert(group_name.to_owned(), new_name.clone());

            metadata.set_group(new_name);

            db.set_plugin_user_metadata(metadata);
        }
    }

    // Get references in old masterlist groups.
    let mut group_processing_queue = Vec::new();
    for group in old_groups {
        if names_to_change.contains_key(group.name()) || names_to_keep.contains(group.name()) {
            // This group will be recovered, make sure that the groups it loads after
            // either still exist or will also be recovered.
            for after_group in group.after_groups() {
                group_processing_queue.push(after_group.as_str());
            }
        } else if removed_group_names.contains(&group.name()) {
            // This isn't marked for recovery, but it will need to be recovered if it
            // references another group that is marked for recovery.
            for after_group in group.after_groups() {
                if names_to_change.contains_key(after_group) || names_to_keep.contains(after_group)
                {
                    group_processing_queue.push(group.name());
                    break;
                }
            }
        }
    }

    while let Some(group_name) = group_processing_queue.pop() {
        if removed_group_names.contains(&group_name) {
            // This group was removed.
            if !names_to_keep.contains(group_name) {
                names_to_change.insert(
                    group_name.to_owned(),
                    format!("{group_name}{RECOVERED_GROUP_SUFFIX}"),
                );
            }

            // Also process the groups this one loads after to make sure that all of
            // them will still exist.
            if let Some(group) = old_groups.iter().find(|g| g.name() == group_name) {
                for after_group in group.after_groups() {
                    group_processing_queue.push(after_group);
                }
            }
        }
    }

    recover_removed_groups_as_user_groups(
        &mut user_groups,
        &names_to_change,
        &names_to_keep,
        old_groups,
    );

    db.set_user_groups(user_groups);

    let mut write_options = MetadataWriteOptions::new();
    write_options.set_truncate(true);
    db.write_user_metadata(userlist_path, &write_options)?;

    Ok(names_to_change)
}

fn recover_removed_groups_as_user_groups(
    user_groups: &mut Vec<Group>,
    names_to_change: &HashMap<String, String>,
    names_to_keep: &HashSet<String>,
    old_masterlist_groups: &[Group],
) {
    for group in user_groups.iter_mut() {
        update_group_names(group, names_to_change);
    }

    let get_referenced_name = |group_name| {
        if let Some(new_name) = names_to_change.get(group_name) {
            Some(new_name.as_str())
        } else if names_to_keep.contains(group_name) {
            Some(group_name)
        } else {
            None
        }
    };

    // Finally, for each referenced group, pull out its old masterlist
    // metadata and add it to the user metadata.
    for group in old_masterlist_groups {
        if let Some(ref_name) = get_referenced_name(group.name()) {
            // This group's after groups may refer to other removed groups that
            // will be renamed.
            let after_groups = group
                .after_groups()
                .iter()
                .map(|g| {
                    names_to_change
                        .get(g)
                        .cloned()
                        .unwrap_or_else(|| g.to_owned())
                })
                .collect();

            add_group(user_groups, ref_name, after_groups, group.description());
        } else {
            // Not a referenced group, but may load after one.
            let after_groups: Vec<_> = group
                .after_groups()
                .iter()
                .filter_map(|g| get_referenced_name(g))
                .map(str::to_owned)
                .collect();

            if !after_groups.is_empty() {
                add_group(user_groups, group.name(), after_groups, None);
            }
        }
    }
}

fn update_group_names(group: &mut Group, names_to_change: &HashMap<String, String>) {
    let new_name = names_to_change
        .get(group.name())
        .map_or(group.name(), String::as_str);

    let mut has_changed = new_name == group.name();

    let mut after_groups = group.after_groups().to_vec();
    for after_group in &mut after_groups {
        if let Some(new_name) = names_to_change.get(after_group) {
            *after_group = new_name.clone();
            has_changed = true;
        }
    }

    if has_changed {
        if let Some(description) = group.description() {
            *group = Group::new(new_name.to_owned())
                .with_after_groups(after_groups)
                .with_description(description.to_owned());
        } else {
            *group = Group::new(new_name.to_owned()).with_after_groups(after_groups);
        }
    }
}

fn add_group(
    groups: &mut Vec<Group>,
    target_group_name: &str,
    mut after_groups: Vec<String>,
    description: Option<&str>,
) {
    if let Some(existing) = groups.iter_mut().find(|g| g.name() == target_group_name) {
        after_groups.extend(existing.after_groups().iter().cloned());

        if let Some(desc) = existing.description() {
            *existing = Group::new(existing.name().to_owned())
                .with_after_groups(after_groups)
                .with_description(desc.to_owned());
        } else {
            *existing = Group::new(existing.name().to_owned()).with_after_groups(after_groups);
        }
    } else if let Some(desc) = description {
        groups.push(
            Group::new(target_group_name.to_owned())
                .with_after_groups(after_groups)
                .with_description(desc.to_owned()),
        );
    } else {
        groups.push(Group::new(target_group_name.to_owned()).with_after_groups(after_groups));
    }
}

fn find_files(
    #[cfg_attr(not(windows), expect(unused_variables))] game_id: GameId,
    directory: &Path,
    process_path: &mut impl FnMut(PathBuf),
) -> Result<(), Error> {
    if !directory.exists() {
        return Ok(());
    }

    log::trace!("Scanning for files in {}", directory.display());

    #[expect(
        clippy::filetype_is_file,
        reason = "This intentionally distinguishes between regular files and symlinks."
    )]
    for entry in std::fs::read_dir(directory)?.filter_map(Result::ok) {
        let file_type = entry.file_type()?;

        #[cfg(windows)]
        let allow_file = file_type.is_file()
            || (matches!(game_id, GameId::OpenMW | GameId::OblivionRemastered)
                && file_type.is_symlink());

        #[cfg(not(windows))]
        let allow_file = file_type.is_file() || (file_type.is_symlink() && entry.path().is_file());

        if allow_file {
            process_path(entry.path());
        }
    }

    Ok(())
}

fn filter_for_plugins(
    found_file_paths: Vec<PathBuf>,
    game_id: GameId,
    game: &libloot::Game,
    data_path_filenames: &HashSet<UniCase<String>>,
) -> Vec<PathBuf> {
    let is_valid_plugin = |path: &Path| {
        let is_valid = game.is_valid_plugin(path);
        if is_valid {
            log::debug!("Found plugin: {}", path.display());
        }
        is_valid
    };

    let is_in_data_path = |path: &Path| {
        let filename = UniCase::new(
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
        );
        let keep = data_path_filenames.contains(&filename);
        if !keep {
            log::debug!(
                "Ignoring plugin {} as it is not also present in the game install's Data folder",
                path.display()
            );
        }
        keep
    };

    let should_keep_path = |path: &Path| {
        (game_id != GameId::Starfield || is_in_data_path(path)) && is_valid_plugin(path)
    };

    found_file_paths
        .into_par_iter()
        .filter(|path| should_keep_path(path))
        .collect()
}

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
