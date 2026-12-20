use crate::ffi;

impl From<loot_rs::WindowPosition> for ffi::WindowPosition {
    fn from(value: loot_rs::WindowPosition) -> Self {
        ffi::WindowPosition {
            top: value.top,
            bottom: value.bottom,
            left: value.left,
            right: value.right,
            maximised: value.maximised,
        }
    }
}

impl From<ffi::WindowPosition> for loot_rs::WindowPosition {
    fn from(value: ffi::WindowPosition) -> Self {
        loot_rs::WindowPosition {
            top: value.top,
            bottom: value.bottom,
            left: value.left,
            right: value.right,
            maximised: value.maximised,
        }
    }
}

impl From<loot_rs::FilterSettings> for ffi::FilterSettings {
    fn from(value: loot_rs::FilterSettings) -> Self {
        ffi::FilterSettings {
            hideVersionNumbers: value.hide_version_numbers,
            hideCRCs: value.hide_crcs,
            hideBashTags: value.hide_bash_tags,
            hideLocations: value.hide_locations,
            hideNotes: value.hide_notes,
            hideOfficialPluginsCleaningMessages: value.hide_official_plugins_cleaning_messages,
            hideAllPluginMessages: value.hide_all_plugin_messages,
            hideInactivePlugins: value.hide_inactive_plugins,
            hideMessagelessPlugins: value.hide_messageless_plugins,
            hideCreationClubPlugins: value.hide_creation_club_plugins,
            showOnlyNewMessages: value.show_only_new_messages,
            showOnlyEmptyPlugins: value.show_only_empty_plugins,
            showOnlyPluginsWithLoadAfterMetadata: value.show_only_plugins_with_load_after_metadata,
            showOnlyPluginsWithLoadAfterUserMetadata: value
                .show_only_plugins_with_load_after_user_metadata,
            showOnlyPluginsWithoutLoadOrderMetadata: value
                .show_only_plugins_without_load_order_metadata,
        }
    }
}
