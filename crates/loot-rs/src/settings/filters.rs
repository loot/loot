#[expect(clippy::struct_excessive_bools, reason = "This isn't a state machine")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterSettings {
    pub hide_version_numbers: bool,
    pub hide_crcs: bool,
    pub hide_bash_tags: bool,
    pub hide_locations: bool,
    pub hide_notes: bool,
    pub hide_official_plugins_cleaning_messages: bool,
    pub hide_all_plugin_messages: bool,
    pub hide_inactive_plugins: bool,
    pub hide_messageless_plugins: bool,
    pub hide_creation_club_plugins: bool,
    pub show_only_new_messages: bool,
    pub show_only_empty_plugins: bool,
    pub show_only_plugins_with_load_after_metadata: bool,
    pub show_only_plugins_with_load_after_user_metadata: bool,
    pub show_only_plugins_without_load_order_metadata: bool,
}

impl std::default::Default for FilterSettings {
    fn default() -> Self {
        Self {
            hide_version_numbers: false,
            hide_crcs: false,
            // TODO: These two being true is a little surprising, probably best to set them in LootSettings::default(), not here.
            hide_bash_tags: true,
            hide_locations: true,
            hide_notes: false,
            hide_official_plugins_cleaning_messages: false,
            hide_all_plugin_messages: false,
            hide_inactive_plugins: false,
            hide_messageless_plugins: false,
            hide_creation_club_plugins: false,
            show_only_new_messages: false,
            show_only_empty_plugins: false,
            show_only_plugins_with_load_after_metadata: false,
            show_only_plugins_with_load_after_user_metadata: false,
            show_only_plugins_without_load_order_metadata: false,
        }
    }
}

impl FilterSettings {
    pub(super) fn load(&mut self, table: &toml::Table) {
        set_filter_value(&mut self.hide_version_numbers, table, "hideVersionNumbers");
        set_filter_value(&mut self.hide_crcs, table, "hideCRCs");
        set_filter_value(&mut self.hide_bash_tags, table, "hideBashTags");
        set_filter_value(&mut self.hide_locations, table, "hideLocations");
        set_filter_value(&mut self.hide_notes, table, "hideNotes");
        set_filter_value(
            &mut self.hide_all_plugin_messages,
            table,
            "hideAllPluginMessages",
        );
        set_filter_value(
            &mut self.hide_official_plugins_cleaning_messages,
            table,
            "hideOfficialPluginsCleaningMessages",
        );
        set_filter_value(
            &mut self.hide_inactive_plugins,
            table,
            "hideInactivePlugins",
        );
        set_filter_value(
            &mut self.hide_messageless_plugins,
            table,
            "hideMessagelessPlugins",
        );
        set_filter_value(
            &mut self.hide_creation_club_plugins,
            table,
            "hideCreationClubPlugins",
        );
        set_filter_value(
            &mut self.show_only_new_messages,
            table,
            "showOnlyNewMessages",
        );
        set_filter_value(
            &mut self.show_only_empty_plugins,
            table,
            "showOnlyEmptyPlugins",
        );
        set_filter_value(
            &mut self.show_only_plugins_with_load_after_metadata,
            table,
            "showOnlyPluginsWithLoadAfterMetadata",
        );
        set_filter_value(
            &mut self.show_only_plugins_with_load_after_user_metadata,
            table,
            "showOnlyPluginsWithLoadAfterUserMetadata",
        );
        set_filter_value(
            &mut self.show_only_plugins_without_load_order_metadata,
            table,
            "showOnlyPluginsWithoutLoadOrderMetadata",
        );
    }

    pub(super) fn as_toml_table(&self) -> toml::Table {
        let mut table = toml::Table::new();
        table.insert(
            "hideVersionNumbers".into(),
            self.hide_version_numbers.into(),
        );
        table.insert("hideCRCs".into(), self.hide_crcs.into());
        table.insert("hideBashTags".into(), self.hide_bash_tags.into());
        table.insert("hideLocations".into(), self.hide_locations.into());
        table.insert("hideNotes".into(), self.hide_notes.into());
        table.insert(
            "hideAllPluginMessages".into(),
            self.hide_all_plugin_messages.into(),
        );
        table.insert(
            "hideOfficialPluginsCleaningMessages".into(),
            self.hide_official_plugins_cleaning_messages.into(),
        );
        table.insert(
            "hideInactivePlugins".into(),
            self.hide_inactive_plugins.into(),
        );
        table.insert(
            "hideMessagelessPlugins".into(),
            self.hide_messageless_plugins.into(),
        );
        table.insert(
            "hideCreationClubPlugins".into(),
            self.hide_creation_club_plugins.into(),
        );
        table.insert(
            "showOnlyNewMessages".into(),
            self.show_only_new_messages.into(),
        );
        table.insert(
            "showOnlyEmptyPlugins".into(),
            self.show_only_empty_plugins.into(),
        );
        table.insert(
            "showOnlyPluginsWithLoadAfterMetadata".into(),
            self.show_only_plugins_with_load_after_metadata.into(),
        );
        table.insert(
            "showOnlyPluginsWithLoadAfterUserMetadata".into(),
            self.show_only_plugins_with_load_after_user_metadata.into(),
        );
        table.insert(
            "showOnlyPluginsWithoutLoadOrderMetadata".into(),
            self.show_only_plugins_without_load_order_metadata.into(),
        );

        table
    }
}

fn set_filter_value(filter: &mut bool, filters_table: &toml::Table, key: &str) {
    *filter = filters_table
        .get(key)
        .and_then(toml::Value::as_bool)
        .unwrap_or(*filter);
}

#[cfg(test)]
mod tests {
    use super::*;
    mod load {
        use toml::toml;

        use super::*;

        #[test]
        fn should_update_filters_from_toml() {
            let table = toml! {
                hideVersionNumbers = true
                hideCRCs = true
                hideBashTags = false
                hideLocations = false
                hideNotes = true
                hideOfficialPluginsCleaningMessages = true
                hideAllPluginMessages = true
                hideInactivePlugins = true
                hideMessagelessPlugins = true
                hideCreationClubPlugins = true
                showOnlyNewMessages = true
                showOnlyEmptyPlugins = true
                showOnlyPluginsWithLoadAfterMetadata = true
                showOnlyPluginsWithLoadAfterUserMetadata = true
                showOnlyPluginsWithoutLoadOrderMetadata = true
            };

            let mut filters = FilterSettings::default();
            filters.load(&table);

            assert!(filters.hide_version_numbers);
            assert!(filters.hide_crcs);
            assert!(!filters.hide_bash_tags);
            assert!(!filters.hide_locations);
            assert!(filters.hide_notes);
            assert!(filters.hide_all_plugin_messages);
            assert!(filters.hide_official_plugins_cleaning_messages);
            assert!(filters.hide_inactive_plugins);
            assert!(filters.hide_messageless_plugins);
            assert!(filters.hide_creation_club_plugins);
            assert!(filters.show_only_new_messages);
            assert!(filters.show_only_empty_plugins);
            assert!(filters.show_only_plugins_with_load_after_metadata);
            assert!(filters.show_only_plugins_with_load_after_user_metadata);
            assert!(filters.show_only_plugins_without_load_order_metadata);
        }

        #[test]
        fn should_update_only_filters_present_in_the_toml() {
            let mut filters = FilterSettings {
                hide_bash_tags: true,
                hide_crcs: false,
                ..FilterSettings::default()
            };

            let table = toml! {
                hideCRCs = true
            };
            filters.load(&table);

            assert!(filters.hide_bash_tags);
            assert!(filters.hide_crcs);
            assert!(!filters.hide_version_numbers);
        }
    }
}
