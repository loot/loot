#![allow(unsafe_code, unreachable_pub)]

mod log;
mod wrappers;

use loot_rs::{
    contains, contains_ignore_ascii_case, ends_with, ends_with_ignore_ascii_case,
    from_windows_1252, join, replace_all, set_up_translations, split, starts_with,
    starts_with_ignore_ascii_case, to_lowercase, to_uppercase, to_windows_1252, translate,
    translate_with_plural, trim_ascii_whitespace,
};

use log::{Callback, CallbackLogger, init_logger, set_log_level};
use wrappers::{
    backup::{
        create_automatic_load_order_backup, create_backup_zip, create_named_load_order_backup,
        find_load_order_backups,
    },
    calculate_graph_layout,
    game_id::{
        data_path, default_loot_folder_name, default_masterlist_repo_name, game_name,
        master_filename,
    },
    metadata_revision::{read_file_revision, update_file, update_file_with_data},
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

#[allow(clippy::allow_attributes, clippy::multiple_unsafe_ops_per_block)]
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
}
