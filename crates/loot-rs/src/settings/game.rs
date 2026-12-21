use std::path::{Path, PathBuf};

use crate::{
    Error, GameId, contains_ignore_ascii_case,
    game::ALL_GAME_IDS,
    settings::{MetadataFileType, OLD_DEFAULT_BRANCHES, migrate_branch, migrate_using_regex},
};

pub(crate) const DEFAULT_MASTERLIST_BRANCH: &str = "v0.29";

#[must_use]
pub fn default_masterlist_url(repository_name: &str) -> String {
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

    fn from_toml_table(table: &toml::Table) -> Result<HiddenMessage, Error> {
        let plugin_name = table
            .get("pluginName")
            .and_then(toml::Value::as_str)
            .map(str::to_owned);

        let Some(text) = table
            .get("text")
            .and_then(toml::Value::as_str)
            .map(str::to_owned)
        else {
            return Err("'text' key missing from hidden message table".into());
        };

        Ok(HiddenMessage::new(plugin_name, text))
    }

    fn as_toml_table(&self) -> toml::Table {
        let mut table = toml::Table::new();

        table.insert("text".to_owned(), self.text.as_str().into());

        if let Some(name) = &self.plugin_name {
            table.insert("pluginName".to_owned(), name.as_str().into());
        }

        table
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

    pub(crate) fn from_toml_table(table: &toml::Table) -> Result<(GameSettings, bool), Error> {
        let game_id = get_game_id(table)?;
        let folder = get_game_folder(table)?;

        let mut settings = GameSettings::new(game_id, folder);
        let mut masterlist_migration_failed = false;

        if let Some(name) = table.get("name").and_then(toml::Value::as_str) {
            settings.set_name(name.to_owned());
        }

        if let Some(master) = table.get("master").and_then(toml::Value::as_str) {
            settings.set_master_filename(master.to_owned());
        }

        if let Some(version) = table
            .get("minimumHeaderVersion")
            .and_then(toml::Value::as_float)
        {
            #[expect(
                clippy::as_conversions,
                clippy::cast_possible_truncation,
                reason = "The original value is an f32"
            )]
            settings.set_minimum_header_version(version as f32);
        }

        if let Some(source) = table.get("masterlistSource").and_then(toml::Value::as_str) {
            settings.set_masterlist_source(migrate_masterlist_source(source));
        } else {
            let url = table.get("repo").and_then(toml::Value::as_str);
            let branch = table.get("branch").and_then(toml::Value::as_str);

            if let Some(migrated) = migrate_masterlist_repo_settings(game_id, url, branch) {
                settings.set_masterlist_source(migrated);
            } else if url.is_some() || branch.is_some() {
                masterlist_migration_failed = true;
            }
        }

        if let Some(path) = table.get("path").and_then(toml::Value::as_str) {
            settings.set_game_path(path.into());
        }

        let local_path = table.get("local_path").and_then(toml::Value::as_str);
        let local_folder = table.get("local_folder").and_then(toml::Value::as_str);
        if local_path.is_some() && local_folder.is_some() {
            return Err("Game settings have local_path and local_folder set, use only one.".into());
        } else if let Some(local_path) = local_path {
            settings.set_game_local_path(Some(local_path.into()));
        } else if let Some(local_folder) = local_folder {
            if let Some(local_app_data_path) = dirs::data_local_dir() {
                settings.set_game_local_path(Some(local_app_data_path.join(local_folder)));
            } else {
                return Err("Cannot find local app data path.".into());
            }
        }

        if let Some(hidden_messages_toml) =
            table.get("hiddenMessages").and_then(toml::Value::as_array)
        {
            let mut hidden_messages = Vec::with_capacity(hidden_messages_toml.len());
            for hidden_message in hidden_messages_toml {
                let Some(hidden_message) = hidden_message.as_table() else {
                    return Err("hiddenMessages array element is not a table".into());
                };

                hidden_messages.push(HiddenMessage::from_toml_table(hidden_message)?);
            }
            settings.set_hidden_messages(hidden_messages);
        }

        Ok((settings, masterlist_migration_failed))
    }

    pub(crate) fn as_toml_table(&self) -> toml::Table {
        let mut table = toml::Table::new();

        table.insert(
            "gameId".to_owned(),
            self.id().default_loot_folder_name().into(),
        );
        table.insert("name".to_owned(), self.name().into());
        table.insert("folder".to_owned(), self.loot_folder_name().into());
        table.insert("master".to_owned(), self.master_filename().into());
        table.insert(
            "minimumHeaderVersion".to_owned(),
            self.minimum_header_version().into(),
        );
        table.insert(
            "masterlistSource".to_owned(),
            self.masterlist_source().into(),
        );

        if let Some(path) = self.game_path().to_str() {
            table.insert("path".to_owned(), path.into());
        }

        if let Some(path) = self.game_local_path().and_then(|p| p.to_str()) {
            table.insert("local_path".to_owned(), path.into());
        }

        let hidden_messages: Vec<_> = self
            .hidden_messages()
            .iter()
            .map(HiddenMessage::as_toml_table)
            .collect();

        table.insert("hiddenMessages".to_owned(), hidden_messages.into());

        table
    }
}

fn get_game_id(game_table: &toml::Table) -> Result<GameId, Error> {
    if let Some(game_id) = game_table.get("gameId").and_then(toml::Value::as_str) {
        return ALL_GAME_IDS
            .iter()
            .find(|v| game_id == v.default_loot_folder_name())
            .ok_or_else(|| "invalid value for 'gameId' key in game settings table".into())
            .copied();
    }

    let Some(game_type) = game_table.get("type").and_then(toml::Value::as_str) else {
        return Err("'gameId' and 'type' keys both missing from game settings table".into());
    };

    match game_type {
        "Morrowind" => Ok(GameId::TES3),
        "Oblivion" => {
            if is_nehrim(game_table) {
                Ok(GameId::Nehrim)
            } else {
                Ok(GameId::TES4)
            }
        }
        "Skyrim" => {
            if is_enderal(game_table, "enderal") {
                Ok(GameId::Enderal)
            } else {
                Ok(GameId::TES5)
            }
        }
        "SkyrimSE" | "Skyrim Special Edition" => {
            if is_enderal(game_table, "Enderal Special Edition") {
                Ok(GameId::EnderalSE)
            } else {
                Ok(GameId::TES5SE)
            }
        }
        "Skyrim VR" => Ok(GameId::TES5VR),
        "Fallout3" => Ok(GameId::FO3),
        "FalloutNV" => Ok(GameId::FONV),
        "Fallout4" => Ok(GameId::FO4),
        "Fallout4VR" => Ok(GameId::FO4VR),
        _ => Err("invalid value for 'type' key in game settings table".into()),
    }
}

fn get_game_folder(game_table: &toml::Table) -> Result<String, Error> {
    let Some(folder) = game_table.get("folder").and_then(toml::Value::as_str) else {
        return Err("'folder' key missing from game settings table".into());
    };

    if game_table
        .get("type")
        .and_then(toml::Value::as_str)
        .is_some_and(|t| t == "SkyrimSE" && t == folder)
    {
        Ok("Skyrim Special Edition".to_owned())
    } else {
        Ok(folder.to_owned())
    }
}

fn is_nehrim(game_table: &toml::Table) -> bool {
    if let Some(install_path) = game_table
        .get("path")
        .and_then(toml::Value::as_str)
        .filter(|s| !s.is_empty())
        .map(Path::new)
        && install_path.exists()
    {
        return install_path.join("NehrimLauncher.exe").exists();
    }

    let name = game_table.get("name").and_then(toml::Value::as_str);
    let master = game_table.get("master").and_then(toml::Value::as_str);
    let is_base_game_instance = game_table
        .get("isBaseGameInstance")
        .and_then(toml::Value::as_bool);
    let folder = game_table.get("folder").and_then(toml::Value::as_str);

    // Between 0.18.1 and 0.19.0 inclusive, LOOT had an isBaseGameInstance
    // game setting that was false for Nehrim, Enderal and Enderal SE.
    is_base_game_instance.is_some_and(|v| !v)
        // Nehrim uses a different main master file from Oblivion.
        || master.is_some_and(|m| m == GameId::Nehrim.master_filename())
        // Game name probably includes "nehrim".
        || name.is_some_and(|n| contains_ignore_ascii_case(n, "nehrim"))
        // LOOT folder name probably includes "nehrim".
        || folder.is_some_and(|f| contains_ignore_ascii_case(f, "nehrim"))
}

fn is_enderal(game_table: &toml::Table, expected_local_folder: &str) -> bool {
    if let Some(install_path) = game_table
        .get("path")
        .and_then(toml::Value::as_str)
        .filter(|s| !s.is_empty())
        .map(Path::new)
        && install_path.exists()
    {
        return install_path.join("Enderal Launcher.exe").exists();
    }

    let name = game_table.get("name").and_then(toml::Value::as_str);
    let local_folder = get_local_folder(game_table);
    let is_base_game_instance = game_table
        .get("isBaseGameInstance")
        .and_then(toml::Value::as_bool);
    let folder = game_table.get("folder").and_then(toml::Value::as_str);

    // Between 0.18.1 and 0.19.0 inclusive, LOOT had an isBaseGameInstance
    // game setting that was false for Nehrim, Enderal and Enderal SE.
    is_base_game_instance.is_some_and(|v| !v)
        // Enderal and Enderal SE use different local folders than their base
        // games.
        || local_folder.is_some_and(|l| l == expected_local_folder)
        // Game name probably includes "enderal".
        || name.is_some_and(|n| contains_ignore_ascii_case(n, "enderal"))
        // LOOT folder name probably includes "enderal".
        || folder.is_some_and(|f| contains_ignore_ascii_case(f, "enderal"))
}

fn get_local_folder(game_table: &toml::Table) -> Option<String> {
    if let Some(folder) = game_table.get("local_folder").and_then(toml::Value::as_str) {
        return Some(folder.to_owned());
    }

    if let Some(path) = game_table.get("local_path").and_then(toml::Value::as_str) {
        return Path::new(path)
            .file_name()
            .and_then(|f| f.to_str())
            .map(str::to_owned);
    }

    None
}

fn migrate_masterlist_source(source: &str) -> String {
    const OFFICIAL_MASTERLIST_REPOS: [&str; 11] = [
        "morrowind",
        "oblivion",
        "skyrim",
        "skyrimse",
        "skyrimvr",
        "fallout3",
        "falloutnv",
        "fallout4",
        "fallout4vr",
        "enderal",
        "starfield",
    ];

    for repo in OFFICIAL_MASTERLIST_REPOS {
        for branch in OLD_DEFAULT_BRANCHES {
            if let Some(migrated) = migrate_masterlist_source_repo_branch(source, repo, branch) {
                return migrated;
            }
        }
    }

    if let Some(migrated) =
        migrate_masterlist_source_repo_branch(source, "skyrimvr", DEFAULT_MASTERLIST_BRANCH)
    {
        return migrated;
    }

    if let Some(migrated) =
        migrate_masterlist_source_repo_branch(source, "fallout4vr", DEFAULT_MASTERLIST_BRANCH)
    {
        return migrated;
    }

    source.to_owned()
}

fn migrate_masterlist_source_repo_branch(source: &str, repo: &str, branch: &str) -> Option<String> {
    let url = format!("https://raw.githubusercontent.com/loot/{repo}/{branch}/masterlist.yaml");

    (source == url).then(|| {
        let new_repo = match repo {
            "skyrimvr" => "skyrimse",
            "fallout4vr" => "fallout4",
            r => r,
        };
        let new_source = default_masterlist_url(new_repo);

        log::info!("Migrating masterlist source from {source} to {new_source}");

        new_source
    })
}

fn migrate_masterlist_repo_settings(
    game_id: GameId,
    url: Option<&str>,
    branch: Option<&str>,
) -> Option<String> {
    if url.is_none() && branch.is_none() {
        log::debug!("Masterlist URL and branch are not configured.");
        return None;
    }

    let url = match url {
        Some(u) => u,
        None => {
            if let Some(u) = game_id.old_default_repo_url() {
                log::warn!(
                    "Found game branch config property but not repo, defaulting repo to {u} for migration."
                );
                u
            } else {
                log::debug!("Game has no old default URL, no need for migration.");
                return None;
            }
        }
    };

    let branch = migrate_branch(MetadataFileType::Masterlist, branch);

    migrate_using_regex(MetadataFileType::Masterlist, url, branch)
}

#[cfg(test)]
mod tests {
    use super::*;

    mod game_settings {
        use crate::tests::assert_eq_empty_slice;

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

        mod from_toml_table {
            use std::str::FromStr;

            use tempfile::tempdir;
            use toml::{Table, toml};

            use super::*;

            fn load_settings(table: &str) -> (GameSettings, bool) {
                let table = Table::from_str(table).unwrap();
                GameSettings::from_toml_table(&table).unwrap()
            }

            #[test]
            fn should_map_supported_game_ids() {
                let canonical_ids = [
                    ("Morrowind", GameId::TES3),
                    ("Oblivion", GameId::TES4),
                    ("Nehrim", GameId::Nehrim),
                    ("Skyrim", GameId::TES5),
                    ("Enderal", GameId::Enderal),
                    ("Skyrim Special Edition", GameId::TES5SE),
                    ("Enderal Special Edition", GameId::EnderalSE),
                    ("Skyrim VR", GameId::TES5VR),
                    ("Fallout3", GameId::FO3),
                    ("FalloutNV", GameId::FONV),
                    ("Fallout4", GameId::FO4),
                    ("Fallout4VR", GameId::FO4VR),
                    ("Starfield", GameId::Starfield),
                    ("OpenMW", GameId::OpenMW),
                    ("Oblivion Remastered", GameId::OblivionRemastered),
                ];

                for (game_id, expected_id) in canonical_ids {
                    let settings =
                        load_settings(&format!("gameId = \"{game_id}\"\nfolder = \"\"")).0;

                    assert_eq!(expected_id, settings.id());
                }
            }

            #[test]
            fn should_map_game_id_from_type_if_id_is_not_present() {
                let legacy_types = [
                    ("Morrowind", GameId::TES3),
                    ("Oblivion", GameId::TES4),
                    ("Skyrim", GameId::TES5),
                    ("SkyrimSE", GameId::TES5SE),
                    ("Skyrim Special Edition", GameId::TES5SE),
                    ("Skyrim VR", GameId::TES5VR),
                    ("Fallout3", GameId::FO3),
                    ("FalloutNV", GameId::FONV),
                    ("Fallout4", GameId::FO4),
                    ("Fallout4VR", GameId::FO4VR),
                ];

                for (game_type, expected_id) in legacy_types {
                    let settings =
                        load_settings(&format!("type = \"{game_type}\"\nfolder = \"\"")).0;

                    assert_eq!(expected_id, settings.id());
                }
            }

            #[test]
            fn should_map_oblivion_type_to_nehrim_if_install_path_is_a_nehrim_install() {
                let tempdir = tempdir().unwrap();
                std::fs::write(tempdir.path().join("NehrimLauncher.exe"), "").unwrap();

                let settings = load_settings(&format!(
                    r#"
type = "Oblivion"
folder = ""
path = "{}"
"#,
                    tempdir.path().to_string_lossy().replace('\\', "\\\\")
                ))
                .0;

                assert_eq!(GameId::Nehrim, settings.id());
            }

            #[test]
            fn should_map_oblivion_type_to_nehrim_if_master_is_nehrim_esm() {
                let table = toml! {
                    type = "Oblivion"
                    folder = ""
                    master = "Nehrim.esm"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::Nehrim, settings.id());
            }

            #[test]
            fn should_map_oblivion_type_to_nehrim_if_name_contains_nehrim() {
                let table = toml! {
                    type = "Oblivion"
                    name = "Nehrim Name"
                    folder = ""
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::Nehrim, settings.id());
            }

            #[test]
            fn should_map_oblivion_type_to_nehrim_if_folder_name_contains_nehrim() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Game is Nehrim"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::Nehrim, settings.id());
            }

            #[test]
            fn should_map_oblivion_type_to_nehrim_if_is_base_game_instance_is_false() {
                let table = toml! {
                    type = "Oblivion"
                    folder = ""
                    isBaseGameInstance = false
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::Nehrim, settings.id());
            }

            #[test]
            fn should_map_skyrim_type_to_enderal_if_install_path_is_an_enderal_install() {
                let tempdir = tempdir().unwrap();
                std::fs::write(tempdir.path().join("Enderal Launcher.exe"), "").unwrap();

                let settings = load_settings(&format!(
                    r#"
type = "Skyrim"
folder = ""
path = "{}"
"#,
                    tempdir.path().to_string_lossy().replace('\\', "\\\\")
                ))
                .0;

                assert_eq!(GameId::Enderal, settings.id());
            }

            #[test]
            fn should_map_skyrim_type_to_enderal_if_name_contains_enderal() {
                let table = toml! {
                    type = "Skyrim"
                    name = "Enderal Name"
                    folder = ""
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::Enderal, settings.id());
            }

            #[test]
            fn should_map_skyrim_type_to_enderal_if_folder_name_contains_enderal() {
                let table = toml! {
                    type = "Skyrim"
                    folder = "Game is Enderal"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::Enderal, settings.id());
            }

            #[test]
            fn should_map_skyrim_type_to_enderal_if_local_folder_is_enderal() {
                let table = toml! {
                    type = "Skyrim"
                    folder = ""
                    local_folder = "enderal"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::Enderal, settings.id());
            }

            #[test]
            fn should_map_skyrim_type_to_enderal_if_last_component_of_local_path_is_enderal() {
                let table = toml! {
                    type = "Skyrim"
                    folder = ""
                    local_path = "/local/game/enderal"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::Enderal, settings.id());
            }

            #[test]
            fn should_map_skyrim_type_to_enderal_if_is_base_game_instance_is_false() {
                let table = toml! {
                    type = "Skyrim"
                    folder = ""
                    isBaseGameInstance = false
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::Enderal, settings.id());
            }

            #[test]
            fn should_map_skyrimse_type_to_enderalse_if_install_path_is_an_enderalse_install() {
                let tempdir = tempdir().unwrap();
                std::fs::write(tempdir.path().join("Enderal Launcher.exe"), "").unwrap();

                let settings = load_settings(&format!(
                    r#"
type = "SkyrimSE"
folder = ""
path = "{}"
"#,
                    tempdir.path().to_string_lossy().replace('\\', "\\\\")
                ))
                .0;

                assert_eq!(GameId::EnderalSE, settings.id());
            }

            #[test]
            fn should_map_skyrimse_type_to_enderalse_if_name_contains_enderal() {
                let table = toml! {
                    type = "SkyrimSE"
                    name = "Enderal Name"
                    folder = ""
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::EnderalSE, settings.id());
            }

            #[test]
            fn should_map_skyrimse_type_to_enderalse_if_folder_name_contains_enderal() {
                let table = toml! {
                    type = "SkyrimSE"
                    folder = "Game is Enderal"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::EnderalSE, settings.id());
            }

            #[test]
            fn should_map_skyrimse_type_to_enderalse_if_local_folder_is_enderal_special_edition() {
                let table = toml! {
                    type = "SkyrimSE"
                    folder = ""
                    local_folder = "Enderal Special Edition"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::EnderalSE, settings.id());
            }

            #[test]
            fn should_map_skyrimse_type_to_enderalse_if_last_component_of_local_path_is_enderal_special_edition()
             {
                let table = toml! {
                    type = "SkyrimSE"
                    folder = ""
                    local_path = "/local/game/Enderal Special Edition"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::EnderalSE, settings.id());
            }

            #[test]
            fn should_map_skyrimse_type_to_enderalse_if_is_base_game_instance_is_false() {
                let table = toml! {
                    type = "SkyrimSE"
                    folder = ""
                    isBaseGameInstance = false
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::EnderalSE, settings.id());
            }

            #[test]
            fn should_handle_non_ascii_paths_in_game_settings() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    path = "nonÁsciiGamePath"
                    local_path = "nonÁsciiGameLocalPath"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(Path::new("non\u{00C1}sciiGamePath"), settings.game_path());
                assert_eq!(
                    Path::new("non\u{00C1}sciiGameLocalPath"),
                    settings.game_local_path().unwrap()
                );
            }

            #[test]
            fn should_handle_non_ascii_local_folder_in_game_settings() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    local_folder = "nonÁsciiGameLocalFolder"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(
                    dirs::data_local_dir()
                        .unwrap()
                        .join("non\u{00C1}sciiGameLocalFolder"),
                    settings.game_local_path().unwrap()
                );
            }

            #[test]
            fn should_migrate_masterlist_sources_that_use_official_repos_and_old_default_branches()
            {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    masterlistSource = "https://raw.githubusercontent.com/loot/oblivion/v0.17/masterlist.yaml"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!(
                    "https://raw.githubusercontent.com/loot/oblivion/v0.29/masterlist.yaml",
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_preserve_repository_when_migrating_masterlist_source() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    masterlistSource = "https://raw.githubusercontent.com/loot/skyrimse/v0.17/masterlist.yaml"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!(
                    "https://raw.githubusercontent.com/loot/skyrimse/v0.29/masterlist.yaml",
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_migrate_old_skyrimvr_masterlist_source() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    masterlistSource = "https://raw.githubusercontent.com/loot/skyrimvr/v0.21/masterlist.yaml"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!(
                    "https://raw.githubusercontent.com/loot/skyrimse/v0.29/masterlist.yaml",
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_migrate_old_fallout4vr_masterlist_source() {
                let table = toml! {
                    type = "Fallout4VR"
                    folder = "Fallout4VR"
                    masterlistSource = "https://raw.githubusercontent.com/loot/fallout4vr/v0.21/masterlist.yaml"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!(
                    "https://raw.githubusercontent.com/loot/fallout4/v0.29/masterlist.yaml",
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_not_migrate_masterlist_source_that_uses_custom_branch() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    masterlistSource = "https://raw.githubusercontent.com/loot/oblivion/custom/masterlist.yaml"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!(
                    "https://raw.githubusercontent.com/loot/oblivion/custom/masterlist.yaml",
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_not_migrate_masterlist_source_that_uses_non_official_repo() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    masterlistSource = "https://raw.githubusercontent.com/not-loot/oblivion/v0.17/masterlist.yaml"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!(
                    "https://raw.githubusercontent.com/not-loot/oblivion/v0.17/masterlist.yaml",
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_not_migrate_masterlist_source_that_is_a_path() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    masterlistSource = "C:\\masterlist.yaml"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!("C:\\masterlist.yaml", settings.masterlist_source);
            }

            #[test]
            fn should_ignore_repo_and_branch_if_masterlist_source_is_present() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    repo = "https://github.com/loot/oblivion-custom.git"
                    branch = "custom"
                    masterlistSource = "masterlist-source"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!("masterlist-source", settings.masterlist_source);
            }

            #[test]
            fn should_migrate_branch_using_default_masterlist_repo_if_repo_is_not_given() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    branch = "custom"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!(
                    "https://raw.githubusercontent.com/loot/oblivion/custom/masterlist.yaml",
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_migrate_repo_using_default_branch_if_branch_is_not_given() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    repo = "https://github.com/loot/oblivion-custom.git"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!(
                    "https://raw.githubusercontent.com/loot/oblivion-custom/v0.29/masterlist.yaml",
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_upgrade_old_official_branch_values_when_migrating() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    branch = "v0.17"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!(
                    "https://raw.githubusercontent.com/loot/oblivion/v0.29/masterlist.yaml",
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_migrate_repo_for_any_github_repo_url() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    repo = "https://github.com/my-forks/my-repo.git"
                    branch = "custom"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(!failed);
                assert_eq!(
                    "https://raw.githubusercontent.com/my-forks/my-repo/custom/masterlist.yaml",
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_migrate_repo_as_local_path_if_it_is_a_git_repo_with_a_masterlist_file_and_the_given_branch_is_checked_out()
             {
                let tempdir = tempdir().unwrap();

                std::fs::create_dir_all(tempdir.path().join(".git")).unwrap();
                std::fs::write(tempdir.path().join("masterlist.yaml"), "").unwrap();
                std::fs::write(
                    tempdir.path().join(".git").join("HEAD"),
                    "ref: refs/heads/custom",
                )
                .unwrap();

                let (settings, failed) = load_settings(&format!(
                    r#"
type = "Oblivion"
folder = "Oblivion"
repo = "{}"
branch = "custom"
"#,
                    tempdir.path().to_string_lossy().replace('\\', "\\\\")
                ));

                assert!(!failed);
                assert_eq!(
                    tempdir.path().join("masterlist.yaml").to_string_lossy(),
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_ignore_repo_and_branch_if_repo_is_local_git_repo_but_not_a_directory_containing_a_masterlist()
             {
                let tempdir = tempdir().unwrap();

                std::fs::create_dir_all(tempdir.path().join(".git")).unwrap();
                std::fs::write(
                    tempdir.path().join(".git").join("HEAD"),
                    "ref: refs/heads/custom",
                )
                .unwrap();

                let (settings, failed) = load_settings(&format!(
                    r#"
type = "Oblivion"
folder = "Oblivion"
repo = "{}"
branch = "custom"
"#,
                    tempdir.path().to_string_lossy().replace('\\', "\\\\")
                ));

                assert!(failed);
                assert_eq!(
                    GameId::TES4.default_masterlist_url(),
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_ignore_repo_if_it_is_a_local_path_containing_a_masterlist_but_not_a_git_repo()
            {
                let tempdir = tempdir().unwrap();

                std::fs::write(tempdir.path().join("masterlist.yaml"), "").unwrap();

                let (settings, failed) = load_settings(&format!(
                    r#"
type = "Oblivion"
folder = "Oblivion"
repo = "{}"
branch = "custom"
"#,
                    tempdir.path().to_string_lossy().replace('\\', "\\\\")
                ));

                assert!(failed);
                assert_eq!(
                    GameId::TES4.default_masterlist_url(),
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_migrate_repo_if_it_is_a_local_git_repo_containing_a_masterlist_and_has_a_different_branch_checked_out()
             {
                let tempdir = tempdir().unwrap();

                std::fs::create_dir_all(tempdir.path().join(".git")).unwrap();
                std::fs::write(
                    tempdir.path().join(".git").join("HEAD"),
                    "ref: refs/heads/other",
                )
                .unwrap();
                std::fs::write(tempdir.path().join("masterlist.yaml"), "").unwrap();

                let (settings, failed) = load_settings(&format!(
                    r#"
type = "Oblivion"
folder = "Oblivion"
repo = "{}"
branch = "custom"
"#,
                    tempdir.path().to_string_lossy().replace('\\', "\\\\")
                ));

                assert!(!failed);
                assert_eq!(
                    tempdir.path().join("masterlist.yaml").to_string_lossy(),
                    settings.masterlist_source
                );
            }

            #[test]
            fn cannot_migrate_repo_and_branch_for_non_github_repos() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    repo = "http://example.com/loot/fallout4"
                    branch = "v0.17"
                };

                let (settings, failed) = GameSettings::from_toml_table(&table).unwrap();

                assert!(failed);
                assert_eq!(
                    GameId::TES4.default_masterlist_url(),
                    settings.masterlist_source
                );
            }

            #[test]
            fn should_read_hidden_messages() {
                let table = toml! {
                    type = "Oblivion"
                    folder = "Oblivion"
                    [[hiddenMessages]]
                    text = "general message"
                    [[hiddenMessages]]
                    pluginName = "plugin name"
                    text = "plugin message"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(
                    [
                        HiddenMessage::new(None, "general message".to_owned()),
                        HiddenMessage::new(
                            Some("plugin name".to_owned()),
                            "plugin message".to_owned()
                        ),
                    ],
                    settings.hidden_messages()
                );
            }

            #[test]
            fn should_use_given_folder_when_type_is_not_present() {
                let table = toml! {
                    gameId = "Skyrim Special Edition"
                    folder = "SkyrimSE"
                };

                let settings = GameSettings::from_toml_table(&table).unwrap().0;

                assert_eq!(GameId::TES5SE, settings.id());
                assert_eq!("SkyrimSE", settings.loot_folder_name());
            }
        }
    }
}
