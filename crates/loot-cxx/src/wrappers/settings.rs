use std::path::Path;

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

pub fn find_preferred_language(
    preferred_ui_languages: &[&str],
    supported_languages: Vec<ffi::Language>,
) -> String {
    let supported_languages: Vec<_> = supported_languages
        .into_iter()
        .map(|l| loot_rs::Language {
            locale: l.locale,
            name: l.name,
        })
        .collect();
    loot_rs::find_preferred_language(preferred_ui_languages, &supported_languages)
        .unwrap_or_default()
}

#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct LootSettings(loot_rs::LootSettings);

pub fn default_loot_settings() -> Box<LootSettings> {
    Box::new(LootSettings(loot_rs::LootSettings::default()))
}

impl LootSettings {
    pub fn load(
        &mut self,
        file_path: &str,
        preferred_ui_languages: &[&str],
    ) -> Result<ffi::SettingsMigrationResult, loot_rs::Error> {
        self.0
            .load(Path::new(file_path), preferred_ui_languages)
            .map(|r| ffi::SettingsMigrationResult {
                masterlistMigrationFailed: r.masterlist_migration_failed,
                preludeMigrationFailed: r.prelude_migration_failed,
            })
    }

    pub fn save(&self, file_path: &str) -> Result<(), loot_rs::Error> {
        self.0.save(Path::new(file_path))
    }

    pub fn is_debug_logging_enabled(&self) -> bool {
        self.0.general_settings.enable_debug_logging
    }

    pub fn is_masterlist_update_before_sort_enabled(&self) -> bool {
        self.0.general_settings.update_masterlist_before_sort
    }

    pub fn is_loot_update_check_enabled(&self) -> bool {
        self.0.general_settings.enable_loot_update_check
    }

    pub fn is_no_sorting_changes_dialog_enabled(&self) -> bool {
        self.0.general_settings.use_no_sorting_changes_dialog
    }

    pub fn is_warn_on_case_sensitive_game_paths_enabled(&self) -> bool {
        self.0.general_settings.warn_on_case_sensitive_game_paths
    }

    pub fn default_game(&self) -> &str {
        &self.0.general_settings.default_game
    }

    pub fn last_game(&self) -> &str {
        self.0.last_game.as_deref().unwrap_or_default()
    }

    pub fn last_version(&self) -> &str {
        self.0.last_version.as_deref().unwrap_or_default()
    }

    pub fn language(&self) -> &str {
        &self.0.general_settings.language
    }

    pub fn theme(&self) -> &str {
        &self.0.general_settings.theme
    }

    pub fn prelude_source(&self) -> &str {
        &self.0.general_settings.prelude_source
    }

    pub fn main_window_position(&self) -> ffi::WindowPosition {
        self.0
            .main_window_position
            .map_or_default(ffi::WindowPosition::from)
    }

    pub fn groups_editor_window_position(&self) -> ffi::WindowPosition {
        self.0
            .groups_editor_window_position
            .map_or_default(ffi::WindowPosition::from)
    }

    pub fn compare_load_orders_window_position(&self) -> ffi::WindowPosition {
        self.0
            .compare_load_orders_window_position
            .map_or_default(ffi::WindowPosition::from)
    }

    pub fn general_settings(&self) -> ffi::GeneralSettings {
        ffi::GeneralSettings {
            enableDebugLogging: self.0.general_settings.enable_debug_logging,
            updateMasterlistBeforeSort: self.0.general_settings.update_masterlist_before_sort,
            enableLootUpdateCheck: self.0.general_settings.enable_loot_update_check,
            useNoSortingChangesDialog: self.0.general_settings.use_no_sorting_changes_dialog,
            warnOnCaseSensitiveGamePaths: self.0.general_settings.warn_on_case_sensitive_game_paths,
            defaultGame: self.0.general_settings.default_game.clone(),
            language: self.0.general_settings.language.clone(),
            preludeSource: self.0.general_settings.prelude_source.clone(),
            theme: self.0.general_settings.theme.clone(),
        }
    }

    #[expect(
        clippy::vec_box,
        reason = "Simplifies moving GameSettings objects out of the Vec"
    )]
    pub fn game_settings(&self) -> Vec<Box<crate::GameSettings>> {
        self.0
            .game_settings
            .iter()
            .map(|g| Box::new(crate::GameSettings::from(g.clone())))
            .collect()
    }

    pub fn filters(&self) -> ffi::FilterSettings {
        ffi::FilterSettings::from(self.0.filters)
    }

    pub fn languages(&self) -> Vec<ffi::Language> {
        self.0
            .languages
            .iter()
            .map(|l| ffi::Language {
                locale: l.locale.clone(),
                name: l.name.clone(),
            })
            .collect()
    }

    pub fn set_general_settings(&mut self, settings: ffi::GeneralSettings) {
        self.0.general_settings = loot_rs::GeneralSettings {
            enable_debug_logging: settings.enableDebugLogging,
            update_masterlist_before_sort: settings.updateMasterlistBeforeSort,
            enable_loot_update_check: settings.enableLootUpdateCheck,
            use_no_sorting_changes_dialog: settings.useNoSortingChangesDialog,
            warn_on_case_sensitive_game_paths: settings.warnOnCaseSensitiveGamePaths,
            default_game: settings.defaultGame,
            theme: settings.theme,
            language: settings.language,
            prelude_source: settings.preludeSource,
        }
    }

    pub fn set_last_game(&mut self, value: String) {
        self.0.last_game = Some(value);
    }

    pub fn set_last_version(&mut self, value: String) {
        self.0.last_version = Some(value);
    }

    pub fn set_main_window_position(&mut self, value: ffi::WindowPosition) {
        self.0.main_window_position = Some(loot_rs::WindowPosition::from(value));
    }

    pub fn set_groups_editor_window_position(&mut self, value: ffi::WindowPosition) {
        self.0.groups_editor_window_position = Some(loot_rs::WindowPosition::from(value));
    }

    pub fn set_compare_load_orders_window_position(&mut self, value: ffi::WindowPosition) {
        self.0.compare_load_orders_window_position = Some(loot_rs::WindowPosition::from(value));
    }

    #[expect(
        clippy::vec_box,
        reason = "Simplifies moving GameSettings objects out of the Vec"
    )]
    pub fn set_game_settings(&mut self, value: Vec<Box<crate::GameSettings>>) {
        self.0.game_settings = value.into_iter().map(loot_rs::GameSettings::from).collect();
    }

    pub fn set_filters(&mut self, filters: &ffi::FilterSettings) {
        self.0.filters = loot_rs::FilterSettings {
            hide_version_numbers: filters.hideVersionNumbers,
            hide_crcs: filters.hideCRCs,
            hide_bash_tags: filters.hideBashTags,
            hide_locations: filters.hideLocations,
            hide_notes: filters.hideNotes,
            hide_official_plugins_cleaning_messages: filters.hideOfficialPluginsCleaningMessages,
            hide_all_plugin_messages: filters.hideAllPluginMessages,
            hide_inactive_plugins: filters.hideInactivePlugins,
            hide_messageless_plugins: filters.hideMessagelessPlugins,
            hide_creation_club_plugins: filters.hideCreationClubPlugins,
            show_only_new_messages: filters.showOnlyNewMessages,
            show_only_empty_plugins: filters.showOnlyEmptyPlugins,
            show_only_plugins_with_load_after_metadata: filters
                .showOnlyPluginsWithLoadAfterMetadata,
            show_only_plugins_with_load_after_user_metadata: filters
                .showOnlyPluginsWithLoadAfterUserMetadata,
            show_only_plugins_without_load_order_metadata: filters
                .showOnlyPluginsWithoutLoadOrderMetadata,
        }
    }
}
