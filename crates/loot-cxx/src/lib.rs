#![allow(unsafe_code, unreachable_pub)]

mod log;
mod wrappers;

use loot_rs::{
    contains, contains_ignore_ascii_case, default_masterlist_url, ends_with,
    ends_with_ignore_ascii_case, escape_markdown_ascii_punctuation, find_removed_plugin_names,
    from_windows_1252, get_preferred_ui_languages, is_dll_loaded, join, replace_all,
    set_up_translations, split, starts_with, starts_with_ignore_ascii_case, to_lowercase,
    to_uppercase, to_windows_1252, translate, translate_with_plural, trim_ascii_whitespace,
};

use log::{Callback, CallbackLogger, init_logger, set_log_level};
use wrappers::{
    backup::{
        create_automatic_load_order_backup, create_backup_zip, create_named_load_order_backup,
        find_load_order_backups,
    },
    create_dirty_edits_warning, describe_cycle, find_installed_games,
    game_id::{
        data_path, default_loot_folder_name, default_masterlist_repo_name, game_name,
        master_filename,
    },
    game_settings::{GameSettings, default_game_settings, new_game_settings},
    get_loot_game_path, get_tag_conflicts,
    groups_graph::{calculate_graph_layout, load_node_positions, save_node_positions},
    has_plugin_file_extension, init_loot_game_folder, is_installed, is_official_plugin,
    libloot::{
        Message, MessageContent, PluginCleaningData, Tag, Vertex, message_content_default_language,
        multilingual_message, new_message, new_message_content, new_plugin_cleaning_data, new_tag,
        new_vertex,
    },
    metadata_revision::{read_file_revision, update_file, update_file_with_data},
    os::{
        compare_filenames, find_xbox_gaming_root_paths, get_executable_directory,
        get_local_app_data, get_user_profile_path,
    },
    read_bash_tags_file, resolve_game_file_path,
    settings::{LootSettings, default_loot_settings, find_preferred_language},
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
    clippy::allow_attributes,
    clippy::multiple_unsafe_ops_per_block,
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
    struct MetadataRevision {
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

    #[derive(Copy, Clone, Debug, Default)]
    pub struct WindowPosition {
        pub top: i32,
        pub bottom: i32,
        pub left: i32,
        pub right: i32,
        pub maximised: bool,
    }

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
        pub fn game_name(game_id: GameId) -> &'static str;

        pub fn master_filename(game_id: GameId) -> &'static str;

        pub fn default_loot_folder_name(game_id: GameId) -> &'static str;

        pub fn default_masterlist_repo_name(game_id: GameId) -> &'static str;

        pub fn data_path(game_id: GameId, game_path: &str) -> String;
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

        pub fn create_dirty_edits_warning(
            cleaning_data: &PluginCleaningData,
            language: &str,
        ) -> Result<SourcedMessage>;
    }

    extern "Rust" {
        pub fn escape_markdown_ascii_punctuation(text: &str) -> String;

        pub fn describe_cycle(cycle: Vec<Box<Vertex>>) -> String;

        pub unsafe fn find_removed_plugin_names<'a>(
            plugin_names_before: &[&'a str],
            plugin_names_after: &[&str],
        ) -> Vec<&'a str>;

        pub fn read_bash_tags_file(data_path: &str, plugin_name: &str) -> Result<Vec<Tag>>;

        pub fn get_tag_conflicts(tags1: Vec<Box<Tag>>, tags2: Vec<Box<Tag>>) -> Vec<String>;

        pub fn has_plugin_file_extension(game_id: GameId, filename: &str) -> bool;

        pub fn resolve_game_file_path(
            game_id: GameId,
            external_data_paths: &[&str],
            data_path: &str,
            filename: &str,
        ) -> String;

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

        fn create_named_load_order_backup(
            load_order: &[&str],
            backups_directory: &str,
            backup_name: &str,
        ) -> Result<String>;

        fn create_automatic_load_order_backup(
            load_order: &[&str],
            backups_directory: &str,
        ) -> Result<String>;

        fn find_load_order_backups(backups_directory: &str) -> Result<Vec<LoadOrderBackup>>;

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

        fn set_up_translations(locale: &str) -> Result<()>;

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

    #[derive(Debug)]
    pub enum EdgeType {
        Hardcoded,
        MasterFlag,
        Master,
        MasterlistRequirement,
        UserRequirement,
        MasterlistLoadAfter,
        UserLoadAfter,
        MasterlistGroup,
        UserGroup,
        RecordOverlap,
        AssetOverlap,
        TieBreak,
        BlueprintMaster,
        /// A special value that indicates that there is no edge.
        None,
    }

    #[derive(Debug)]
    struct OptionalMessageContentRef {
        pointer: *const MessageContent,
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
        type Vertex;

        pub fn new_vertex(name: String, out_edge_type: EdgeType) -> Result<Box<Vertex>>;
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
}
