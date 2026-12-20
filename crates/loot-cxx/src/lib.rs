#![allow(unsafe_code, unreachable_pub)]
#![allow(
    clippy::unnecessary_box_returns,
    reason = "CXX requires many returns to be boxed"
)]

mod log;
mod wrappers;

use loot_rs::{
    contains, contains_ignore_ascii_case, default_masterlist_url, ends_with,
    ends_with_ignore_ascii_case, escape_markdown_ascii_punctuation, from_windows_1252,
    get_preferred_ui_languages, is_dll_loaded, join, replace_all, split, starts_with,
    starts_with_ignore_ascii_case, to_lowercase, to_uppercase, to_windows_1252, translate,
    translate_with_plural, trim_ascii_whitespace,
};

use log::{Callback, CallbackLogger, init_logger, set_log_level};
use wrappers::{
    backup::create_backup_zip,
    find_installed_games,
    game::{Game, new_game},
    game_id::{default_loot_folder_name, default_masterlist_repo_name, master_filename},
    game_settings::{GameSettings, default_game_settings, new_game_settings},
    get_loot_game_path,
    groups_graph::{calculate_graph_layout, load_node_positions, save_node_positions},
    init_loot_game_folder, is_installed, is_official_plugin,
    libloot::{
        File, Filename, Group, Location, Message, MessageContent, OptionalCrc, OptionalPlugin,
        OptionalPluginMetadata, Plugin, PluginCleaningData, PluginMetadata, Tag,
        group_default_name, libloot_revision, libloot_version, message_content_default_language,
        multilingual_message, new_file, new_filename, new_group, new_location, new_message,
        new_message_content, new_plugin_cleaning_data, new_plugin_metadata, new_tag,
        select_message_content,
    },
    metadata_revision::{read_file_revision, update_file, update_file_with_data},
    os::{
        compare_filenames, find_xbox_gaming_root_paths, get_executable_directory,
        get_local_app_data, get_user_profile_path,
    },
    set_up_translations,
    settings::{LootSettings, default_loot_settings, find_preferred_language},
    state::{
        LootPaths, LootState, OptionalPluginItem, ProgressCallback, QueryContext, QueryHandle,
        QueryResultHandle, new_loot_paths, new_loot_state,
    },
    to_sourced_messages,
};

use crate::ffi::OptionalMessageContentRef;

/// # Safety
///
/// `callback` should be a pointer to a function with static lifetime and
/// matching signature.
///
/// The first argument is the logging severity level, using the values defined
/// by libloot's `LogLevel` enum.
///
/// The second argument is a pointer to the start of the message string to log,
/// which must be encoded using UTF-8. The string must not be assumed to be
/// null-terminated.
///
/// The third argument is the length of the message string to log.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn loot_init_rust_logger(callback: Callback) -> bool {
    let logger = CallbackLogger::new(callback);

    init_logger(logger).is_ok()
}

#[derive(Clone, Copy, Debug)]
pub struct EmptyOptionalError;

impl std::fmt::Display for EmptyOptionalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "optional is empty")
    }
}

impl std::error::Error for EmptyOptionalError {}

impl OptionalMessageContentRef {
    pub fn is_some(&self) -> bool {
        !self.pointer.is_null()
    }

    /// # Safety
    ///
    /// This is safe as long as the pointer in the `OptionalRef` is still valid.
    pub unsafe fn as_ref(&self) -> Result<&MessageContent, EmptyOptionalError> {
        if self.pointer.is_null() {
            Err(EmptyOptionalError)
        } else {
            // SAFETY: This is safe as long as self.0 is still valid.
            unsafe { Ok(&*self.pointer) }
        }
    }
}

impl From<Option<&MessageContent>> for OptionalMessageContentRef {
    fn from(value: Option<&MessageContent>) -> Self {
        match value {
            Some(p) => OptionalMessageContentRef { pointer: p },
            None => OptionalMessageContentRef {
                pointer: std::ptr::null(),
            },
        }
    }
}

#[allow(
    let_underscore_drop,
    missing_debug_implementations,
    clippy::allow_attributes,
    clippy::multiple_unsafe_ops_per_block,
    clippy::needless_lifetimes,
    clippy::vec_box,
    clippy::unnecessary_box_returns
)]
#[cxx::bridge(namespace = "loot::rust")]
pub(crate) mod ffi {

    #[derive(Copy, Clone, Debug)]
    pub struct NodeSize {
        pub width: f64,
        pub height: f64,
    }

    #[derive(Copy, Clone, Debug)]
    pub struct Edge {
        pub source: usize,
        pub destination: usize,
    }

    #[derive(Copy, Clone, Debug)]
    pub struct NodePosition {
        pub x: f64,
        pub y: f64,
    }

    pub struct NamedNodePosition {
        pub group_name: String,
        pub x: f64,
        pub y: f64,
    }

    #[derive(Clone, Debug)]
    pub struct MetadataRevision {
        pub id: String,
        pub date: String,
    }

    pub struct LoadOrderBackup {
        pub path: String,
        pub name: String,
        pub unix_timestamp_ms: i64,
        pub auto_delete: bool,
        pub load_order: Vec<String>,
    }

    #[derive(Debug, PartialEq)]
    pub struct HiddenMessage {
        pub pluginName: String,
        pub text: String,
    }

    #[derive(PartialEq)]
    pub struct Language {
        pub locale: String,
        pub name: String,
    }

    pub struct SettingsMigrationResult {
        pub preludeMigrationFailed: bool,
        pub masterlistMigrationFailed: bool,
    }

    pub struct InstalledGame {
        pub name: String,
        pub folder_name: String,
    }

    pub struct LoadOrderPlugin {
        pub name: String,
        pub hasLoadOrderIndex: bool,
        pub loadOrderIndex: u32,
    }

    pub struct OptionalWindowPosition {
        pub isSome: bool,
        pub value: WindowPosition,
    }

    #[derive(Copy, Clone, Debug, Default)]
    pub struct WindowPosition {
        pub top: i32,
        pub bottom: i32,
        pub left: i32,
        pub right: i32,
        pub maximised: bool,
    }

    #[derive(Copy, Clone)]
    pub struct FilterSettings {
        pub hideVersionNumbers: bool,
        pub hideCRCs: bool,
        pub hideBashTags: bool,
        pub hideLocations: bool,
        pub hideNotes: bool,
        pub hideOfficialPluginsCleaningMessages: bool,
        pub hideAllPluginMessages: bool,
        pub hideInactivePlugins: bool,
        pub hideMessagelessPlugins: bool,
        pub hideCreationClubPlugins: bool,
        pub showOnlyNewMessages: bool,
        pub showOnlyEmptyPlugins: bool,
        pub showOnlyPluginsWithLoadAfterMetadata: bool,
        pub showOnlyPluginsWithLoadAfterUserMetadata: bool,
        pub showOnlyPluginsWithoutLoadOrderMetadata: bool,
    }

    pub struct GeneralSettings {
        pub enableDebugLogging: bool,
        pub updateMasterlistBeforeSort: bool,
        pub enableLootUpdateCheck: bool,
        pub useNoSortingChangesDialog: bool,
        pub warnOnCaseSensitiveGamePaths: bool,
        pub defaultGame: String,
        pub language: String,
        pub preludeSource: String,
        pub theme: String,
    }

    pub struct SourcedMessage {
        pub message_type: MessageType,
        pub source: MessageSource,
        pub text: String,
    }

    pub struct PluginItemLocation {
        pub name: String,
        pub url: String,
    }

    pub struct PluginItem {
        pub game_id: GameId,
        pub name: String,
        pub hasLoadOrderIndex: bool,
        pub loadOrderIndex: u32,
        pub hasCrc: bool,
        pub crc: u32,
        pub hasVersion: bool,
        pub version: String,
        pub hasGroup: bool,
        pub group: String,
        pub hasCleaningUtility: bool,
        pub cleaningUtility: String,
        pub isActive: bool,
        pub isDirty: bool,
        pub isEmpty: bool,
        pub isMaster: bool,
        pub isBlueprintMaster: bool,
        pub isLightPlugin: bool,
        pub isMediumPlugin: bool,
        pub loadsArchive: bool,
        pub hasUserMetadata: bool,
        pub isCreationClubPlugin: bool,
        pub hasLoadAfterMetadata: bool,
        pub hasLoadAfterUserMetadata: bool,
        pub hasLoadOrderMetadata: bool,
        pub currentTags: Vec<String>,
        pub addTags: Vec<String>,
        pub removeTags: Vec<String>,
        pub messages: Vec<SourcedMessage>,
        pub locations: Vec<PluginItemLocation>,
    }

    pub struct OverlappingPluginItem {
        pub item: PluginItem,
        pub overlaps: bool,
    }

    pub struct OptionalU32 {
        pub isSome: bool,
        pub value: u32,
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum MessageSource {
        messageMetadata,
        requirementMetadata,
        incompatibilityMetadata,
        cleaningMetadata,
        missingMaster,
        inactiveMaster,
        lightPluginRequiresNonMaster,
        invalidLightPlugin,
        invalidUpdatePlugin,
        invalidHeaderVersion,
        missingGroup,
        bashTagsOverride,
        init,
        autoSortCancellation,
        updateCheck,
        loadLoadOrderStateFailed,
        unsortedLoadOrderCheck,
        activePluginsCountCheck,
        removedPluginsCheck,
        caseSensitivePathCheck,
        selfMaster,
        lightPluginNotSupported,
        invalidMediumPlugin,
        blueprintMasterMaster,
        blueprintNonMaster,
        blueprintShipsNonEsm,
        blueprintShipsNonBlueprint,
        recoveredGroup,
        recoveredGroupDetected,
        cyclicInteraction,
        conditionEvalFailed,
        parsingMetadataFailed,
    }

    pub enum QueryResultKind {
        pluginItems,
        overlappingPlugins,
        error,
        consumed,
    }

    #[derive(Debug)]
    pub enum GameId {
        tes3,
        tes4,
        nehrim,
        tes5,
        enderal,
        tes5se,
        enderalse,
        tes5vr,
        fo3,
        fonv,
        fo4,
        fo4vr,
        starfield,
        openmw,
        oblivionRemastered,
    }

    extern "Rust" {
        pub fn master_filename(game_id: GameId) -> &'static str;

        pub fn default_loot_folder_name(game_id: GameId) -> &'static str;

        pub fn default_masterlist_repo_name(game_id: GameId) -> &'static str;
    }

    extern "Rust" {
        pub fn get_preferred_ui_languages() -> Vec<String>;

        pub fn is_dll_loaded(dll_filename: &str) -> bool;

        pub fn get_executable_directory() -> Result<String>;

        pub fn compare_filenames(lhs: &str, rhs: &str) -> i32;

        pub fn get_user_profile_path() -> String;

        pub fn get_local_app_data() -> String;

        pub fn find_xbox_gaming_root_paths() -> Vec<String>;
    }

    extern "Rust" {
        pub fn get_loot_game_path(loot_data_path: &str, game_loot_folder_name: &str) -> String;

        pub fn init_loot_game_folder(loot_data_path: &str, settings: &GameSettings) -> Result<()>;
    }

    extern "Rust" {
        pub fn to_sourced_messages(
            messages: Vec<Box<Message>>,
            source: MessageSource,
            language: &str,
        ) -> Vec<SourcedMessage>;
    }

    extern "Rust" {
        pub fn escape_markdown_ascii_punctuation(text: &str) -> String;
    }

    extern "Rust" {
        type Game;

        pub fn new_game(settings: Box<GameSettings>, loot_data_path: &str) -> Result<Box<Game>>;

        pub fn settings_mut(&mut self) -> &mut GameSettings;

        pub fn load_creation_club_plugins(&self) -> Result<()>;

        pub fn is_creation_club_plugin(&self, plugin_name: String) -> bool;

        pub fn plugin(&self, plugin_name: &str) -> Box<OptionalPlugin>;

        pub fn plugins(&self) -> Vec<Box<Plugin>>;

        pub fn check_install_validity(
            &self,
            plugin: &Plugin,
            metadata: &PluginMetadata,
            language: &str,
        ) -> Result<Vec<SourcedMessage>>;

        pub fn redate_plugins(&mut self) -> Result<()>;

        pub fn create_load_order_backup(&self, name: &str) -> Result<()>;

        pub fn find_load_order_backups(&self) -> Result<Vec<LoadOrderBackup>>;

        pub fn load_all_installed_plugins(&self, headers_only: bool) -> Result<()>;

        pub fn are_plugins_fully_loaded(&self) -> bool;

        pub fn supports_light_plugins(&self) -> bool;

        pub fn supports_medium_plugins(&self) -> bool;

        pub fn masterlist_path(&self) -> String;

        pub fn userlist_path(&self) -> String;

        pub fn group_node_positions_path(&self) -> String;

        pub fn active_plugins_file_path(&self) -> String;

        pub fn old_messages_path(&self) -> String;

        pub fn load_order(&self) -> Vec<String>;

        pub fn set_load_order(&mut self, load_order: &[&str]) -> Result<()>;

        pub fn is_plugin_active(&self, plugin_name: &str) -> bool;

        pub fn active_load_order_index(&self, plugin: &Plugin, load_order: &[&str]) -> OptionalU32;

        pub fn is_load_order_ambiguous(&self) -> Result<bool>;

        pub fn sort_plugins(&mut self) -> Result<Vec<String>>;

        pub fn increment_sort_count(&mut self);

        pub fn decrement_sort_count(&mut self);

        pub fn messages(
            &self,
            language: &str,
            warn_on_case_sensitive_paths: bool,
        ) -> Result<Vec<SourcedMessage>>;

        pub fn append_message(&mut self, message: SourcedMessage);

        pub fn load_metadata(&self, prelude_path: &str) -> Result<()>;

        pub fn check_for_recovered_groups(&mut self);

        pub fn known_bash_tags(&self) -> Vec<String>;

        pub fn groups(&self) -> Vec<Box<Group>>;

        pub fn masterlist_groups(&self) -> Vec<Box<Group>>;

        pub fn user_groups(&self) -> Vec<Box<Group>>;

        pub fn masterlist_metadata(
            &self,
            plugin_name: &str,
            evaluate_conditions: bool,
        ) -> Result<Box<OptionalPluginMetadata>>;

        pub fn user_metadata(
            &self,
            plugin_name: &str,
            evaluate_conditions: bool,
        ) -> Result<Box<OptionalPluginMetadata>>;

        pub fn non_user_metadata(&self, plugin: &Plugin) -> Result<Box<OptionalPluginMetadata>>;

        pub fn set_user_groups(&mut self, groups: Vec<Box<Group>>);

        pub fn add_user_metadata(&mut self, metadata: Box<PluginMetadata>);

        pub fn clear_user_metadata(&mut self, plugin_name: &str);

        pub fn clear_all_user_metadata(&mut self);

        pub fn save_user_metadata(&self) -> Result<()>;

        pub fn load_order_as_text_table(&self, load_order: &[&str]) -> String;

        pub fn file_exists(&self, file: &str) -> bool;

        pub fn metadata_as_bbcode_yaml(&self, plugin_name: &str) -> Result<String>;
    }

    extern "Rust" {
        type LootPaths;

        pub fn new_loot_paths(app_path: &str, data_path: &str) -> Result<Box<LootPaths>>;

        pub fn log_path(&self) -> String;
    }

    extern "Rust" {
        type LootState;

        pub fn new_loot_state(paths: Box<LootPaths>) -> Box<LootState>;

        pub fn init(
            &mut self,
            cmd_line_game: &str,
            cmd_line_game_path: &str,
            auto_sort: bool,
        ) -> Result<()>;

        pub fn is_first_run(&self) -> bool;

        pub fn init_messages(&self) -> Vec<SourcedMessage>;

        pub fn get_installed_games(&self) -> Vec<InstalledGame>;

        pub fn has_unapplied_changes(&self) -> bool;

        pub fn increment_unapplied_change_count(&self);

        pub fn decrement_unapplied_change_count(&self);

        pub fn create_loot_data_backup(&self) -> Result<String>;

        pub fn get_current_language_locale(&self) -> String;

        pub fn get_theme(&self) -> String;

        pub fn get_prelude_source(&self) -> String;

        pub fn is_auto_sort_enabled(&self) -> bool;

        pub fn is_masterlist_update_before_sort_enabled(&self) -> bool;

        pub fn is_loot_update_check_enabled(&self) -> bool;

        pub fn is_no_sorting_changes_dialog_enabled(&self) -> bool;

        pub fn get_filters(&self) -> FilterSettings;

        pub fn has_current_game(&self) -> Result<bool>;

        pub fn current_game_id(&self) -> Result<GameId>;

        pub fn current_game_name(&self) -> Result<String>;

        pub fn current_game_folder_name(&self) -> Result<String>;

        pub fn does_current_game_support_light_plugins(&self) -> Result<bool>;

        pub fn does_current_game_support_medium_plugins(&self) -> Result<bool>;

        pub fn current_game_load_order(&self) -> Result<Vec<String>>;

        pub fn current_game_given_load_order_as_text_table(&self) -> Result<String>;

        pub fn current_game_load_order_as_text_table(
            &self,
            plugin_names: &[&str],
        ) -> Result<String>;

        pub fn is_current_game_load_order_ambiguous(&self) -> Result<bool>;

        pub fn current_game_plugin_count(&self) -> Result<usize>;

        pub fn current_game_file_exists(&self, file: &str) -> Result<bool>;

        pub fn current_game_masterlist_source(&self) -> Result<String>;

        pub fn current_game_masterlist_path(&self) -> Result<String>;

        pub fn current_game_old_messages_path(&self) -> Result<String>;

        pub fn current_game_active_plugins_file_path(&self) -> Result<String>;

        pub fn find_current_game_load_order_backups(&self) -> Result<Vec<LoadOrderBackup>>;

        pub fn set_current_game_load_order(&self, load_order: &[&str]) -> Result<()>;

        pub fn back_up_current_load_order(&self, name: &str) -> Result<()>;

        pub fn redate_current_game_plugins(&self) -> Result<()>;

        pub fn create_masterlist_revision_summary(&self) -> Result<MetadataRevision>;

        pub fn metadata_as_bbcode_yaml(&self, plugin_name: &str) -> Result<String>;

        pub fn current_game_known_bash_tags(&self) -> Result<Vec<String>>;

        pub fn update_last_game(&mut self) -> Result<()>;

        pub fn update_last_version(&mut self);

        pub fn save_settings(&self) -> Result<()>;

        pub fn loot_data_path(&self) -> String;

        pub fn themes_path(&self) -> String;

        pub fn prelude_path(&self) -> String;

        pub fn readme_path(&self) -> String;

        pub fn get_main_window_position(&self) -> OptionalWindowPosition;

        pub fn get_groups_editor_window_position(&self) -> OptionalWindowPosition;

        pub fn get_compare_load_orders_window_position(&self) -> OptionalWindowPosition;

        pub fn get_general_settings(&self) -> GeneralSettings;

        pub fn get_game_settings(&self) -> Vec<Box<GameSettings>>;

        pub fn get_languages(&self) -> Vec<Language>;

        pub fn store_main_window_position(&mut self, position: WindowPosition);

        pub fn store_groups_editor_window_position(&mut self, position: WindowPosition);

        pub fn store_compare_load_orders_window_position(&mut self, position: WindowPosition);

        pub fn store_filters(&mut self, filters: FilterSettings);

        pub fn record_current_game_hidden_messages(&mut self) -> Result<()>;

        pub fn record_settings(
            &mut self,
            general_settings: GeneralSettings,
            game_settings: Vec<Box<GameSettings>>,
        ) -> Result<()>;

        pub fn current_game_hidden_messages(&self) -> Result<Vec<HiddenMessage>>;

        pub fn plugin_has_hidden_messages(&self, plugin_name: &str) -> Result<bool>;

        pub fn has_hidden_general_messages(&self) -> Result<bool>;

        pub fn set_current_game_hidden_messages(
            &self,
            hidden_messages: Vec<HiddenMessage>,
        ) -> Result<()>;

        pub fn hide_current_game_message(
            &self,
            plugin_name: &str,
            message_text: &str,
        ) -> Result<()>;

        pub fn current_game_general_messages(&self) -> Result<Vec<SourcedMessage>>;

        pub fn current_game_masterlist_groups(&self) -> Result<Vec<Box<Group>>>;

        pub fn current_game_user_groups(&self) -> Result<Vec<Box<Group>>>;

        pub fn current_game_group_names(&self) -> Result<Vec<String>>;

        pub fn load_current_game_metadata(&self) -> Result<()>;

        pub fn check_for_current_game_recovered_groups(&self) -> Result<()>;

        pub fn append_current_game_message(&self, message: SourcedMessage) -> Result<()>;

        pub fn set_current_game_user_groups(&self, groups: Vec<Box<Group>>) -> Result<()>;

        pub fn add_current_game_user_metadata(&self, metadata: Box<PluginMetadata>) -> Result<()>;

        pub fn apply_current_game_user_metadata(&self, metadata: Box<PluginMetadata>)
        -> Result<()>;

        pub fn current_game_user_metadata(
            &self,
            plugin_name: &str,
        ) -> Result<Box<OptionalPluginMetadata>>;

        pub fn current_game_non_user_metadata(
            &self,
            plugin_name: &str,
        ) -> Result<Box<OptionalPluginMetadata>>;

        pub fn clear_current_game_user_metadata(
            &self,
            plugin_name: &str,
        ) -> Result<Box<OptionalPluginItem>>;

        pub fn clear_all_current_game_user_metadata(&self) -> Result<Vec<PluginItem>>;

        pub fn save_current_game_user_metadata(&self) -> Result<()>;

        pub fn load_group_node_positions(&self) -> Result<Vec<NamedNodePosition>>;

        pub fn save_group_node_positions(&self, positions: Vec<NamedNodePosition>) -> Result<()>;

        pub fn cancel_sort(&self) -> Result<Vec<LoadOrderPlugin>>;

        pub fn apply_sorted_load_order(&self, plugin_names: &[String]) -> Result<()>;

        pub fn create_plugin_item(
            &self,
            plugin_name: &str,
            load_order: &[String],
        ) -> Result<Box<OptionalPluginItem>>;

        pub fn create_plugin_items(&self) -> Result<Vec<PluginItem>>;

        pub unsafe fn create_change_game_query(
            &self,
            game_folder_name: &str,
            callback: *mut ProgressCallback,
            context: *mut QueryContext,
        ) -> Result<Box<QueryHandle>>;

        pub unsafe fn create_get_game_data_query(
            &self,
            callback: *mut ProgressCallback,
            context: *mut QueryContext,
        ) -> Box<QueryHandle>;

        pub fn create_get_overlapping_plugins_query(&self, plugin_name: &str) -> Box<QueryHandle>;

        pub unsafe fn create_sort_plugins_query(
            &self,
            callback: *mut ProgressCallback,
            context: *mut QueryContext,
        ) -> Box<QueryHandle>;
    }

    extern "Rust" {
        type QueryContext;
        type ProgressCallback;
    }

    extern "Rust" {
        type QueryHandle;

        pub fn execute_logic(&mut self) -> Box<QueryResultHandle>;
    }

    extern "Rust" {
        type QueryResultHandle;

        pub fn kind(&self) -> QueryResultKind;

        pub fn is_error(&self) -> bool;

        pub fn error_message(&self) -> Result<String>;

        pub fn take_plugin_items(&mut self) -> Result<Vec<PluginItem>>;

        pub fn take_overlapping_plugin_items(&mut self) -> Result<Vec<OverlappingPluginItem>>;
    }

    extern "Rust" {
        type OptionalPluginItem;

        pub fn is_some(&self) -> bool;

        pub fn take(&mut self) -> Result<PluginItem>;
    }

    extern "Rust" {
        pub fn is_official_plugin(game_id: GameId, plugin_name: &str) -> bool;
    }

    extern "Rust" {
        pub fn load_node_positions(path: &str) -> Result<Vec<NamedNodePosition>>;

        pub fn save_node_positions(path: &str, positions: Vec<NamedNodePosition>) -> Result<()>;
    }

    extern "Rust" {
        pub fn find_installed_games(
            games_settings: Vec<Box<GameSettings>>,
            xbox_gaming_root_paths: &[&str],
            preferred_ui_languages: &[&str],
        ) -> Vec<Box<GameSettings>>;

        pub fn is_installed(
            game_id: GameId,
            game_folder_name: &str,
            master_filename: &str,
            game_path: &str,
        ) -> bool;
    }

    extern "Rust" {
        fn find_preferred_language(
            preferred_ui_languages: &[&str],
            supported_languages: Vec<Language>,
        ) -> String;
    }

    extern "Rust" {
        type GameSettings;

        pub fn default_masterlist_url(repoName: &str) -> String;

        pub fn default_game_settings() -> Box<GameSettings>;

        pub fn new_game_settings(game_id: GameId, loot_folder_name: String) -> Box<GameSettings>;

        pub fn boxed_clone(&self) -> Box<GameSettings>;

        pub fn id(&self) -> GameId;

        pub fn loot_folder_name(&self) -> &str;

        pub fn name(&self) -> &str;

        pub fn set_name(&mut self, name: String);

        pub fn master_filename(&self) -> &str;

        pub fn set_master_filename(&mut self, master_filename: String);

        pub fn minimum_header_version(&self) -> f32;

        pub fn set_minimum_header_version(&mut self, value: f32);

        pub fn masterlist_source(&self) -> &str;

        pub fn set_masterlist_source(&mut self, masterlist_source: String);

        pub fn game_path(&self) -> String;

        pub fn set_game_path(&mut self, game_path: String);

        pub fn game_local_path(&self) -> String;

        pub fn set_game_local_path(&mut self, game_local_path: String);

        pub fn data_path(&self) -> String;

        pub fn hidden_messages(&self) -> Vec<HiddenMessage>;

        pub fn set_hidden_messages(&mut self, hidden_messages: Vec<HiddenMessage>);

        pub fn hide_message(&mut self, plugin_name: &str, message_text: &str);

        pub fn has_hidden_general_messages(&self) -> bool;

        pub fn plugin_has_hidden_messages(&self, plugin_name: &str) -> bool;
    }

    extern "Rust" {
        type LootSettings;

        pub fn default_loot_settings() -> Box<LootSettings>;

        pub fn load(
            &mut self,
            file_path: &str,
            preferred_ui_languages: &[&str],
        ) -> Result<SettingsMigrationResult>;

        pub fn save(&self, file_path: &str) -> Result<()>;

        pub fn is_debug_logging_enabled(&self) -> bool;

        pub fn is_masterlist_update_before_sort_enabled(&self) -> bool;

        pub fn is_loot_update_check_enabled(&self) -> bool;

        pub fn is_no_sorting_changes_dialog_enabled(&self) -> bool;

        pub fn is_warn_on_case_sensitive_game_paths_enabled(&self) -> bool;

        pub fn default_game(&self) -> &str;

        pub fn last_game(&self) -> &str;

        pub fn last_version(&self) -> &str;

        pub fn language(&self) -> &str;

        pub fn theme(&self) -> &str;

        pub fn prelude_source(&self) -> &str;

        pub fn main_window_position(&self) -> WindowPosition;

        pub fn groups_editor_window_position(&self) -> WindowPosition;

        pub fn compare_load_orders_window_position(&self) -> WindowPosition;

        pub fn general_settings(&self) -> GeneralSettings;

        pub fn game_settings(&self) -> Vec<Box<GameSettings>>;

        pub fn languages(&self) -> Vec<Language>;

        pub fn filters(&self) -> FilterSettings;

        pub fn set_general_settings(&mut self, settings: GeneralSettings);

        pub fn set_last_game(&mut self, value: String);

        pub fn set_last_version(&mut self, value: String);

        pub fn set_main_window_position(&mut self, value: WindowPosition);

        pub fn set_groups_editor_window_position(&mut self, value: WindowPosition);

        pub fn set_compare_load_orders_window_position(&mut self, value: WindowPosition);

        pub fn set_game_settings(&mut self, value: Vec<Box<GameSettings>>);

        pub fn set_filters(&mut self, filters: &FilterSettings);
    }

    extern "Rust" {
        // Backups
        ////////////

        fn create_backup_zip(source_dir: &str, zip_file_path: &str) -> Result<()>;

        // Metadata revisions
        ///////////////////////

        fn read_file_revision(path: &str) -> Result<MetadataRevision>;

        fn update_file_with_data(file_path: &str, data: &[u8]) -> Result<bool>;

        fn update_file(source: &str, destination: &str) -> Result<bool>;

        // Logging
        ////////////

        fn set_log_level(enable_debug: bool);

        // Groups Graph Layout
        /////////////////////////

        fn calculate_graph_layout(
            node_sizes: Vec<NodeSize>,
            edges: Vec<Edge>,
        ) -> Result<Vec<NodePosition>>;

        // Encoding conversions
        /////////////////////////

        fn to_windows_1252(text: &str) -> Result<Vec<u8>>;

        fn from_windows_1252(text: &[u8]) -> String;

        // String algorithms
        //////////////////////

        fn join(parts: &[&str], separator: &str) -> String;

        unsafe fn split<'a>(text: &'a str, split_on: &str) -> Vec<&'a str>;

        fn starts_with(text: &str, prefix: &str) -> bool;

        fn starts_with_ignore_ascii_case(text: &str, prefix: &str) -> bool;

        fn ends_with(text: &str, suffix: &str) -> bool;

        fn ends_with_ignore_ascii_case(text: &str, suffix: &str) -> bool;

        fn contains(text: &str, needle: &str) -> bool;

        fn contains_ignore_ascii_case(text: &str, needle: &str) -> bool;

        fn replace_all(haystack: &str, needle: &str, replacement: &str) -> String;

        fn trim_ascii_whitespace(text: &str) -> &str;

        fn to_lowercase(text: &str) -> String;

        fn to_uppercase(text: &str) -> String;

        // Gettext
        ////////////

        fn set_up_translations(locale: &str, locales_path: &str) -> Result<()>;

        fn translate(untranslated: &str) -> String;

        fn translate_with_plural(singular: &str, plural: &str, count: u32) -> String;
    }

    #[derive(Debug)]
    pub enum MessageType {
        Say,
        Warn,
        Error,
    }

    #[derive(Debug)]
    pub enum TagSuggestion {
        Addition,
        Removal,
    }

    pub enum LogLevel {
        Trace,
        Debug,
        Info,
        Warning,
        Error,
    }

    #[derive(Debug)]
    struct OptionalMessageContentRef {
        pointer: *const MessageContent,
    }

    extern "Rust" {
        pub fn is_some(self: &OptionalMessageContentRef) -> bool;

        pub unsafe fn as_ref<'a>(self: &'a OptionalMessageContentRef)
        -> Result<&'a MessageContent>;
    }

    extern "Rust" {
        fn libloot_version() -> String;
        fn libloot_revision() -> String;

        fn select_message_content(
            contents: &[MessageContent],
            language: &str,
        ) -> OptionalMessageContentRef;
    }

    extern "Rust" {
        type Message;

        pub fn new_message(
            message_type: MessageType,
            content: String,
            condition: &str,
        ) -> Result<Box<Message>>;

        pub fn multilingual_message(
            message_type: MessageType,
            contents: Vec<Box<MessageContent>>,
            condition: &str,
        ) -> Result<Box<Message>>;

        pub fn message_type(&self) -> MessageType;

        pub fn content(&self) -> &[MessageContent];

        pub fn condition(&self) -> &str;

        pub fn boxed_clone(&self) -> Box<Message>;
    }

    extern "Rust" {
        type MessageContent;

        pub fn message_content_default_language() -> &'static str;

        pub fn new_message_content(text: String, language: &str) -> Box<MessageContent>;

        pub fn text(&self) -> &str;

        pub fn language(&self) -> &str;

        pub fn boxed_clone(&self) -> Box<MessageContent>;
    }

    extern "Rust" {
        type Group;

        pub fn new_group(name: String, description: &str, after_groups: Vec<String>) -> Box<Group>;

        pub fn group_default_name() -> &'static str;

        pub fn boxed_clone(&self) -> Box<Group>;

        pub fn name(&self) -> &str;

        pub fn description(&self) -> &str;

        pub fn after_groups(&self) -> &[String];
    }

    extern "Rust" {
        type Plugin;

        pub fn name(&self) -> &str;

        /// NaN is used to indicate that the header version was not found.
        pub fn header_version(&self) -> f32;

        /// An empty string is used to indicate that no version was found.
        pub fn version(&self) -> &str;

        pub fn masters(&self) -> Result<Vec<String>>;

        pub fn bash_tags(&self) -> &[String];

        pub fn crc(&self) -> Box<OptionalCrc>;

        pub fn is_master(&self) -> bool;

        pub fn is_light_plugin(&self) -> bool;

        pub fn is_medium_plugin(&self) -> bool;

        pub fn is_update_plugin(&self) -> bool;

        pub fn is_blueprint_plugin(&self) -> bool;

        pub fn is_valid_as_light_plugin(&self) -> Result<bool>;

        pub fn is_valid_as_medium_plugin(&self) -> Result<bool>;

        pub fn is_valid_as_update_plugin(&self) -> Result<bool>;

        pub fn is_empty(&self) -> bool;

        pub fn loads_archive(&self) -> bool;

        pub fn do_records_overlap(&self, plugin: &Plugin) -> Result<bool>;

        pub fn boxed_clone(&self) -> Box<Plugin>;
    }

    extern "Rust" {
        type OptionalPlugin;

        pub fn is_some(&self) -> bool;

        pub unsafe fn as_ref<'a>(&'a self) -> Result<&'a Plugin>;
    }

    extern "Rust" {
        type OptionalCrc;

        pub fn is_some(&self) -> bool;

        pub unsafe fn as_ref<'a>(&'a self) -> Result<&'a u32>;
    }

    extern "Rust" {
        type OptionalPluginMetadata;

        pub fn is_some(&self) -> bool;

        pub unsafe fn as_ref<'a>(&'a self) -> Result<&'a PluginMetadata>;
    }

    extern "Rust" {
        type PluginMetadata;

        pub fn new_plugin_metadata(name: &str) -> Result<Box<PluginMetadata>>;

        pub fn name(&self) -> &str;

        /// An empty string is used to indicate that no group is set.
        pub fn group(&self) -> &str;

        pub fn load_after_files(&self) -> &[File];

        pub fn requirements(&self) -> &[File];

        pub fn incompatibilities(&self) -> &[File];

        pub fn messages(&self) -> &[Message];

        pub fn tags(&self) -> &[Tag];

        pub fn dirty_info(&self) -> &[PluginCleaningData];

        pub fn clean_info(&self) -> &[PluginCleaningData];

        pub fn locations(&self) -> &[Location];

        pub fn set_group(&mut self, group: String);

        pub fn unset_group(&mut self);

        pub fn set_load_after_files(&mut self, files: Vec<Box<File>>);

        pub fn set_requirements(&mut self, files: Vec<Box<File>>);

        pub fn set_incompatibilities(&mut self, files: Vec<Box<File>>);

        pub fn set_messages(&mut self, messages: Vec<Box<Message>>);

        pub fn set_tags(&mut self, tags: Vec<Box<Tag>>);

        pub fn set_dirty_info(&mut self, info: Vec<Box<PluginCleaningData>>);

        pub fn set_clean_info(&mut self, info: Vec<Box<PluginCleaningData>>);

        pub fn set_locations(&mut self, locations: Vec<Box<Location>>);

        pub fn merge_metadata(&mut self, plugin: &PluginMetadata);

        pub fn has_name_only(&self) -> bool;

        pub fn is_regex_plugin(&self) -> bool;

        pub fn name_matches(&self, other_name: &str) -> bool;

        pub fn as_yaml(&self) -> String;

        pub fn boxed_clone(&self) -> Box<PluginMetadata>;
    }

    extern "Rust" {
        type File;

        pub fn new_file(
            name: String,
            display_name: &str,
            condition: &str,
            detail: Vec<Box<MessageContent>>,
            constraint: &str,
        ) -> Result<Box<File>>;

        pub fn filename(&self) -> &Filename;

        pub fn display_name(&self) -> &str;

        pub fn detail(&self) -> &[MessageContent];

        pub fn condition(&self) -> &str;

        pub fn constraint(&self) -> &str;

        pub fn boxed_clone(&self) -> Box<File>;
    }

    extern "Rust" {
        type Filename;

        pub fn new_filename(name: String) -> Box<Filename>;

        pub fn as_str(&self) -> &str;

        pub fn boxed_clone(&self) -> Box<Filename>;

        pub fn eq(&self, other: &Filename) -> bool;

        pub fn ne(&self, other: &Filename) -> bool;

        pub fn lt(&self, other: &Filename) -> bool;

        pub fn le(&self, other: &Filename) -> bool;

        pub fn gt(&self, other: &Filename) -> bool;

        pub fn ge(&self, other: &Filename) -> bool;
    }

    extern "Rust" {
        type Tag;

        pub fn new_tag(
            name: String,
            suggestion: TagSuggestion,
            condition: &str,
        ) -> Result<Box<Tag>>;

        pub fn name(&self) -> &str;

        pub fn is_addition(&self) -> bool;

        pub fn condition(&self) -> &str;

        pub fn boxed_clone(&self) -> Box<Tag>;
    }

    extern "Rust" {
        type PluginCleaningData;

        pub fn new_plugin_cleaning_data(
            crc: u32,
            cleaning_utility: String,
            detail: Vec<Box<MessageContent>>,
            itm_count: u32,
            deleted_reference_count: u32,
            deleted_navmesh_count: u32,
            condition: String,
        ) -> Result<Box<PluginCleaningData>>;

        pub fn crc(&self) -> u32;

        pub fn itm_count(&self) -> u32;

        pub fn deleted_reference_count(&self) -> u32;

        pub fn deleted_navmesh_count(&self) -> u32;

        pub fn cleaning_utility(&self) -> &str;

        pub fn detail(&self) -> &[MessageContent];

        pub fn condition(&self) -> &str;

        pub fn boxed_clone(&self) -> Box<PluginCleaningData>;
    }

    extern "Rust" {
        type Location;

        pub fn new_location(url: String, name: &str) -> Box<Location>;

        pub fn url(&self) -> &str;

        pub fn name(&self) -> &str;

        pub fn boxed_clone(&self) -> Box<Location>;
    }
}
