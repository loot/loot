mod filters;
mod game;
mod general;
mod language;
mod metadata;
mod window_position;

use std::path::Path;

use crate::Error;

pub use self::filters::FilterSettings;
pub use self::game::{GameSettings, HiddenMessage, default_masterlist_url};
pub use self::general::GeneralSettings;
pub use self::language::{Language, find_preferred_language};
pub(crate) use self::metadata::{
    MetadataFileType, OLD_DEFAULT_BRANCHES, migrate_branch, migrate_using_regex,
};
pub use self::window_position::WindowPosition;

#[derive(Clone, Copy, Debug, Default)]
pub struct SettingsMigrationResult {
    pub prelude_migration_failed: bool,
    pub masterlist_migration_failed: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LootSettings {
    pub last_game: Option<String>,
    pub last_version: Option<String>,
    pub general_settings: GeneralSettings,
    pub main_window_position: Option<WindowPosition>,
    pub groups_editor_window_position: Option<WindowPosition>,
    pub compare_load_orders_window_position: Option<WindowPosition>,
    pub game_settings: Vec<GameSettings>,
    pub filters: FilterSettings,
    pub languages: Vec<Language>,
}

impl std::default::Default for LootSettings {
    fn default() -> Self {
        Self {
            // "auto" doesn't make much sense, it should be None, but it's what C++ had.
            // TODO: Change this to None.
            last_game: Some("auto".to_owned()),
            last_version: None,
            general_settings: GeneralSettings::default(),
            main_window_position: None,
            groups_editor_window_position: None,
            compare_load_orders_window_position: None,
            game_settings: Vec::new(),
            filters: FilterSettings {
                hide_bash_tags: true,
                hide_locations: true,
                ..FilterSettings::default()
            },

            #[expect(clippy::non_ascii_literal)]
            languages: vec![
                Language::new("en".to_owned(), "English".to_owned()),
                Language::new("bg".to_owned(), "Български".to_owned()),
                Language::new("cs".to_owned(), "Čeština".to_owned()),
                Language::new("da".to_owned(), "Dansk".to_owned()),
                Language::new("de".to_owned(), "Deutsch".to_owned()),
                Language::new("es".to_owned(), "Español".to_owned()),
                Language::new("fi".to_owned(), "Suomi".to_owned()),
                Language::new("fr".to_owned(), "Français".to_owned()),
                Language::new("it".to_owned(), "Italiano".to_owned()),
                Language::new("ja".to_owned(), "日本語".to_owned()),
                Language::new("ko".to_owned(), "한국어".to_owned()),
                Language::new("pl".to_owned(), "Polski".to_owned()),
                Language::new("pt_BR".to_owned(), "Português do Brasil".to_owned()),
                Language::new("pt_PT".to_owned(), "Português de Portugal".to_owned()),
                Language::new("ru".to_owned(), "Русский".to_owned()),
                Language::new("sv".to_owned(), "Svenska".to_owned()),
                Language::new("ta".to_owned(), "தமிழ்".to_owned()),
                Language::new("tr_TR".to_owned(), "Türkçe".to_owned()),
                Language::new("uk_UA".to_owned(), "Українська".to_owned()),
                Language::new("zh_CN".to_owned(), "简体中文".to_owned()),
            ],
        }
    }
}

impl LootSettings {
    pub fn load<S: AsRef<str>>(
        &mut self,
        file_path: &Path,
        preferred_ui_languages: &[S],
    ) -> Result<SettingsMigrationResult, Error> {
        let content = std::fs::read(file_path)?;

        self.load_from_slice(&content, preferred_ui_languages)
    }

    fn load_from_slice<S: AsRef<str>>(
        &mut self,
        toml_slice: &[u8],
        preferred_ui_languages: &[S],
    ) -> Result<SettingsMigrationResult, Error> {
        let toml: toml::Table = toml::from_slice(toml_slice)?;

        let mut result = SettingsMigrationResult::default();

        if let Some(game) = toml.get("lastGame").and_then(toml::Value::as_str) {
            self.last_game = Some(game.to_owned());
        }

        if let Some(version) = toml.get("lastVersion").and_then(toml::Value::as_str) {
            self.last_version = Some(version.to_owned());
        }

        if let Some(pos) = read_window_position(&toml, "window") {
            self.main_window_position = Some(pos);
        }

        if let Some(pos) = read_window_position(&toml, "groupsEditorWindow") {
            self.groups_editor_window_position = Some(pos);
        }

        if let Some(pos) = read_window_position(&toml, "compareLoadOrdersWindow") {
            self.compare_load_orders_window_position = Some(pos);
        }

        if let Some(games) = toml.get("games").and_then(toml::Value::as_array) {
            self.game_settings.clear();

            for game in games {
                let Some(game) = game.as_table() else {
                    return Err("games array element is not a table".into());
                };

                match GameSettings::from_toml_table(game) {
                    Ok((game, masterlist_migration_failed)) => {
                        self.game_settings.push(game);
                        result.masterlist_migration_failed |= masterlist_migration_failed;
                    }
                    Err(e) => log::error!("Failed to load config in [[games]] table: {e}"),
                }
            }
        }

        if let Some(filters) = toml.get("filters").and_then(toml::Value::as_table) {
            self.filters.load(filters);
        }

        if let Some(languages) = toml.get("languages").and_then(toml::Value::as_array) {
            self.languages.clear();

            for language in languages {
                let Some(language) = language.as_table() else {
                    return Err("languages array element is not a table".into());
                };

                self.languages.push(Language::from_toml_table(language)?);
            }
        }

        // This is done after loading languages so that the preferred UI languages
        // are matched against the languages that LOOT will offer.
        result.prelude_migration_failed =
            self.general_settings
                .load(&toml, &self.languages, preferred_ui_languages);

        Ok(result)
    }

    pub fn save(&self, file_path: &Path) -> Result<(), Error> {
        let toml = self.as_toml_string()?;

        std::fs::write(file_path, toml)?;
        Ok(())
    }

    fn as_toml_string(&self) -> Result<String, Error> {
        Ok(toml::to_string_pretty(&self.as_toml_table())?)
    }

    fn as_toml_table(&self) -> toml::Table {
        let mut table = self.general_settings.as_toml_table();

        if let Some(last_game) = &self.last_game {
            table.insert("lastGame".to_owned(), last_game.clone().into());
        }
        if let Some(last_version) = &self.last_version {
            table.insert("lastVersion".to_owned(), last_version.clone().into());
        }

        table.insert("filters".to_owned(), self.filters.as_toml_table().into());

        if let Some(pos) = &self.main_window_position {
            table.insert("window".to_owned(), pos.as_toml_table().into());
        }

        if let Some(pos) = &self.groups_editor_window_position {
            table.insert("groupsEditorWindow".to_owned(), pos.as_toml_table().into());
        }

        if let Some(pos) = &self.compare_load_orders_window_position {
            table.insert(
                "compareLoadOrdersWindow".to_owned(),
                pos.as_toml_table().into(),
            );
        }

        if !self.game_settings.is_empty() {
            let game_settings: Vec<_> = self
                .game_settings
                .iter()
                .map(GameSettings::as_toml_table)
                .collect();

            table.insert("games".to_owned(), game_settings.into());
        }

        if !self.languages.is_empty() {
            let languages: Vec<_> = self.languages.iter().map(Language::as_toml_table).collect();

            table.insert("languages".to_owned(), languages.into());
        }

        table
    }
}

fn read_window_position(
    settings_table: &toml::Table,
    position_key: &str,
) -> Option<WindowPosition> {
    settings_table
        .get(position_key)
        .and_then(toml::Value::as_table)
        .and_then(WindowPosition::from_toml_table)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tempfile::tempdir;

    use super::*;

    fn load_settings(contents: &str, preferred_ui_languages: &[&str]) -> LootSettings {
        let mut settings = LootSettings::default();
        settings
            .load_from_slice(contents.as_bytes(), preferred_ui_languages)
            .unwrap();
        settings
    }

    mod loot_settings {
        use crate::tests::assert_eq_empty_slice;

        use super::*;

        #[test]
        fn default_values_match_the_application_defaults() {
            let settings = LootSettings::default();

            assert_eq!("auto", settings.general_settings.default_game);
            assert_eq!("en", settings.general_settings.language);
            assert_eq!("default", settings.general_settings.theme);
            assert!(!settings.general_settings.enable_debug_logging);
            assert!(settings.general_settings.update_masterlist_before_sort);
            assert!(settings.general_settings.enable_loot_update_check);
            assert!(settings.general_settings.use_no_sorting_changes_dialog);
            assert!(settings.general_settings.warn_on_case_sensitive_game_paths);
            assert_eq!(
                "https://raw.githubusercontent.com/loot/prelude/v0.29/prelude.yaml",
                settings.general_settings.prelude_source
            );

            assert_eq!(Some("auto"), settings.last_game.as_deref());

            assert!(settings.main_window_position.is_none());
            assert!(settings.groups_editor_window_position.is_none());
            assert!(settings.compare_load_orders_window_position.is_none());

            assert_eq_empty_slice!(GameSettings, settings.game_settings);

            assert!(!settings.filters.hide_version_numbers);
            assert!(!settings.filters.hide_crcs);
            assert!(settings.filters.hide_bash_tags);
            assert!(settings.filters.hide_locations);
            assert!(!settings.filters.hide_notes);
            assert!(!settings.filters.hide_all_plugin_messages);
            assert!(!settings.filters.hide_official_plugins_cleaning_messages);
            assert!(!settings.filters.hide_inactive_plugins);
            assert!(!settings.filters.hide_messageless_plugins);
            assert!(!settings.filters.hide_creation_club_plugins);
            assert!(!settings.filters.show_only_new_messages);
            assert!(!settings.filters.show_only_empty_plugins);
            assert!(!settings.filters.show_only_plugins_with_load_after_metadata);
            assert!(
                !settings
                    .filters
                    .show_only_plugins_with_load_after_user_metadata
            );
            assert!(
                !settings
                    .filters
                    .show_only_plugins_without_load_order_metadata
            );

            assert_eq!(
                [
                    Language::new("en".to_owned(), "English".to_owned()),
                    Language::new("bg".to_owned(), "Български".to_owned()),
                    Language::new("cs".to_owned(), "Čeština".to_owned()),
                    Language::new("da".to_owned(), "Dansk".to_owned()),
                    Language::new("de".to_owned(), "Deutsch".to_owned()),
                    Language::new("es".to_owned(), "Español".to_owned()),
                    Language::new("fi".to_owned(), "Suomi".to_owned()),
                    Language::new("fr".to_owned(), "Français".to_owned()),
                    Language::new("it".to_owned(), "Italiano".to_owned()),
                    Language::new("ja".to_owned(), "日本語".to_owned()),
                    Language::new("ko".to_owned(), "한국어".to_owned()),
                    Language::new("pl".to_owned(), "Polski".to_owned()),
                    Language::new("pt_BR".to_owned(), "Português do Brasil".to_owned()),
                    Language::new("pt_PT".to_owned(), "Português de Portugal".to_owned()),
                    Language::new("ru".to_owned(), "Русский".to_owned()),
                    Language::new("sv".to_owned(), "Svenska".to_owned()),
                    Language::new("ta".to_owned(), "தமிழ்".to_owned()),
                    Language::new("tr_TR".to_owned(), "Türkçe".to_owned()),
                    Language::new("uk_UA".to_owned(), "Українська".to_owned()),
                    Language::new("zh_CN".to_owned(), "简体中文".to_owned()),
                ],
                settings.languages.as_slice()
            );
        }

        mod load {

            use super::*;

            #[test]
            fn should_handle_non_ascii_paths() {
                let tempdir = tempdir().unwrap();

                let path = tempdir.path().join("André_settings_.toml");
                std::fs::write(&path, "enableDebugLogging = true").unwrap();

                let mut settings = LootSettings::default();
                settings.load::<&str>(&path, &[]).unwrap();

                assert!(settings.general_settings.enable_debug_logging);
            }

            #[test]
            fn should_return_error_for_missing_file() {
                let tempdir = tempdir().unwrap();
                LootSettings::default()
                    .load::<&str>(&tempdir.path().join("missing.toml"), &[])
                    .unwrap_err();
            }
        }

        mod load_from_slice {
            use super::*;

            #[test]
            fn should_read_general_window_game_filter_and_language_settings() {
                let settings = load_settings(
                    r#"
enableDebugLogging = true
updateMasterlist = false
enableLootUpdateCheck = false
useNoSortingChangesDialog = false
warnOnCaseSensitiveGamePaths = false
game = "Oblivion"
lastGame = "Skyrim"
lastVersion = "0.7.1"
language = "fr"
theme = "dark"
preludeSource = "../prelude.yaml"

[window]
top = 1
bottom = 2
left = 3
right = 4
maximised = true

[groupsEditorWindow]
top = 5
bottom = 6
left = 7
right = 8
maximised = true

[compareLoadOrdersWindow]
top = 9
bottom = 10
left = 11
right = 12
maximised = true

[[games]]
gameId = "Oblivion"
name = "Oblivion"
folder = "Oblivion"
minimumHeaderVersion = 2.5

[filters]
hideBashTags = false
hideCRCs = false

[[languages]]
locale = "en"
name = "English"
"#,
                    &[],
                );

                assert!(settings.general_settings.enable_debug_logging);
                assert!(!settings.general_settings.update_masterlist_before_sort);
                assert!(!settings.general_settings.enable_loot_update_check);
                assert!(!settings.general_settings.use_no_sorting_changes_dialog);
                assert!(!settings.general_settings.warn_on_case_sensitive_game_paths);
                assert_eq!("Oblivion", settings.general_settings.default_game);
                assert_eq!("Skyrim", settings.last_game.as_deref().unwrap());
                assert_eq!("0.7.1", settings.last_version.as_deref().unwrap());
                assert_eq!("fr", settings.general_settings.language);
                assert_eq!("dark", settings.general_settings.theme);
                assert_eq!("../prelude.yaml", settings.general_settings.prelude_source);

                assert_eq!(1, settings.main_window_position.unwrap().top);
                assert_eq!(2, settings.main_window_position.unwrap().bottom);
                assert_eq!(3, settings.main_window_position.unwrap().left);
                assert_eq!(4, settings.main_window_position.unwrap().right);
                assert!(settings.groups_editor_window_position.unwrap().maximised);

                assert_eq!(5, settings.groups_editor_window_position.unwrap().top);
                assert_eq!(6, settings.groups_editor_window_position.unwrap().bottom);
                assert_eq!(7, settings.groups_editor_window_position.unwrap().left);
                assert_eq!(8, settings.groups_editor_window_position.unwrap().right);
                assert!(settings.groups_editor_window_position.unwrap().maximised);

                assert_eq!(9, settings.compare_load_orders_window_position.unwrap().top);
                assert_eq!(
                    10,
                    settings.compare_load_orders_window_position.unwrap().bottom
                );
                assert_eq!(
                    11,
                    settings.compare_load_orders_window_position.unwrap().left
                );
                assert_eq!(
                    12,
                    settings.compare_load_orders_window_position.unwrap().right
                );
                assert!(
                    settings
                        .compare_load_orders_window_position
                        .unwrap()
                        .maximised
                );

                assert_eq!("Oblivion", settings.game_settings[0].id().to_string());
                assert_eq!(2.5, settings.game_settings[0].minimum_header_version());
                assert!(!settings.filters.hide_bash_tags);
                assert!(!settings.filters.hide_crcs);
                assert_eq!(1, settings.languages.len());
                assert_eq!("en", settings.languages[0].locale);
                assert_eq!("English", settings.languages[0].name);
            }

            #[test]
            fn should_ignore_preferred_ui_languages_if_toml_has_language() {
                let settings = load_settings("language = \"en\"", &["ru-RU"]);
                assert_eq!("en", settings.general_settings.language);
            }

            #[test]
            fn should_use_the_first_supported_preferred_ui_language_if_toml_has_no_language() {
                let settings = load_settings("", &["nl-NL", "ru-RU", "de-DE"]);
                assert_eq!("ru", settings.general_settings.language);
            }

            #[test]
            fn should_not_change_language_if_no_preferred_ui_language_is_supported() {
                let mut settings = LootSettings::default();
                settings.general_settings.language = "de".to_owned();
                settings
                    .load_from_slice(b"game = \"Oblivion\"", &["nl-NL"])
                    .unwrap();

                assert_eq!("de", settings.general_settings.language);
            }

            #[test]
            fn should_match_preferred_language_against_languages_in_the_toml() {
                let settings = load_settings(
                    r#"
[[languages]]
locale = "en"
name = "English"

[[languages]]
locale = "de"
name = "Deutsch"
"#,
                    &["ru-RU", "de-DE"],
                );

                assert_eq!("de", settings.general_settings.language);
            }

            #[test]
            fn should_skip_game_if_id_and_type_are_not_present() {
                let settings = load_settings(
                    r#"
[[games]]
folder = "Oblivion"
"#,
                    &[],
                );

                assert_eq!(0, settings.game_settings.len());
            }

            #[test]
            fn should_skip_game_if_folder_is_not_present() {
                let settings = load_settings(
                    r#"
[[games]]
gameId = "Oblivion"
"#,
                    &[],
                );

                assert_eq!(0, settings.game_settings.len());
            }

            #[test]
            fn should_skip_game_if_local_path_and_local_folder_are_both_set() {
                let settings = load_settings(
                    r#"
[[games]]
gameId = "Oblivion"
local_path = "path"
local_folder = "folder"
"#,
                    &[],
                );

                assert_eq!(0, settings.game_settings.len());
            }

            #[test]
            fn should_skip_unrecognised_game() {
                let settings = load_settings(
                    r#"
[[games]]
gameId = "unknown"
"#,
                    &[],
                );

                assert_eq!(0, settings.game_settings.len());
            }

            #[test]
            fn should_error_on_non_table_games_array_entries() {
                assert!(
                    LootSettings::default()
                        .load_from_slice::<&str>(b"games = [\"not a table\"]\n", &[])
                        .unwrap_err()
                        .to_string()
                        .contains("games array element is not a table")
                );
            }

            #[test]
            fn should_error_on_invalid_language_entries_and_missing_language_fields() {
                LootSettings::default()
                    .load_from_slice::<&str>(b"languages = [\"not a table\"]\n", &[])
                    .unwrap_err();

                assert_eq!(
                    "'name' key missing from language table",
                    LootSettings::default()
                        .load_from_slice::<&str>(b"[[languages]]\nlocale = \"en\"\n", &[])
                        .unwrap_err()
                        .to_string()
                );
            }

            #[test]
            fn should_ignore_invalid_window_positions_and_retains_existing_values() {
                let mut settings = LootSettings {
                    main_window_position: Some(WindowPosition {
                        top: 20,
                        ..WindowPosition::default()
                    }),
                    ..LootSettings::default()
                };

                settings
                    .load_from_slice::<&str>(
                        b"[window]\ntop = 1\nbottom = 2\nleft = 3\nright = 4\n",
                        &[],
                    )
                    .unwrap();

                assert_eq!(Some(20), settings.main_window_position.map(|p| p.top));
            }

            #[test]
            fn should_return_error_for_invalid_toml() {
                LootSettings::default()
                    .load_from_slice::<&str>(b"[invalid\n", &[])
                    .unwrap_err();
            }
        }
    }

    mod save {
        use super::*;

        #[test]
        fn should_round_trip_data_with_load() {
            let tempdir = tempdir().unwrap();
            let file_path = tempdir.path().join("settings.toml");

            let settings = LootSettings {
                last_game: Some("Skyrim".to_owned()),
                last_version: Some("1.2.3".to_owned()),
                ..LootSettings::default()
            };

            settings.save(&file_path).unwrap();

            let mut new_settings = LootSettings::default();
            new_settings.load::<&str>(&file_path, &[]).unwrap();

            assert_eq!(settings.last_game, new_settings.last_game);
            assert_eq!(settings.last_version, new_settings.last_version);
        }

        #[test]
        fn should_returns_write_errors() {
            let tempdir = tempdir().unwrap();
            LootSettings::default().save(tempdir.path()).unwrap_err();
        }
    }

    mod as_toml_string {
        use crate::game::GameId;

        use super::*;

        #[test]
        fn should_write_all_values() {
            let mut settings = LootSettings {
                last_game: Some("Skyrim".to_owned()),
                last_version: Some("1.2.3".to_owned()),
                ..LootSettings::default()
            };
            settings.general_settings.enable_debug_logging = true;
            settings.general_settings.update_masterlist_before_sort = false;
            settings.general_settings.enable_loot_update_check = false;
            settings.general_settings.use_no_sorting_changes_dialog = false;
            settings.general_settings.warn_on_case_sensitive_game_paths = false;
            settings.general_settings.default_game = "Oblivion".to_owned();
            settings.general_settings.language = "fr".to_owned();
            settings.general_settings.theme = "dark".to_owned();
            settings.general_settings.prelude_source = "custom-prelude".to_owned();
            settings.main_window_position = Some(WindowPosition {
                top: 1,
                bottom: 2,
                left: 3,
                right: 4,
                maximised: true,
            });
            settings.groups_editor_window_position = Some(WindowPosition {
                top: 5,
                bottom: 6,
                left: 7,
                right: 8,
                maximised: false,
            });
            settings.compare_load_orders_window_position = Some(WindowPosition {
                top: 9,
                bottom: 10,
                left: 11,
                right: 12,
                maximised: true,
            });
            settings.filters = FilterSettings {
                hide_version_numbers: true,
                hide_crcs: true,
                hide_bash_tags: false,
                hide_locations: false,
                hide_notes: true,
                hide_official_plugins_cleaning_messages: true,
                hide_all_plugin_messages: true,
                hide_inactive_plugins: true,
                hide_messageless_plugins: true,
                hide_creation_club_plugins: true,
                show_only_new_messages: true,
                show_only_empty_plugins: true,
                show_only_plugins_with_load_after_metadata: true,
                show_only_plugins_with_load_after_user_metadata: true,
                show_only_plugins_without_load_order_metadata: true,
            };
            let mut game = GameSettings::new(GameId::TES5SE, "Skyrim".to_owned());
            game.set_name("Custom game".to_owned());
            game.set_master_filename("master.esm".to_owned());
            game.set_minimum_header_version(2.5);
            game.set_masterlist_source("masterlist-source".to_owned());
            game.set_game_path(PathBuf::from("game-path"));
            game.set_game_local_path(Some(PathBuf::from("game-local-path")));
            game.hide_message(None, "general message");
            game.hide_message(Some("Plugin.esp"), "plugin message");
            settings.game_settings.push(game);

            settings.languages = vec![Language {
                locale: "fr".to_owned(),
                name: "Français".to_owned(),
            }];

            let settings_toml = settings.as_toml_string().unwrap();

            let mut loaded = LootSettings::default();
            loaded
                .load_from_slice::<&str>(settings_toml.as_bytes(), &[])
                .unwrap();

            assert_eq!(loaded, settings);
        }

        #[test]
        fn should_write_non_ascii_paths_as_utf8() {
            let mut settings = LootSettings::default();
            let mut game = GameSettings::new(GameId::TES4, "Oblivion".to_owned());
            game.set_game_path(PathBuf::from("nonÁsciiGamePath"));
            game.set_game_local_path(Some(PathBuf::from("nonÁsciiLocalPath")));
            settings.game_settings.push(game);

            let toml = settings.as_toml_string().unwrap();

            assert!(toml.contains("nonÁsciiGamePath"));
            assert!(toml.contains("nonÁsciiLocalPath"));
        }

        #[test]
        fn should_omit_empty_optional_tables() {
            let mut settings = LootSettings::default();
            settings.languages.clear();

            let toml = settings.as_toml_string().unwrap();
            let table: toml::Table = toml::from_str(&toml).unwrap();

            assert!(!table.contains_key("games"));
            assert!(!table.contains_key("languages"));
            assert!(table.contains_key("filters"));
        }
    }
}
