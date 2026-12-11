use std::path::{Path, PathBuf};

use crate::GameId;

pub(crate) const DEFAULT_MASTERLIST_BRANCH: &str = "v0.29";

pub(crate) fn default_masterlist_url(repository_name: &str) -> String {
    format!(
        "https://raw.githubusercontent.com/loot/{repository_name}/{DEFAULT_MASTERLIST_BRANCH}/masterlist.yaml",
    )
}

#[derive(Clone, Debug, PartialEq)]
pub struct HiddenMessage {
    pub plugin_name: Option<String>,
    pub text: String,
}

impl HiddenMessage {
    fn new(plugin_name: Option<String>, text: String) -> Self {
        Self { plugin_name, text }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameSettings {
    id: GameId,
    loot_folder_name: String,
    name: String,
    master_filename: String,
    minimum_header_version: f32,
    masterlist_source: String,
    game_path: PathBuf,
    game_local_path: Option<PathBuf>,
    hidden_messages: Vec<HiddenMessage>,
}

impl std::default::Default for GameSettings {
    fn default() -> Self {
        Self {
            id: GameId::TES4,
            loot_folder_name: String::new(),
            name: String::new(),
            master_filename: String::new(),
            minimum_header_version: 0.0,
            masterlist_source: String::new(),
            game_path: PathBuf::new(),
            game_local_path: None,
            hidden_messages: Vec::new(),
        }
    }
}

impl GameSettings {
    #[must_use]
    pub fn new(game_id: GameId, loot_folder_name: String) -> Self {
        Self {
            id: game_id,
            loot_folder_name,
            name: game_id.game_name().to_owned(),
            master_filename: game_id.master_filename().to_owned(),
            minimum_header_version: game_id.minimum_header_version(),
            masterlist_source: game_id.default_masterlist_url(),
            game_path: PathBuf::new(),
            game_local_path: None,
            hidden_messages: Vec::new(),
        }
    }

    #[must_use]
    pub fn id(&self) -> GameId {
        self.id
    }

    #[must_use]
    pub fn loot_folder_name(&self) -> &str {
        &self.loot_folder_name
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    #[must_use]
    pub fn master_filename(&self) -> &str {
        &self.master_filename
    }

    pub fn set_master_filename(&mut self, master_filename: String) {
        self.master_filename = master_filename;
    }

    #[must_use]
    pub fn minimum_header_version(&self) -> f32 {
        self.minimum_header_version
    }

    pub fn set_minimum_header_version(&mut self, value: f32) {
        self.minimum_header_version = value;
    }

    #[must_use]
    pub fn masterlist_source(&self) -> &str {
        &self.masterlist_source
    }

    pub fn set_masterlist_source(&mut self, masterlist_source: String) {
        self.masterlist_source = masterlist_source;
    }

    #[must_use]
    pub fn game_path(&self) -> &Path {
        &self.game_path
    }

    pub fn set_game_path(&mut self, game_path: PathBuf) {
        self.game_path = game_path;
    }

    #[must_use]
    pub fn game_local_path(&self) -> Option<&Path> {
        self.game_local_path.as_deref()
    }

    pub fn set_game_local_path(&mut self, game_local_path: Option<PathBuf>) {
        self.game_local_path = game_local_path;
    }

    #[must_use]
    pub fn data_path(&self) -> PathBuf {
        self.id.data_path(&self.game_path)
    }

    #[must_use]
    pub fn hidden_messages(&self) -> &[HiddenMessage] {
        &self.hidden_messages
    }

    pub fn set_hidden_messages(&mut self, hidden_messages: Vec<HiddenMessage>) {
        self.hidden_messages = hidden_messages;
    }

    pub fn hide_message(&mut self, plugin_name: Option<&str>, message_text: &str) {
        let message = HiddenMessage::new(plugin_name.map(str::to_owned), message_text.to_owned());

        if !self.hidden_messages.contains(&message) {
            self.hidden_messages.push(message);
        }
    }

    #[must_use]
    pub fn has_hidden_general_messages(&self) -> bool {
        self.hidden_messages.iter().any(|m| m.plugin_name.is_none())
    }

    #[must_use]
    pub fn plugin_has_hidden_messages(&self, plugin_name: &str) -> bool {
        self.hidden_messages
            .iter()
            .any(|m| m.plugin_name.as_ref().is_some_and(|n| n == plugin_name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod game_settings {
        use crate::assert_eq_empty_slice;

        use super::*;

        #[test]
        fn default_should_initialise_settings_to_empty_values() {
            let settings = GameSettings::default();

            assert_eq!(GameId::TES4, settings.id());
            assert_eq!("", settings.name());
            assert_eq!("", settings.loot_folder_name());
            assert_eq!("", settings.master_filename());
            assert_eq!(0.0, settings.minimum_header_version());
            assert_eq!("", settings.masterlist_source());
            assert_eq!(Path::new(""), settings.game_path());
            assert_eq!(None, settings.game_local_path());
            assert_eq_empty_slice!(HiddenMessage, settings.hidden_messages());
        }

        #[test]
        fn new_should_initialise_settings_to_defaults_for_the_given_game() {
            let cases: [(GameId, &str, &str, f32, &str); 9] = [
                (
                    GameId::TES3,
                    "TES III: Morrowind",
                    "Morrowind.esm",
                    1.2,
                    "https://raw.githubusercontent.com/loot/morrowind/v0.29/masterlist.yaml",
                ),
                (
                    GameId::TES4,
                    "TES IV: Oblivion",
                    "Oblivion.esm",
                    0.8,
                    "https://raw.githubusercontent.com/loot/oblivion/v0.29/masterlist.yaml",
                ),
                (
                    GameId::OblivionRemastered,
                    "TES IV: Oblivion Remastered",
                    "Oblivion.esm",
                    0.8,
                    "https://raw.githubusercontent.com/loot/oblivion/v0.29/masterlist.yaml",
                ),
                (
                    GameId::TES5,
                    "TES V: Skyrim",
                    "Skyrim.esm",
                    0.94,
                    "https://raw.githubusercontent.com/loot/skyrim/v0.29/masterlist.yaml",
                ),
                (
                    GameId::TES5SE,
                    "TES V: Skyrim Special Edition",
                    "Skyrim.esm",
                    1.7,
                    "https://raw.githubusercontent.com/loot/skyrimse/v0.29/masterlist.yaml",
                ),
                (
                    GameId::TES5VR,
                    "TES V: Skyrim VR",
                    "Skyrim.esm",
                    1.7,
                    "https://raw.githubusercontent.com/loot/skyrimse/v0.29/masterlist.yaml",
                ),
                (
                    GameId::FO3,
                    "Fallout 3",
                    "Fallout3.esm",
                    0.94,
                    "https://raw.githubusercontent.com/loot/fallout3/v0.29/masterlist.yaml",
                ),
                (
                    GameId::FONV,
                    "Fallout: New Vegas",
                    "FalloutNV.esm",
                    1.32,
                    "https://raw.githubusercontent.com/loot/falloutnv/v0.29/masterlist.yaml",
                ),
                (
                    GameId::FO4,
                    "Fallout 4",
                    "Fallout4.esm",
                    0.95,
                    "https://raw.githubusercontent.com/loot/fallout4/v0.29/masterlist.yaml",
                ),
            ];

            for (game_id, name, master, version, source) in cases {
                let settings = GameSettings::new(game_id, "folder".to_owned());

                assert_eq!(game_id, settings.id());
                assert_eq!("folder", settings.loot_folder_name());
                assert_eq!(name, settings.name());
                assert_eq!(master, settings.master_filename());
                assert_eq!(version, settings.minimum_header_version());
                assert_eq!(source, settings.masterlist_source());
                assert!(settings.game_path().as_os_str().is_empty());
                assert_eq_empty_slice!(HiddenMessage, settings.hidden_messages());
            }
        }

        #[test]
        fn setters_should_store_given_values() {
            let mut settings = GameSettings::default();

            settings.set_name("name".to_owned());
            settings.set_master_filename("master".to_owned());
            settings.set_minimum_header_version(1.34);
            settings.set_masterlist_source("url".to_owned());
            settings.set_game_path(PathBuf::from("p\u{00E1}th"));
            settings.set_game_local_path(Some(PathBuf::from("local-p\u{00E1}th")));

            let messages = vec![
                HiddenMessage::new(None, "general message".to_owned()),
                HiddenMessage::new(Some("plugin name".to_owned()), "plugin message".to_owned()),
            ];
            settings.set_hidden_messages(messages.clone());

            assert_eq!("name", settings.name());
            assert_eq!("master", settings.master_filename());
            assert_eq!(1.34, settings.minimum_header_version());
            assert_eq!("url", settings.masterlist_source());
            assert_eq!(Path::new("p\u{00E1}th"), settings.game_path());
            assert_eq!(
                Some(Path::new("local-p\u{00E1}th")),
                settings.game_local_path()
            );
            assert_eq!(messages, settings.hidden_messages());
        }

        mod hide_message {
            use super::*;

            #[test]
            fn should_append_new_hidden_messages() {
                let mut settings = GameSettings::default();
                let messages = [
                    HiddenMessage::new(None, "general message".to_owned()),
                    HiddenMessage::new(Some("plugin name".to_owned()), "plugin message".to_owned()),
                ];

                settings.hide_message(None, "general message");
                settings.hide_message(Some("plugin name"), "plugin message");

                assert_eq!(messages, settings.hidden_messages());
            }

            #[test]
            fn should_not_duplicate_existing_messages() {
                let messages = vec![
                    HiddenMessage::new(None, "general message".to_owned()),
                    HiddenMessage::new(Some("plugin name".to_owned()), "plugin message".to_owned()),
                ];
                let mut settings = GameSettings::default();
                settings.set_hidden_messages(messages.clone());

                settings.hide_message(None, "general message");
                settings.hide_message(Some("plugin name"), "plugin message");

                assert_eq!(messages, settings.hidden_messages());
            }
        }

        #[test]
        fn has_hidden_general_messages_should_check_for_messages_without_plugin_names() {
            let mut settings = GameSettings::default();
            settings.hide_message(Some("plugin name"), "plugin message");
            assert!(!settings.has_hidden_general_messages());

            settings.hide_message(None, "general message");
            assert!(settings.has_hidden_general_messages());
        }

        #[test]
        fn plugin_has_hidden_messages_should_match_the_given_plugin_name() {
            let mut settings = GameSettings::default();
            settings.set_hidden_messages(vec![
                HiddenMessage::new(None, "general message".to_owned()),
                HiddenMessage::new(
                    Some("other plugin name".to_owned()),
                    "plugin message".to_owned(),
                ),
            ]);
            assert!(!settings.plugin_has_hidden_messages("plugin name"));

            settings.hide_message(Some("plugin name"), "another message");
            assert!(settings.plugin_has_hidden_messages("plugin name"));
        }
    }
}
