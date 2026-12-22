#![allow(unsafe_code, unreachable_pub)]
#![allow(
    clippy::unnecessary_box_returns,
    reason = "CXX requires many returns to be boxed"
)]

mod log;
mod wrappers;

use loot_rs::{
    compare_loot_version, contains_ignore_ascii_case, default_masterlist_url, ends_with,
    ends_with_ignore_ascii_case, escape_markdown_ascii_punctuation, get_loot_version,
    is_dll_loaded, join, replace_all, split, starts_with, starts_with_ignore_ascii_case, translate,
    translate_with_plural,
};

use log::{Callback, CallbackLogger, init_logger, set_log_level};
use wrappers::{
    game_id::{default_loot_folder_name, default_masterlist_repo_name, master_filename},
    game_settings::{GameSettings, default_game_settings, new_game_settings},
    get_loot_game_path,
    groups_graph::calculate_graph_layout,
    init_loot_game_folder, is_official_plugin,
    libloot::{
        File, Filename, Group, Location, Message, MessageContent, OptionalPluginMetadata,
        PluginCleaningData, PluginMetadata, Tag, group_default_name, libloot_revision,
        libloot_version, message_content_default_language, multilingual_message, new_file,
        new_filename, new_group, new_location, new_message, new_message_content,
        new_plugin_cleaning_data, new_plugin_metadata, new_tag,
    },
    metadata_revision::{read_file_revision, update_file, update_file_with_data},
    os::{compare_filenames, get_user_profile_path},
    read_recorded_messages, record_messages,
    state::{
        LootPaths, LootState, OptionalPluginItem, ProgressCallback, QueryContext, QueryHandle,
        QueryResultHandle, new_loot_paths, new_loot_state,
    },
};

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

    #[derive(Debug, PartialEq)]
    pub struct ParentedMessage {
        pub pluginName: String,
        pub text: String,
    }

    #[derive(PartialEq)]
    pub struct Language {
        pub locale: String,
        pub name: String,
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
        pub fn read_recorded_messages(file_path: &str) -> Result<Vec<ParentedMessage>>;

        pub fn record_messages(file_path: &str, messages: Vec<ParentedMessage>) -> Result<()>;
    }

    extern "Rust" {
        pub fn get_loot_version() -> &'static str;

        pub fn compare_loot_version(version: &str) -> Result<i8>;
    }

    extern "Rust" {
        pub fn is_dll_loaded(dll_filename: &str) -> bool;

        pub fn compare_filenames(lhs: &str, rhs: &str) -> i32;

        pub fn get_user_profile_path() -> String;
    }

    extern "Rust" {
        pub fn get_loot_game_path(loot_data_path: &str, game_loot_folder_name: &str) -> String;

        pub fn init_loot_game_folder(loot_data_path: &str, settings: &GameSettings) -> Result<()>;
    }

    extern "Rust" {
        pub fn escape_markdown_ascii_punctuation(text: &str) -> String;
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

        pub fn apply_sorted_load_order(&self, plugin_names: &[&str]) -> Result<()>;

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

        // String algorithms
        //////////////////////

        fn join(parts: &[&str], separator: &str) -> String;

        unsafe fn split<'a>(text: &'a str, split_on: &str) -> Vec<&'a str>;

        fn starts_with(text: &str, prefix: &str) -> bool;

        fn starts_with_ignore_ascii_case(text: &str, prefix: &str) -> bool;

        fn ends_with(text: &str, suffix: &str) -> bool;

        fn ends_with_ignore_ascii_case(text: &str, suffix: &str) -> bool;

        fn contains_ignore_ascii_case(text: &str, needle: &str) -> bool;

        fn replace_all(haystack: &str, needle: &str, replacement: &str) -> String;

        // Gettext
        ////////////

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

    extern "Rust" {
        fn libloot_version() -> String;
        fn libloot_revision() -> String;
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
