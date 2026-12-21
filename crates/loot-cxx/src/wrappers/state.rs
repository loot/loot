use std::path::{Path, PathBuf};

use crate::ffi;
use crate::ffi::SourcedMessage;
use crate::wrappers::game_settings::GameSettings;
use crate::wrappers::libloot::{Group, OptionalPluginMetadata, PluginMetadata};

#[derive(Debug)]
pub struct LootPaths(loot_rs::LootPaths);

pub fn new_loot_paths(app_path: &str, data_path: &str) -> Result<Box<LootPaths>, loot_rs::Error> {
    let app_path = (!app_path.is_empty()).then(|| PathBuf::from(app_path));
    let data_path = (!data_path.is_empty()).then(|| PathBuf::from(data_path));
    loot_rs::LootPaths::new(app_path, data_path).map(|p| Box::new(LootPaths(p)))
}

impl LootPaths {
    pub fn log_path(&self) -> String {
        self.0.log_path().to_string_lossy().into_owned()
    }
}

#[repr(C)]
pub struct QueryContext {
    _data: (),
    _marker: core::marker::PhantomData<*mut u8>,
}

#[repr(C)]
pub struct ProgressCallback {
    _data: (),
    _marker: core::marker::PhantomData<unsafe extern "C" fn(*const i8, usize, *mut QueryContext)>,
}

type CallbackFn = unsafe extern "C" fn(*const i8, usize, *mut QueryContext);

#[derive(Debug)]
pub struct LootState(loot_rs::LootState);

#[expect(
    clippy::boxed_local,
    reason = "The new() method intentionally takes ownership of the LootPaths object"
)]
pub fn new_loot_state(paths: Box<LootPaths>) -> Box<LootState> {
    Box::new(LootState(loot_rs::LootState::new(paths.0)))
}

impl LootState {
    pub fn init(
        &mut self,
        cmd_line_game: &str,
        cmd_line_game_path: &str,
        auto_sort: bool,
    ) -> Result<(), loot_rs::Error> {
        self.0.init(
            (!cmd_line_game.is_empty()).then_some(cmd_line_game),
            (!cmd_line_game_path.is_empty()).then_some(Path::new(cmd_line_game_path)),
            auto_sort,
        )
    }

    pub fn is_first_run(&self) -> bool {
        self.0.is_first_run()
    }

    pub fn init_messages(&self) -> Vec<SourcedMessage> {
        self.0
            .init_messages()
            .iter()
            .cloned()
            .map(Into::into)
            .collect()
    }

    pub fn get_installed_games(&self) -> Vec<ffi::InstalledGame> {
        self.0
            .get_installed_games()
            .into_iter()
            .map(|game| ffi::InstalledGame {
                name: game.name,
                folder_name: game.folder_name,
            })
            .collect()
    }

    pub fn has_unapplied_changes(&self) -> bool {
        self.0.has_unapplied_changes()
    }

    pub fn increment_unapplied_change_count(&self) {
        self.0.increment_unapplied_change_count();
    }

    pub fn decrement_unapplied_change_count(&self) {
        self.0.decrement_unapplied_change_count();
    }

    pub fn create_loot_data_backup(&self) -> Result<String, loot_rs::Error> {
        self.0
            .create_loot_data_backup()
            .map(|path| path.map_or_default(|p| p.to_string_lossy().into_owned()))
    }

    pub fn get_current_language_locale(&self) -> String {
        self.0.get_current_language_locale().to_owned()
    }

    pub fn get_theme(&self) -> String {
        self.0.get_theme().to_owned()
    }

    pub fn get_prelude_source(&self) -> String {
        self.0.get_prelude_source().to_owned()
    }

    pub fn is_auto_sort_enabled(&self) -> bool {
        self.0.is_auto_sort_enabled()
    }

    pub fn is_masterlist_update_before_sort_enabled(&self) -> bool {
        self.0.is_masterlist_update_before_sort_enabled()
    }

    pub fn is_loot_update_check_enabled(&self) -> bool {
        self.0.is_loot_update_check_enabled()
    }

    pub fn is_no_sorting_changes_dialog_enabled(&self) -> bool {
        self.0.is_no_sorting_changes_dialog_enabled()
    }

    pub fn get_filters(&self) -> ffi::FilterSettings {
        self.0.get_filters().into()
    }

    pub fn has_current_game(&self) -> Result<bool, loot_rs::Error> {
        self.0.has_current_game()
    }

    pub fn current_game_id(&self) -> Result<ffi::GameId, loot_rs::Error> {
        self.0.current_game_id().map(Into::into)
    }

    pub fn current_game_name(&self) -> Result<String, loot_rs::Error> {
        self.0.current_game_name()
    }

    pub fn current_game_folder_name(&self) -> Result<String, loot_rs::Error> {
        self.0.current_game_folder_name()
    }

    pub fn does_current_game_support_light_plugins(&self) -> Result<bool, loot_rs::Error> {
        self.0.does_current_game_support_light_plugins()
    }

    pub fn does_current_game_support_medium_plugins(&self) -> Result<bool, loot_rs::Error> {
        self.0.does_current_game_support_medium_plugins()
    }

    pub fn current_game_load_order(&self) -> Result<Vec<String>, loot_rs::Error> {
        self.0.current_game_load_order()
    }

    pub fn current_game_given_load_order_as_text_table(&self) -> Result<String, loot_rs::Error> {
        self.0
            .current_game_load_order_as_text_table(&self.current_game_load_order()?)
    }

    pub fn current_game_load_order_as_text_table(
        &self,
        plugin_names: &[&str],
    ) -> Result<String, loot_rs::Error> {
        self.0.current_game_load_order_as_text_table(plugin_names)
    }

    pub fn is_current_game_load_order_ambiguous(&self) -> Result<bool, loot_rs::Error> {
        self.0.is_current_game_load_order_ambiguous()
    }

    pub fn current_game_plugin_count(&self) -> Result<usize, loot_rs::Error> {
        self.0.current_game_plugin_count()
    }

    pub fn current_game_file_exists(&self, file: &str) -> Result<bool, loot_rs::Error> {
        self.0.current_game_file_exists(file)
    }

    pub fn current_game_masterlist_source(&self) -> Result<String, loot_rs::Error> {
        self.0.current_game_masterlist_source()
    }

    pub fn current_game_masterlist_path(&self) -> Result<String, loot_rs::Error> {
        self.0
            .current_game_masterlist_path()
            .map(|p| p.to_string_lossy().into_owned())
    }

    pub fn current_game_old_messages_path(&self) -> Result<String, loot_rs::Error> {
        self.0
            .current_game_old_messages_path()
            .map(|p| p.to_string_lossy().into_owned())
    }

    pub fn current_game_active_plugins_file_path(&self) -> Result<String, loot_rs::Error> {
        self.0
            .current_game_active_plugins_file_path()
            .map(|p| p.to_string_lossy().into_owned())
    }

    pub fn find_current_game_load_order_backups(
        &self,
    ) -> Result<Vec<ffi::LoadOrderBackup>, loot_rs::Error> {
        self.0
            .find_current_game_load_order_backups()
            .map(|backups| {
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

    pub fn set_current_game_load_order(&self, load_order: &[&str]) -> Result<(), loot_rs::Error> {
        self.0.set_current_game_load_order(load_order)
    }

    pub fn back_up_current_load_order(&self, name: &str) -> Result<(), loot_rs::Error> {
        self.0.back_up_current_load_order(name)
    }

    pub fn redate_current_game_plugins(&self) -> Result<(), loot_rs::Error> {
        self.0.redate_current_game_plugins()
    }

    pub fn create_masterlist_revision_summary(
        &self,
    ) -> Result<ffi::MetadataRevision, loot_rs::Error> {
        self.0
            .create_masterlist_revision_summary()
            .map(|revision| ffi::MetadataRevision {
                id: revision.id,
                date: revision.date,
            })
    }

    pub fn metadata_as_bbcode_yaml(&self, plugin_name: &str) -> Result<String, loot_rs::Error> {
        self.0.metadata_as_bbcode_yaml(plugin_name)
    }

    pub fn current_game_known_bash_tags(&self) -> Result<Vec<String>, loot_rs::Error> {
        self.0.current_game_known_bash_tags()
    }

    pub fn update_last_game(&mut self) -> Result<(), loot_rs::Error> {
        self.0.update_last_game()
    }

    pub fn update_last_version(&mut self) {
        self.0.update_last_version();
    }

    pub fn save_settings(&self) -> Result<(), loot_rs::Error> {
        self.0.save_settings()
    }

    pub fn loot_data_path(&self) -> String {
        self.0.loot_data_path().to_string_lossy().into_owned()
    }

    pub fn themes_path(&self) -> String {
        self.0.themes_path().to_string_lossy().into_owned()
    }

    pub fn prelude_path(&self) -> String {
        self.0.prelude_path().to_string_lossy().into_owned()
    }

    pub fn readme_path(&self) -> String {
        self.0.readme_path().to_string_lossy().into_owned()
    }

    pub fn get_main_window_position(&self) -> ffi::OptionalWindowPosition {
        optional_window_position(self.0.get_main_window_position())
    }

    pub fn get_groups_editor_window_position(&self) -> ffi::OptionalWindowPosition {
        optional_window_position(self.0.get_groups_editor_window_position())
    }

    pub fn get_compare_load_orders_window_position(&self) -> ffi::OptionalWindowPosition {
        optional_window_position(self.0.get_compare_load_orders_window_position())
    }

    pub fn get_general_settings(&self) -> ffi::GeneralSettings {
        general_settings(self.0.get_general_settings())
    }

    #[expect(
        clippy::vec_box,
        reason = "GameSettings is an opaque type to C++ so needs to be held in a Box."
    )]
    pub fn get_game_settings(&self) -> Vec<Box<GameSettings>> {
        self.0
            .get_game_settings()
            .iter()
            .cloned()
            .map(GameSettings::from)
            .map(Box::new)
            .collect()
    }

    pub fn get_languages(&self) -> Vec<ffi::Language> {
        self.0
            .get_languages()
            .iter()
            .map(|language| ffi::Language {
                locale: language.locale.clone(),
                name: language.name.clone(),
            })
            .collect()
    }

    pub fn store_main_window_position(&mut self, position: ffi::WindowPosition) {
        self.0.store_main_window_position(position.into());
    }

    pub fn store_groups_editor_window_position(&mut self, position: ffi::WindowPosition) {
        self.0.store_groups_editor_window_position(position.into());
    }

    pub fn store_compare_load_orders_window_position(&mut self, position: ffi::WindowPosition) {
        self.0
            .store_compare_load_orders_window_position(position.into());
    }

    pub fn store_filters(&mut self, filters: ffi::FilterSettings) {
        self.0.store_filters(loot_rs::FilterSettings {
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
        });
    }

    pub fn record_current_game_hidden_messages(&mut self) -> Result<(), loot_rs::Error> {
        self.0.record_current_game_hidden_messages()
    }

    #[expect(
        clippy::vec_box,
        reason = "GameSettings is an opaque type to C++ so needs to be held in a Box."
    )]
    pub fn record_settings(
        &mut self,
        general_settings: ffi::GeneralSettings,
        game_settings: Vec<Box<GameSettings>>,
    ) -> Result<(), loot_rs::Error> {
        let game_settings = game_settings.into_iter().map(Into::into).collect();
        self.0
            .record_settings(to_general_settings(general_settings), game_settings)
    }

    pub fn current_game_hidden_messages(&self) -> Result<Vec<ffi::HiddenMessage>, loot_rs::Error> {
        self.0
            .current_game_hidden_messages()
            .map(|messages| messages.into_iter().map(ffi::HiddenMessage::from).collect())
    }

    pub fn plugin_has_hidden_messages(&self, plugin_name: &str) -> Result<bool, loot_rs::Error> {
        self.0.plugin_has_hidden_messages(plugin_name)
    }

    pub fn has_hidden_general_messages(&self) -> Result<bool, loot_rs::Error> {
        self.0.has_hidden_general_messages()
    }

    pub fn set_current_game_hidden_messages(
        &self,
        hidden_messages: Vec<ffi::HiddenMessage>,
    ) -> Result<(), loot_rs::Error> {
        self.0.set_current_game_hidden_messages(
            hidden_messages
                .into_iter()
                .map(loot_rs::HiddenMessage::from)
                .collect(),
        )
    }

    pub fn hide_current_game_message(
        &self,
        plugin_name: &str,
        message_text: &str,
    ) -> Result<(), loot_rs::Error> {
        self.0.hide_current_game_message(plugin_name, message_text)
    }

    pub fn current_game_general_messages(&self) -> Result<Vec<SourcedMessage>, loot_rs::Error> {
        self.0
            .current_game_general_messages()
            .map(|messages| messages.into_iter().map(Into::into).collect())
    }

    #[expect(
        clippy::vec_box,
        reason = "Group is an opaque type to C++ so needs to be held in a Box."
    )]
    pub fn current_game_masterlist_groups(&self) -> Result<Vec<Box<Group>>, loot_rs::Error> {
        self.0
            .current_game_masterlist_groups()
            .map(|groups| groups.into_iter().map(Group::from).map(Box::new).collect())
    }

    #[expect(
        clippy::vec_box,
        reason = "Group is an opaque type to C++ so needs to be held in a Box."
    )]
    pub fn current_game_user_groups(&self) -> Result<Vec<Box<Group>>, loot_rs::Error> {
        self.0
            .current_game_user_groups()
            .map(|groups| groups.into_iter().map(Group::from).map(Box::new).collect())
    }

    pub fn current_game_group_names(&self) -> Result<Vec<String>, loot_rs::Error> {
        self.0.current_game_group_names()
    }

    pub fn load_current_game_metadata(&self) -> Result<(), loot_rs::Error> {
        self.0.load_current_game_metadata()
    }

    pub fn check_for_current_game_recovered_groups(&self) -> Result<(), loot_rs::Error> {
        self.0.check_for_current_game_recovered_groups()
    }

    pub fn append_current_game_message(
        &self,
        message: SourcedMessage,
    ) -> Result<(), loot_rs::Error> {
        self.0.append_current_game_message(message.into())
    }

    #[expect(
        clippy::vec_box,
        reason = "Group is an opaque type to C++ so needs to be held in a Box."
    )]
    pub fn set_current_game_user_groups(
        &self,
        groups: Vec<Box<Group>>,
    ) -> Result<(), loot_rs::Error> {
        self.0
            .set_current_game_user_groups(groups.into_iter().map(Into::into).collect())
    }

    pub fn add_current_game_user_metadata(
        &self,
        metadata: Box<PluginMetadata>,
    ) -> Result<(), loot_rs::Error> {
        self.0.add_current_game_user_metadata(metadata.into())
    }

    pub fn apply_current_game_user_metadata(
        &self,
        metadata: Box<PluginMetadata>,
    ) -> Result<(), loot_rs::Error> {
        self.0.apply_current_game_user_metadata(metadata.into())
    }

    pub fn current_game_user_metadata(
        &self,
        plugin_name: &str,
    ) -> Result<Box<OptionalPluginMetadata>, loot_rs::Error> {
        self.0
            .current_game_user_metadata(plugin_name)
            .map(|metadata| {
                Box::new(OptionalPluginMetadata::from(
                    metadata.map(PluginMetadata::from),
                ))
            })
    }

    pub fn current_game_non_user_metadata(
        &self,
        plugin_name: &str,
    ) -> Result<Box<OptionalPluginMetadata>, loot_rs::Error> {
        self.0
            .current_game_non_user_metadata(plugin_name)
            .map(|metadata| {
                Box::new(OptionalPluginMetadata::from(
                    metadata.map(PluginMetadata::from),
                ))
            })
    }

    pub fn clear_current_game_user_metadata(
        &self,
        plugin_name: &str,
    ) -> Result<Box<OptionalPluginItem>, loot_rs::Error> {
        self.0
            .clear_current_game_user_metadata(plugin_name)
            .map(|item| Box::new(OptionalPluginItem(item.map(Into::into))))
    }

    pub fn clear_all_current_game_user_metadata(
        &self,
    ) -> Result<Vec<ffi::PluginItem>, loot_rs::Error> {
        self.0
            .clear_all_current_game_user_metadata()
            .map(|items| items.into_iter().map(Into::into).collect())
    }

    pub fn save_current_game_user_metadata(&self) -> Result<(), loot_rs::Error> {
        self.0.save_current_game_user_metadata()
    }

    pub fn load_group_node_positions(&self) -> Result<Vec<ffi::NamedNodePosition>, loot_rs::Error> {
        self.0.load_group_node_positions().map(|positions| {
            positions
                .into_iter()
                .map(|p| ffi::NamedNodePosition {
                    group_name: p.group_name,
                    x: p.x,
                    y: p.y,
                })
                .collect()
        })
    }

    pub fn save_group_node_positions(
        &self,
        positions: Vec<ffi::NamedNodePosition>,
    ) -> Result<(), loot_rs::Error> {
        let positions = positions
            .into_iter()
            .map(|p| loot_rs::NamedNodePosition {
                group_name: p.group_name,
                x: p.x,
                y: p.y,
            })
            .collect::<Vec<_>>();
        self.0.save_group_node_positions(&positions)
    }

    pub fn cancel_sort(&self) -> Result<Vec<ffi::LoadOrderPlugin>, loot_rs::Error> {
        self.0.cancel_sort().map(|plugins| {
            plugins
                .into_iter()
                .map(|(name, index)| ffi::LoadOrderPlugin {
                    name,
                    hasLoadOrderIndex: index.is_some(),
                    loadOrderIndex: index.unwrap_or_default(),
                })
                .collect()
        })
    }

    pub fn apply_sorted_load_order(&self, plugin_names: &[String]) -> Result<(), loot_rs::Error> {
        self.0.apply_sorted_load_order(plugin_names)
    }

    pub fn create_plugin_item(
        &self,
        plugin_name: &str,
        load_order: &[String],
    ) -> Result<Box<OptionalPluginItem>, loot_rs::Error> {
        self.0
            .create_plugin_item(plugin_name, load_order)
            .map(|item| Box::new(OptionalPluginItem(item.map(Into::into))))
    }

    pub fn create_plugin_items(&self) -> Result<Vec<ffi::PluginItem>, loot_rs::Error> {
        self.0
            .create_plugin_items()
            .map(|items| items.into_iter().map(Into::into).collect())
    }

    // SAFETY: callback must be a valid function pointer that takes a const char * (a pointer to a character sequence), a usize (the string's length, not including a null terminator) and a context pointer. The given context pointer must be valid to pass to the given callback.
    pub unsafe fn create_change_game_query(
        &self,
        game_folder_name: &str,
        callback: *mut ProgressCallback,
        context: *mut QueryContext,
    ) -> Result<Box<QueryHandle>, loot_rs::Error> {
        self.0
            .create_change_game_query(
                game_folder_name,
                Box::new(move |message| {
                    // SAFETY: Relies on the caller passing a valid callback function pointer.
                    let callback: CallbackFn = unsafe {
                        std::mem::transmute::<*mut ProgressCallback, CallbackFn>(callback)
                    };

                    // SAFETY: Relies on the caller passing a valid callback function pointer, and a valid context pointer.
                    unsafe { callback(message.as_ptr().cast(), message.len(), context) }
                }),
            )
            .map(|query| Box::new(QueryHandle(query)))
    }

    // SAFETY: callback must be a valid function pointer that takes a const char * (a pointer to a character sequence), a usize (the string's length, not including a null terminator) and a context pointer. The given context pointer must be valid to pass to the given callback.
    pub unsafe fn create_get_game_data_query(
        &self,
        callback: *mut ProgressCallback,
        context: *mut QueryContext,
    ) -> Box<QueryHandle> {
        let query = self.0.create_get_game_data_query(Box::new(move |message| {
            // SAFETY: Relies on the caller passing a valid callback function pointer.
            let callback: CallbackFn =
                unsafe { std::mem::transmute::<*mut ProgressCallback, CallbackFn>(callback) };

            // SAFETY: Relies on the caller passing a valid callback function pointer, and a valid context pointer.
            unsafe { callback(message.as_ptr().cast(), message.len(), context) }
        }));
        Box::new(QueryHandle(query))
    }

    pub fn create_get_overlapping_plugins_query(&self, plugin_name: &str) -> Box<QueryHandle> {
        Box::new(QueryHandle(
            self.0.create_get_overlapping_plugins_query(plugin_name),
        ))
    }

    // SAFETY: callback must be a valid function pointer that takes a const char * (a pointer to a character sequence), a usize (the string's length, not including a null terminator) and a context pointer. The given context pointer must be valid to pass to the given callback.
    pub unsafe fn create_sort_plugins_query(
        &self,
        callback: *mut ProgressCallback,
        context: *mut QueryContext,
    ) -> Box<QueryHandle> {
        let query = self.0.create_sort_plugins_query(Box::new(move |message| {
            // SAFETY: Relies on the caller passing a valid callback function pointer.
            let callback: CallbackFn =
                unsafe { std::mem::transmute::<*mut ProgressCallback, CallbackFn>(callback) };

            // SAFETY: Relies on the caller passing a valid callback function pointer, and a valid context pointer.
            unsafe { callback(message.as_ptr().cast(), message.len(), context) }
        }));
        Box::new(QueryHandle(query))
    }
}

pub struct QueryHandle(Box<dyn loot_rs::Query>);

impl QueryHandle {
    pub fn execute_logic(&mut self) -> Box<QueryResultHandle> {
        Box::new(QueryResultHandle(Some(self.0.execute_logic())))
    }
}

pub struct QueryResultHandle(Option<loot_rs::QueryResult>);

impl QueryResultHandle {
    pub fn kind(&self) -> ffi::QueryResultKind {
        match self.0.as_ref() {
            Some(loot_rs::QueryResult::PluginItems(_)) => ffi::QueryResultKind::pluginItems,
            Some(loot_rs::QueryResult::GetOverlappingPluginsResult(_)) => {
                ffi::QueryResultKind::overlappingPlugins
            }
            Some(loot_rs::QueryResult::Err(_)) => ffi::QueryResultKind::error,
            None => ffi::QueryResultKind::consumed,
        }
    }

    pub fn is_error(&self) -> bool {
        matches!(self.0.as_ref(), Some(loot_rs::QueryResult::Err(_)))
    }

    pub fn error_message(&self) -> Result<String, loot_rs::Error> {
        match self.0.as_ref() {
            Some(loot_rs::QueryResult::Err(error)) => Ok(error.clone()),
            Some(
                loot_rs::QueryResult::PluginItems(_)
                | loot_rs::QueryResult::GetOverlappingPluginsResult(_),
            ) => Err("query result is not an error".into()),
            None => Err("query result was already taken".into()),
        }
    }

    pub fn take_plugin_items(&mut self) -> Result<Vec<ffi::PluginItem>, loot_rs::Error> {
        match self.0.as_ref() {
            Some(loot_rs::QueryResult::PluginItems(_)) => {}
            Some(loot_rs::QueryResult::Err(error)) => return Err(error.clone().into()),
            Some(loot_rs::QueryResult::GetOverlappingPluginsResult(_)) => {
                return Err("query result contains overlapping plugins".into());
            }
            None => return Err("query result was already taken".into()),
        }
        match self.0.take() {
            Some(loot_rs::QueryResult::PluginItems(items)) => {
                Ok(items.into_iter().map(Into::into).collect())
            }
            Some(
                loot_rs::QueryResult::GetOverlappingPluginsResult(_) | loot_rs::QueryResult::Err(_),
            )
            | None => Err("query result changed unexpectedly".into()),
        }
    }

    pub fn take_overlapping_plugin_items(
        &mut self,
    ) -> Result<Vec<ffi::OverlappingPluginItem>, loot_rs::Error> {
        match self.0.as_ref() {
            Some(loot_rs::QueryResult::GetOverlappingPluginsResult(_)) => {}
            Some(loot_rs::QueryResult::Err(error)) => return Err(error.clone().into()),
            Some(loot_rs::QueryResult::PluginItems(_)) => {
                return Err("query result contains plugin items".into());
            }
            None => return Err("query result was already taken".into()),
        }
        match self.0.take() {
            Some(loot_rs::QueryResult::GetOverlappingPluginsResult(items)) => Ok(items
                .into_iter()
                .map(|(item, overlaps)| ffi::OverlappingPluginItem {
                    item: item.into(),
                    overlaps,
                })
                .collect()),
            Some(loot_rs::QueryResult::PluginItems(_) | loot_rs::QueryResult::Err(_)) | None => {
                Err("query result changed unexpectedly".into())
            }
        }
    }
}

impl From<loot_rs::PluginItem> for ffi::PluginItem {
    fn from(item: loot_rs::PluginItem) -> Self {
        Self {
            game_id: item.game_id.into(),
            name: item.name,
            hasLoadOrderIndex: item.load_order_index.is_some(),
            loadOrderIndex: item.load_order_index.unwrap_or_default(),
            hasCrc: item.crc.is_some(),
            crc: item.crc.unwrap_or_default(),
            hasVersion: item.version.is_some(),
            version: item.version.unwrap_or_default(),
            hasGroup: item.group.is_some(),
            group: item.group.unwrap_or_default(),
            hasCleaningUtility: item.cleaning_utility.is_some(),
            cleaningUtility: item.cleaning_utility.unwrap_or_default(),
            isActive: item.is_active,
            isDirty: item.is_dirty,
            isEmpty: item.is_empty,
            isMaster: item.is_master,
            isBlueprintMaster: item.is_blueprint_master,
            isLightPlugin: item.is_light_plugin,
            isMediumPlugin: item.is_medium_plugin,
            loadsArchive: item.loads_archive,
            hasUserMetadata: item.has_user_metadata,
            isCreationClubPlugin: item.is_creation_club_plugin,
            hasLoadAfterMetadata: item.has_load_after_metadata,
            hasLoadAfterUserMetadata: item.has_load_after_user_metadata,
            hasLoadOrderMetadata: item.has_load_order_metadata,
            currentTags: item.current_tags,
            addTags: item.add_tags,
            removeTags: item.remove_tags,
            messages: item.messages.into_iter().map(Into::into).collect(),
            locations: item
                .locations
                .into_iter()
                .map(|location| {
                    let name = location.name().map(str::to_owned);
                    ffi::PluginItemLocation {
                        name: name.unwrap_or_default(),
                        url: location.url().to_owned(),
                    }
                })
                .collect(),
        }
    }
}

pub struct OptionalPluginItem(Option<ffi::PluginItem>);

impl OptionalPluginItem {
    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }

    pub fn take(&mut self) -> Result<ffi::PluginItem, loot_rs::Error> {
        self.0
            .take()
            .ok_or_else(|| "optional plugin item is empty".into())
    }
}

fn optional_window_position(
    position: Option<loot_rs::WindowPosition>,
) -> ffi::OptionalWindowPosition {
    ffi::OptionalWindowPosition {
        isSome: position.is_some(),
        value: position.map_or_default(Into::into),
    }
}

fn general_settings(settings: &loot_rs::GeneralSettings) -> ffi::GeneralSettings {
    ffi::GeneralSettings {
        enableDebugLogging: settings.enable_debug_logging,
        updateMasterlistBeforeSort: settings.update_masterlist_before_sort,
        enableLootUpdateCheck: settings.enable_loot_update_check,
        useNoSortingChangesDialog: settings.use_no_sorting_changes_dialog,
        warnOnCaseSensitiveGamePaths: settings.warn_on_case_sensitive_game_paths,
        defaultGame: settings.default_game.clone(),
        language: settings.language.clone(),
        preludeSource: settings.prelude_source.clone(),
        theme: settings.theme.clone(),
    }
}

fn to_general_settings(settings: ffi::GeneralSettings) -> loot_rs::GeneralSettings {
    loot_rs::GeneralSettings {
        enable_debug_logging: settings.enableDebugLogging,
        update_masterlist_before_sort: settings.updateMasterlistBeforeSort,
        enable_loot_update_check: settings.enableLootUpdateCheck,
        use_no_sorting_changes_dialog: settings.useNoSortingChangesDialog,
        warn_on_case_sensitive_game_paths: settings.warnOnCaseSensitiveGamePaths,
        default_game: settings.defaultGame,
        language: settings.language,
        prelude_source: settings.preludeSource,
        theme: settings.theme,
    }
}
