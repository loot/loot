use std::path::PathBuf;

use crate::{ffi, wrappers::libloot::TransparentWrapper};

impl From<ffi::HiddenMessage> for loot_rs::HiddenMessage {
    fn from(value: ffi::HiddenMessage) -> Self {
        loot_rs::HiddenMessage {
            plugin_name: if value.pluginName.is_empty() {
                None
            } else {
                Some(value.pluginName)
            },
            text: value.text,
        }
    }
}

impl From<&loot_rs::HiddenMessage> for ffi::HiddenMessage {
    fn from(value: &loot_rs::HiddenMessage) -> Self {
        ffi::HiddenMessage {
            pluginName: value.plugin_name.clone().unwrap_or_default(),
            text: value.text.clone(),
        }
    }
}

impl From<loot_rs::HiddenMessage> for ffi::HiddenMessage {
    fn from(value: loot_rs::HiddenMessage) -> Self {
        ffi::HiddenMessage {
            pluginName: value.plugin_name.unwrap_or_default(),
            text: value.text,
        }
    }
}

impl From<Box<GameSettings>> for loot_rs::GameSettings {
    fn from(value: Box<GameSettings>) -> Self {
        value.0
    }
}

impl From<loot_rs::GameSettings> for GameSettings {
    fn from(value: loot_rs::GameSettings) -> Self {
        GameSettings(value)
    }
}

impl AsRef<loot_rs::GameSettings> for GameSettings {
    fn as_ref(&self) -> &loot_rs::GameSettings {
        &self.0
    }
}

#[derive(Debug)]
pub struct GameSettings(loot_rs::GameSettings);

pub fn default_game_settings() -> Box<GameSettings> {
    Box::new(GameSettings(loot_rs::GameSettings::default()))
}

pub fn new_game_settings(game_id: ffi::GameId, loot_folder_name: String) -> Box<GameSettings> {
    Box::new(GameSettings(loot_rs::GameSettings::new(
        game_id.into(),
        loot_folder_name,
    )))
}

impl GameSettings {
    pub fn boxed_clone(&self) -> Box<Self> {
        Box::new(Self(self.0.clone()))
    }

    pub fn id(&self) -> ffi::GameId {
        self.0.id().into()
    }

    pub fn loot_folder_name(&self) -> &str {
        self.0.loot_folder_name()
    }

    pub fn name(&self) -> &str {
        self.0.name()
    }

    pub fn set_name(&mut self, name: String) {
        self.0.set_name(name);
    }

    pub fn master_filename(&self) -> &str {
        self.0.master_filename()
    }

    pub fn set_master_filename(&mut self, master_filename: String) {
        self.0.set_master_filename(master_filename);
    }

    pub fn minimum_header_version(&self) -> f32 {
        self.0.minimum_header_version()
    }

    pub fn set_minimum_header_version(&mut self, value: f32) {
        self.0.set_minimum_header_version(value);
    }

    pub fn masterlist_source(&self) -> &str {
        self.0.masterlist_source()
    }

    pub fn set_masterlist_source(&mut self, masterlist_source: String) {
        self.0.set_masterlist_source(masterlist_source);
    }

    pub fn game_path(&self) -> String {
        self.0.game_path().to_string_lossy().into_owned()
    }

    pub fn set_game_path(&mut self, game_path: String) {
        self.0.set_game_path(PathBuf::from(game_path));
    }

    pub fn game_local_path(&self) -> String {
        self.0
            .game_local_path()
            .map_or_default(|p| p.to_string_lossy().into_owned())
    }

    pub fn set_game_local_path(&mut self, game_local_path: String) {
        if game_local_path.is_empty() {
            self.0.set_game_local_path(None);
        } else {
            self.0
                .set_game_local_path(Some(PathBuf::from(game_local_path)));
        }
    }

    pub fn data_path(&self) -> String {
        self.0.data_path().to_string_lossy().into_owned()
    }

    pub fn hidden_messages(&self) -> Vec<ffi::HiddenMessage> {
        self.0
            .hidden_messages()
            .iter()
            .map(ffi::HiddenMessage::from)
            .collect()
    }

    pub fn set_hidden_messages(&mut self, hidden_messages: Vec<ffi::HiddenMessage>) {
        let hidden_messages = hidden_messages
            .into_iter()
            .map(loot_rs::HiddenMessage::from)
            .collect();
        self.0.set_hidden_messages(hidden_messages);
    }

    pub fn hide_message(&mut self, plugin_name: &str, message_text: &str) {
        let plugin_name = if plugin_name.is_empty() {
            None
        } else {
            Some(plugin_name)
        };

        self.0.hide_message(plugin_name, message_text);
    }

    pub fn has_hidden_general_messages(&self) -> bool {
        self.0.has_hidden_general_messages()
    }

    pub fn plugin_has_hidden_messages(&self, plugin_name: &str) -> bool {
        self.0.plugin_has_hidden_messages(plugin_name)
    }
}

// SAFETY: MessageContent has #[repr(transparent)]
unsafe impl TransparentWrapper for GameSettings {
    type Wrapped = loot_rs::GameSettings;
}
