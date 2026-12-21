#![cfg_attr(
    test,
    allow(
        clippy::default_numeric_fallback,
        clippy::indexing_slicing,
        clippy::non_ascii_literal,
        clippy::string_slice,
        clippy::unwrap_used,
    )
)]

mod backups;
mod encoding;
mod game;
mod gettext;
mod groups_graph;
mod metadata_revision;
mod os;
mod plugin_item;
mod query;
mod settings;
mod sourced_message;
mod state;
mod str;
mod version;

pub use backups::{
    LoadOrderBackup, create_automatic_load_order_backup, create_backup_zip,
    create_named_load_order_backup, find_load_order_backups,
};
pub use encoding::{from_windows_1252, to_windows_1252};
pub use game::{
    Game, GameId, create_dirty_edits_warning, describe_cycle, find_installed_games,
    find_removed_plugin_names, get_loot_game_path, get_tag_conflicts, has_plugin_file_extension,
    init_loot_game_folder, is_installed, is_official_plugin, read_bash_tags_file,
    resolve_game_file_path,
};
pub use gettext::{set_up_translations, translate, translate_with_plural};
pub use groups_graph::{
    Edge, NamedNodePosition, NodePosition, NodeSize, calculate_graph_layout, load_node_positions,
    save_node_positions,
};
pub use metadata_revision::{MetadataRevision, update_file, update_file_with_data};
pub use os::{
    compare_filenames, find_xbox_gaming_root_paths, get_executable_directory, get_local_app_data,
    get_preferred_ui_languages, get_user_profile_path, is_dll_loaded,
};
pub use plugin_item::PluginItem;
pub use query::{Query, QueryResult};
pub use settings::{
    FilterSettings, GameSettings, GeneralSettings, HiddenMessage, Language, LootSettings,
    SettingsMigrationResult, WindowPosition, default_masterlist_url, find_preferred_language,
};
pub use sourced_message::{
    MessageSource, SourcedMessage, escape_markdown_ascii_punctuation, to_sourced_messages,
};
pub use state::{InstalledGame, LootPaths, LootState};
pub use str::{
    contains, contains_ignore_ascii_case, ends_with, ends_with_ignore_ascii_case, join,
    replace_all, split, starts_with, starts_with_ignore_ascii_case, to_lowercase, to_uppercase,
    trim_ascii_whitespace,
};
pub use version::{compare_loot_version, get_loot_version};

pub type Error = Box<dyn std::error::Error>;

pub mod libloot {
    pub mod metadata {
        pub use ::libloot::metadata::{
            File, Filename, Group, Location, Message, MessageContent, MessageType,
            PluginCleaningData, PluginMetadata, Tag, TagSuggestion, select_message_content,
        };
    }
    pub use ::libloot::{EdgeType, Plugin, Vertex, libloot_revision, libloot_version};
}

#[expect(
    clippy::as_conversions,
    reason = "A compile-time assertion ensures that this conversion will be lossless on all relevant target platforms"
)]
const fn to_usize(value: u32) -> usize {
    // Error at compile time if this conversion isn't lossless.
    const _: () = assert!(u32::BITS <= usize::BITS, "cannot fit a u32 into a usize!");
    value as usize
}

#[cfg(test)]
mod tests {
    macro_rules! assert_eq_empty_slice {
        ($type:ty, $cond:expr) => {{
            let empty: [$type; 0] = [];
            assert_eq!($cond, &empty);
        }};
    }

    pub(crate) use assert_eq_empty_slice;

    macro_rules! assert_ne_empty_slice {
        ($type:ty, $cond:expr) => {{
            let empty: [$type; 0] = [];
            assert_ne!($cond, &empty);
        }};
    }

    pub(crate) use assert_ne_empty_slice;
}
