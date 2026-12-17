use std::path::{Path, PathBuf};

use crate::{
    ffi::{self, SourcedMessage},
    wrappers::libloot::{
        Group, OptionalPlugin, OptionalPluginMetadata, Plugin, PluginMetadata, TransparentWrapper,
    },
};

#[derive(Debug)]
#[repr(transparent)]
pub struct Game(loot_rs::Game);

pub fn new_game(
    settings: Box<crate::GameSettings>,
    loot_data_path: &str,
) -> Result<Box<Game>, loot_rs::Error> {
    let game = loot_rs::Game::new(settings.into(), PathBuf::from(loot_data_path))?;
    Ok(Box::new(Game(game)))
}

impl Game {
    pub fn settings_mut(&mut self) -> &mut crate::GameSettings {
        crate::GameSettings::wrap_mut_ref(self.0.settings_mut())
    }

    pub fn load_creation_club_plugins(&mut self) -> Result<(), loot_rs::Error> {
        self.0.load_creation_club_plugins()
    }

    pub fn is_creation_club_plugin(&self, plugin_name: String) -> bool {
        self.0.is_creation_club_plugin(plugin_name)
    }

    pub fn plugin(&self, plugin_name: &str) -> Box<OptionalPlugin> {
        Box::new(self.0.plugin(plugin_name).map(Plugin::from).into())
    }

    #[expect(
        clippy::vec_box,
        reason = "Plugin is an opaque type to C++ so needs to be held in a Box."
    )]
    pub fn plugins(&self) -> Vec<Box<Plugin>> {
        self.0
            .plugins()
            .into_iter()
            .map(Plugin::new)
            .map(Box::new)
            .collect()
    }

    pub fn check_install_validity(
        &self,
        plugin: &Plugin,
        metadata: &PluginMetadata,
        language: &str,
    ) -> Result<Vec<SourcedMessage>, loot_rs::Error> {
        self.0
            .check_install_validity(plugin.as_ref(), metadata.as_ref(), language)
            .map(|messages| messages.into_iter().map(Into::into).collect())
    }

    pub fn redate_plugins(&mut self) -> Result<(), loot_rs::Error> {
        self.0.redate_plugins()
    }

    pub fn create_load_order_backup(&self, name: &str) -> Result<(), loot_rs::Error> {
        self.0.create_load_order_backup(name)
    }

    pub fn find_load_order_backups(&self) -> Result<Vec<ffi::LoadOrderBackup>, loot_rs::Error> {
        self.0.find_load_order_backups().map(|backups| {
            backups
                .into_iter()
                .map(|backup| ffi::LoadOrderBackup {
                    path: backup.path.to_string_lossy().into_owned(),
                    name: backup.name,
                    unix_timestamp_ms: backup.unix_timestamp_ms,
                    auto_delete: backup.auto_delete,
                    load_order: backup.load_order,
                })
                .collect()
        })
    }

    pub fn load_all_installed_plugins(&mut self, headers_only: bool) -> Result<(), loot_rs::Error> {
        self.0.load_all_installed_plugins(headers_only)
    }

    pub fn are_plugins_fully_loaded(&self) -> bool {
        self.0.are_plugins_fully_loaded()
    }

    pub fn supports_light_plugins(&self) -> bool {
        self.0.supports_light_plugins()
    }

    pub fn supports_medium_plugins(&self) -> bool {
        self.0.supports_medium_plugins()
    }

    pub fn masterlist_path(&self) -> String {
        self.0.masterlist_path().to_string_lossy().into_owned()
    }

    pub fn userlist_path(&self) -> String {
        self.0.userlist_path().to_string_lossy().into_owned()
    }

    pub fn group_node_positions_path(&self) -> String {
        self.0
            .group_node_positions_path()
            .to_string_lossy()
            .into_owned()
    }

    pub fn active_plugins_file_path(&self) -> String {
        self.0
            .active_plugins_file_path()
            .to_string_lossy()
            .into_owned()
    }

    pub fn old_messages_path(&self) -> String {
        self.0.old_messages_path().to_string_lossy().into_owned()
    }

    pub fn load_order(&self) -> Vec<String> {
        self.0.load_order().into_iter().map(str::to_owned).collect()
    }

    pub fn set_load_order(&mut self, load_order: &[&str]) -> Result<(), loot_rs::Error> {
        self.0.set_load_order(load_order)
    }

    pub fn is_plugin_active(&self, plugin_name: &str) -> bool {
        self.0.is_plugin_active(plugin_name)
    }

    pub fn active_load_order_index(
        &self,
        plugin: &Plugin,
        load_order: &[&str],
    ) -> ffi::OptionalU32 {
        let index = self.0.active_load_order_index(plugin.as_ref(), load_order);
        ffi::OptionalU32 {
            isSome: index.is_some(),
            value: index.unwrap_or_default(),
        }
    }

    pub fn is_load_order_ambiguous(&self) -> Result<bool, loot_rs::Error> {
        self.0.is_load_order_ambiguous()
    }

    pub fn sort_plugins(&mut self) -> Result<Vec<String>, loot_rs::Error> {
        self.0.sort_plugins()
    }

    pub fn increment_sort_count(&mut self) {
        self.0.increment_sort_count();
    }

    pub fn decrement_sort_count(&mut self) {
        self.0.decrement_sort_count();
    }

    pub fn messages(
        &self,
        language: &str,
        warn_on_case_sensitive_paths: bool,
    ) -> Result<Vec<SourcedMessage>, loot_rs::Error> {
        self.0
            .messages(language, warn_on_case_sensitive_paths)
            .map(|messages| messages.into_iter().map(Into::into).collect())
    }

    pub fn append_message(&mut self, message: SourcedMessage) {
        self.0.append_message(message.into());
    }

    pub fn load_metadata(&mut self, prelude_path: &str) -> Result<(), loot_rs::Error> {
        self.0.load_metadata(Path::new(prelude_path))
    }

    pub fn check_for_recovered_groups(&mut self) {
        self.0.check_for_recovered_groups();
    }

    pub fn known_bash_tags(&self) -> Vec<String> {
        self.0.known_bash_tags()
    }

    #[expect(
        clippy::vec_box,
        reason = "Group is an opaque type to C++ so needs to be held in a Box."
    )]
    pub fn groups(&self) -> Vec<Box<Group>> {
        self.0
            .groups()
            .into_iter()
            .map(Group::from)
            .map(Box::new)
            .collect()
    }

    #[expect(
        clippy::vec_box,
        reason = "Group is an opaque type to C++ so needs to be held in a Box."
    )]
    pub fn masterlist_groups(&self) -> Vec<Box<Group>> {
        self.0
            .masterlist_groups()
            .into_iter()
            .map(Group::from)
            .map(Box::new)
            .collect()
    }

    #[expect(
        clippy::vec_box,
        reason = "Group is an opaque type to C++ so needs to be held in a Box."
    )]
    pub fn user_groups(&self) -> Vec<Box<Group>> {
        self.0
            .user_groups()
            .into_iter()
            .map(Group::from)
            .map(Box::new)
            .collect()
    }

    pub fn masterlist_metadata(
        &self,
        plugin_name: &str,
        evaluate_conditions: bool,
    ) -> Result<Box<OptionalPluginMetadata>, loot_rs::Error> {
        self.0
            .masterlist_metadata(plugin_name, evaluate_conditions)
            .map(|metadata| Box::new(metadata.map(PluginMetadata::from).into()))
    }

    pub fn user_metadata(
        &self,
        plugin_name: &str,
        evaluate_conditions: bool,
    ) -> Result<Box<OptionalPluginMetadata>, loot_rs::Error> {
        self.0
            .user_metadata(plugin_name, evaluate_conditions)
            .map(|metadata| Box::new(metadata.map(PluginMetadata::from).into()))
    }

    pub fn non_user_metadata(
        &self,
        plugin: &Plugin,
    ) -> Result<Box<OptionalPluginMetadata>, loot_rs::Error> {
        self.0
            .non_user_metadata(plugin.as_ref())
            .map(|metadata| Box::new(metadata.map(PluginMetadata::from).into()))
    }

    #[expect(
        clippy::vec_box,
        reason = "Group is an opaque type to C++ so needs to be held in a Box."
    )]
    pub fn set_user_groups(&mut self, groups: Vec<Box<Group>>) {
        self.0
            .set_user_groups(groups.into_iter().map(Into::into).collect());
    }

    pub fn add_user_metadata(&mut self, metadata: Box<PluginMetadata>) {
        self.0.add_user_metadata(metadata.into());
    }

    pub fn clear_user_metadata(&mut self, plugin_name: &str) {
        self.0.clear_user_metadata(plugin_name);
    }

    pub fn clear_all_user_metadata(&mut self) {
        self.0.clear_all_user_metadata();
    }

    pub fn save_user_metadata(&self) -> Result<(), loot_rs::Error> {
        self.0.save_user_metadata()
    }

    pub fn load_order_as_text_table(&self, load_order: &[&str]) -> String {
        self.0.load_order_as_text_table(load_order)
    }

    pub fn file_exists(&self, file: &str) -> bool {
        self.0.file_exists(file)
    }

    pub fn metadata_as_bbcode_yaml(&self, plugin_name: &str) -> Result<String, loot_rs::Error> {
        self.0.metadata_as_bbcode_yaml(plugin_name)
    }
}
