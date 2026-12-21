use std::collections::HashMap;

use libloot::metadata::{MessageContent, PluginCleaningData, TagSuggestion};
use tempfile::tempdir;

use crate::sourced_message::{MessageSource, escape_markdown_ascii_punctuation};

use super::*;

#[expect(clippy::struct_excessive_bools)]
struct TestPlugin {
    name: String,
    masters: Vec<String>,
    bash_tags: Vec<String>,
    is_master: bool,
    is_light_plugin: bool,
    is_valid_as_light_plugin: bool,
    is_medium_plugin: bool,
    is_valid_as_medium_plugin: bool,
    is_update_plugin: bool,
    is_valid_as_update_plugin: bool,
    is_blueprint_plugin: bool,
    header_version: Option<f32>,
}

impl TestPlugin {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            masters: Vec::new(),
            bash_tags: Vec::new(),
            is_master: false,
            is_light_plugin: false,
            is_valid_as_light_plugin: true,
            is_medium_plugin: false,
            is_valid_as_medium_plugin: true,
            is_update_plugin: false,
            is_valid_as_update_plugin: true,
            is_blueprint_plugin: false,
            header_version: None,
        }
    }
}

impl PluginInspector for TestPlugin {
    fn name(&self) -> &str {
        &self.name
    }

    fn masters(&self) -> Result<Vec<String>, Error> {
        Ok(self.masters.clone())
    }

    fn bash_tags(&self) -> &[String] {
        &self.bash_tags
    }

    fn is_master(&self) -> bool {
        self.is_master
    }

    fn is_light_plugin(&self) -> bool {
        self.is_light_plugin
    }

    fn is_valid_as_light_plugin(&self) -> Result<bool, Error> {
        Ok(self.is_valid_as_light_plugin)
    }

    fn is_medium_plugin(&self) -> bool {
        self.is_medium_plugin
    }

    fn is_valid_as_medium_plugin(&self) -> Result<bool, Error> {
        Ok(self.is_valid_as_medium_plugin)
    }

    fn is_update_plugin(&self) -> bool {
        self.is_update_plugin
    }

    fn is_valid_as_update_plugin(&self) -> Result<bool, Error> {
        Ok(self.is_valid_as_update_plugin)
    }

    fn is_blueprint_plugin(&self) -> bool {
        self.is_blueprint_plugin
    }

    fn header_version(&self) -> Option<f32> {
        self.header_version
    }
}

impl<T: PluginInspector> PluginInspector for &T {
    fn name(&self) -> &str {
        T::name(self)
    }

    fn masters(&self) -> Result<Vec<String>, Error> {
        T::masters(self)
    }

    fn bash_tags(&self) -> &[String] {
        T::bash_tags(self)
    }

    fn is_master(&self) -> bool {
        T::is_master(self)
    }

    fn is_light_plugin(&self) -> bool {
        T::is_light_plugin(self)
    }

    fn is_valid_as_light_plugin(&self) -> Result<bool, Error> {
        T::is_valid_as_light_plugin(self)
    }

    fn is_medium_plugin(&self) -> bool {
        T::is_medium_plugin(self)
    }

    fn is_valid_as_medium_plugin(&self) -> Result<bool, Error> {
        T::is_valid_as_medium_plugin(self)
    }

    fn is_update_plugin(&self) -> bool {
        T::is_update_plugin(self)
    }

    fn is_valid_as_update_plugin(&self) -> Result<bool, Error> {
        T::is_valid_as_update_plugin(self)
    }

    fn is_blueprint_plugin(&self) -> bool {
        T::is_blueprint_plugin(self)
    }

    fn header_version(&self) -> Option<f32> {
        T::header_version(self)
    }
}

struct TestGame {
    game_id: GameId,
    active_plugins: HashSet<String>,
    files: HashSet<String>,
    constraints: HashMap<String, bool>,
    supports_light_plugins: bool,
    minimum_header_version: f32,
    groups: HashSet<String>,
    plugins: HashMap<String, TestPlugin>,
    bash_tags: HashMap<String, Vec<Tag>>,
}

impl TestGame {
    fn new(game_id: GameId) -> Self {
        Self {
            game_id,
            active_plugins: HashSet::new(),
            files: HashSet::new(),
            constraints: HashMap::new(),
            supports_light_plugins: true,
            minimum_header_version: 0.0,
            groups: HashSet::new(),
            plugins: HashMap::new(),
            bash_tags: HashMap::new(),
        }
    }

    fn with_active_plugin(mut self, name: &str) -> Self {
        self.active_plugins.insert(name.to_owned());
        self
    }

    fn with_file(mut self, name: &str) -> Self {
        self.files.insert(name.to_owned());
        self
    }

    fn with_plugin(mut self, plugin: TestPlugin) -> Self {
        self.plugins.insert(plugin.name.clone(), plugin);
        self
    }
}

impl GameInspector for TestGame {
    fn is_plugin_active(&self, plugin_name: &str) -> bool {
        self.active_plugins
            .iter()
            .any(|name| unicase::eq(name.as_str(), plugin_name))
    }

    fn file_exists(&self, file_name: &str) -> bool {
        let ghosted_name = format!("{file_name}.ghost");
        self.files.iter().any(|name| {
            unicase::eq(name.as_str(), file_name)
                || unicase::eq(name.as_str(), ghosted_name.as_str())
        })
    }

    fn evaluate_constraint(&self, constraint: &str) -> Result<bool, Error> {
        Ok(self.constraints.get(constraint).copied().unwrap_or(true))
    }

    fn supports_light_plugins(&self) -> bool {
        self.supports_light_plugins
    }

    fn game_id(&self) -> GameId {
        self.game_id
    }

    fn minimum_header_version(&self) -> f32 {
        self.minimum_header_version
    }

    fn is_group_defined(&self, group_name: &str) -> bool {
        self.groups.contains(group_name)
    }

    fn read_bash_tags_file(&self, plugin_name: &str) -> Result<Vec<Tag>, Error> {
        Ok(self.bash_tags.get(plugin_name).cloned().unwrap_or_default())
    }

    fn get_plugin(&self, plugin_name: &str) -> Option<impl PluginInspector> {
        self.plugins
            .values()
            .find(|plugin| unicase::eq(plugin.name.as_str(), plugin_name))
    }
}

fn metadata() -> PluginMetadata {
    PluginMetadata::new("test.esp").unwrap()
}

fn validate(
    game: &TestGame,
    plugin: &TestPlugin,
    metadata: &PluginMetadata,
) -> Vec<SourcedMessage> {
    check_install_validity(game, &plugin, metadata, "en").unwrap()
}

fn expected_plain(message_type: MessageType, source: MessageSource, text: &str) -> SourcedMessage {
    SourcedMessage::from_plain_text(message_type, source, text)
}

fn expected_formatted(
    message_type: MessageType,
    source: MessageSource,
    text: &str,
) -> SourcedMessage {
    SourcedMessage::from_formatted_text(message_type, source, text.to_owned())
}

mod check_install_validity {
    use array_parameterized_test::parameterized_test;

    use crate::game::ALL_GAME_IDS;
    use crate::tests::assert_eq_empty_slice;

    use super::*;

    const BLANK_ESM: &str = "Blank.esm";
    const BLANK_ESP: &str = "Blank.esp";
    const MISSING_ESP: &str = "Missing.esp";

    #[test]
    fn should_report_missing_requirements() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(plugin.name())
            .with_file(BLANK_ESP);

        let mut metadata = metadata();
        metadata.set_requirements(vec![
            File::new(MISSING_ESP.to_owned()),
            File::new(BLANK_ESP.to_owned()),
        ]);

        let expected = vec![SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::RequirementMetadata,
            format!(
                "This plugin requires \"{}\" to be installed, but it is missing.",
                escape_markdown_ascii_punctuation(MISSING_ESP)
            ),
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_handle_non_ascii_and_ghosted_requirements() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let non_ascii_name1 = "non\u{00C1}scii.esp";
        let non_ascii_name2 = "nonAsc\u{00ed}i.esp";
        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(BLANK_ESM)
            .with_file(non_ascii_name1)
            .with_file(&format!("{non_ascii_name2}.ghost"));

        let mut metadata = metadata();
        metadata.set_requirements(vec![
            File::new(non_ascii_name1.to_owned()),
            File::new(non_ascii_name2.to_owned()),
        ]);

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_use_requirement_display_names_in_messages() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let game = TestGame::new(GameId::TES5SE).with_active_plugin(BLANK_ESM);

        let mut metadata = metadata();
        metadata.set_requirements(vec![
            File::new(MISSING_ESP.to_owned()).with_display_name("foo".to_owned()),
        ]);

        let expected = vec![expected_formatted(
            MessageType::Error,
            MessageSource::RequirementMetadata,
            "This plugin requires foo to be installed, but it is missing.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_deduplicate_requirement_messages_by_display_name() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let game = TestGame::new(GameId::TES5SE).with_active_plugin(BLANK_ESM);

        let display_name = "foo";
        let mut metadata = metadata();
        metadata.set_requirements(vec![
            File::new(MISSING_ESP.to_owned()).with_display_name(display_name.to_owned()),
            File::new(MISSING_ESP.to_owned())
                .with_display_name(display_name.to_owned())
                .with_constraint("file(\"master.esm\")".to_owned()),
        ]);

        let expected = vec![SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::RequirementMetadata,
            format!("This plugin requires {display_name} to be installed, but it is missing."),
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_report_active_incompatible_plugins() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(BLANK_ESM)
            .with_active_plugin(BLANK_ESP)
            .with_file(BLANK_ESP);

        let mut metadata = metadata();
        metadata.set_incompatibilities(vec![
            File::new(MISSING_ESP.to_owned()),
            File::new(BLANK_ESP.to_owned()),
        ]);

        let expected = vec![SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::IncompatibilityMetadata,
            format!(
                "This plugin is incompatible with \"{}\", but both are present.",
                escape_markdown_ascii_punctuation(BLANK_ESP)
            ),
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_report_present_incompatible_non_plugin_files() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let filename = "incompatible.txt";
        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(BLANK_ESM)
            .with_file(filename);

        let mut metadata = metadata();
        metadata.set_incompatibilities(vec![File::new(filename.to_owned())]);

        let expected = vec![SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::IncompatibilityMetadata,
            format!(
                "This plugin is incompatible with \"{}\", but both are present.",
                escape_markdown_ascii_punctuation("incompatible.txt")
            ),
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_use_incompatibility_display_names_in_messages() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(BLANK_ESM)
            .with_active_plugin(BLANK_ESP)
            .with_file(BLANK_ESP);

        let mut metadata = metadata();
        metadata.set_incompatibilities(vec![
            File::new(MISSING_ESP.to_owned()),
            File::new(BLANK_ESP.to_owned()).with_display_name("foo".to_owned()),
        ]);

        let expected = vec![expected_formatted(
            MessageType::Error,
            MessageSource::IncompatibilityMetadata,
            "This plugin is incompatible with foo, but both are present.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_deduplicate_incompatibility_messages_by_display_name() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let filename = "incompatible.txt";
        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(BLANK_ESM)
            .with_file(filename);

        let mut metadata = metadata();
        metadata.set_incompatibilities(vec![
            File::new(filename.to_owned()).with_display_name("test file".to_owned()),
            File::new(filename.to_owned())
                .with_display_name("test file".to_owned())
                .with_constraint("file(\"master.esm\")".to_owned()),
        ]);

        let expected = vec![expected_formatted(
            MessageType::Error,
            MessageSource::IncompatibilityMetadata,
            "This plugin is incompatible with test file, but both are present.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_generate_messages_from_dirty_info() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let game = TestGame::new(GameId::TES5SE);

        let detail = || vec![MessageContent::new("detail".to_owned())];
        let cleaning_data = vec![
            PluginCleaningData::new(0x1234_5678, "utility1".to_owned())
                .with_deleted_reference_count(1)
                .with_deleted_navmesh_count(2)
                .with_detail(detail())
                .unwrap(),
            PluginCleaningData::new(0xDEAD_BEEF, "utility2".to_owned())
                .with_deleted_reference_count(5)
                .with_deleted_navmesh_count(10)
                .with_detail(detail())
                .unwrap(),
        ];

        let mut metadata = metadata();
        metadata.set_dirty_info(cleaning_data);

        let expected = vec![
            expected_formatted(
                MessageType::Warn,
                MessageSource::CleaningMetadata,
                "utility1 found 1 deleted reference and 2 deleted navmeshes. detail",
            ),
            expected_formatted(
                MessageType::Warn,
                MessageSource::CleaningMetadata,
                "utility2 found 5 deleted references and 10 deleted navmeshes. detail",
            ),
        ];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_check_if_masters_are_active_when_plugin_does_not_have_filter_tag() {
        let mut plugin = TestPlugin::new("Dependent.esp");
        let master_name = "Master.esm";
        plugin.masters.push(master_name.to_owned());

        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(plugin.name())
            .with_file(master_name);

        let expected = vec![expected_plain(
            MessageType::Error,
            MessageSource::InactiveMaster,
            "This plugin requires \"Master.esm\" to be active, but it is inactive.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_not_check_if_masters_are_active_when_plugin_has_the_filter_tag() {
        let mut plugin = TestPlugin::new("Dependent.esp");
        plugin.masters.push("Master.esm".to_owned());

        let game = TestGame::new(GameId::TES5SE).with_active_plugin(plugin.name());

        let mut metadata = metadata();
        metadata.set_tags(vec![Tag::new("Filter".to_owned(), TagSuggestion::Addition)]);

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_not_evaluate_filter_tag_conditions() {
        let mut plugin = TestPlugin::new("Dependent.esp");
        plugin.masters.push("Master.esm".to_owned());

        let game = TestGame::new(GameId::TES5SE).with_active_plugin(plugin.name());

        let mut metadata = metadata();
        metadata.set_tags(vec![
            Tag::new("Filter".to_owned(), TagSuggestion::Addition)
                .with_condition("file(\"master.esm\")".to_owned()),
        ]);

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_report_invalid_light_plugins() {
        let mut plugin = TestPlugin::new("Blank.esl");
        plugin.is_light_plugin = true;
        plugin.is_valid_as_light_plugin = false;

        let game = TestGame::new(GameId::TES5SE);

        let expected = vec![expected_plain(
            MessageType::Error,
            MessageSource::InvalidLightPlugin,
            "This plugin contains records that have FormIDs outside the valid range for an ESL plugin. Using this plugin will cause irreversible damage to your game saves.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_report_invalid_medium_plugins() {
        let mut plugin = TestPlugin::new(BLANK_ESM);
        plugin.is_medium_plugin = true;
        plugin.is_valid_as_medium_plugin = false;

        let game = TestGame::new(GameId::Starfield);

        let expected = vec![expected_plain(
            MessageType::Error,
            MessageSource::InvalidMediumPlugin,
            "This plugin contains records that have FormIDs outside the valid range for a medium plugin. Using this plugin will cause irreversible damage to your game saves.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_check_plugin_header_version_is_not_less_than_minimum_header_version() {
        let mut plugin = TestPlugin::new(BLANK_ESM);
        plugin.header_version = Some(1.2);

        let mut game = TestGame::new(GameId::TES5SE);
        game.minimum_header_version = 5.1;

        let expected = vec![expected_plain(
            MessageType::Warn,
            MessageSource::InvalidHeaderVersion,
            "This plugin has a header version of 1.2, which is less than the game's minimum supported header version of 5.1.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_report_undefined_groups() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let game = TestGame::new(GameId::TES5SE);

        let mut metadata = metadata();
        metadata.set_group("missing group".to_owned());

        let expected = vec![expected_plain(
            MessageType::Error,
            MessageSource::MissingGroup,
            "This plugin belongs to the group \"missing group\", which does not exist.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_not_report_defined_groups() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let mut game = TestGame::new(GameId::TES5SE);
        game.groups.insert("defined group".to_owned());

        let mut metadata = metadata();
        metadata.set_group("defined group".to_owned());

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_not_report_when_light_plugins_are_supported() {
        let game = TestGame::new(GameId::TES5VR);

        let mut plugin = TestPlugin::new(BLANK_ESM);
        plugin.is_light_plugin = true;

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_report_unsupported_esl_plugins() {
        let mut game = TestGame::new(GameId::FO4);
        game.supports_light_plugins = false;

        let mut plugin = TestPlugin::new("Blank.esl");
        plugin.is_light_plugin = true;
        plugin.is_master = true;

        let expected = vec![expected_plain(
            MessageType::Error,
            MessageSource::LightPluginNotSupported,
            "\"Blank.esl\" is a .esl plugin, but the game does not support such plugins, and will not load it.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));

        // Skyrim VR gets a different message.
        let mut game = TestGame::new(GameId::TES5VR);
        game.supports_light_plugins = false;

        let expected = vec![SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::LightPluginNotSupported,
            format!(
                "\"{}\" is a light master, but [Skyrim VR ESL Support](https://www.nexusmods.com/skyrimspecialedition/mods/106712/) seems to be missing. Please ensure you have correctly installed [Skyrim VR ESL Support](https://www.nexusmods.com/skyrimspecialedition/mods/106712/) and all its requirements.",
                escape_markdown_ascii_punctuation(plugin.name())
            ),
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_report_unsupported_light_master() {
        let mut game = TestGame::new(GameId::FO4);
        game.supports_light_plugins = false;

        let mut plugin = TestPlugin::new(BLANK_ESM);
        plugin.is_light_plugin = true;
        plugin.is_master = true;

        let expected = vec![expected_plain(
            MessageType::Warn,
            MessageSource::LightPluginNotSupported,
            "\"Blank.esm\" is flagged as a light master, but the game does not support such plugins, and will load it as a full master.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));

        // Skyrim VR gets a different message.
        let mut game = TestGame::new(GameId::TES5VR);
        game.supports_light_plugins = false;

        let expected = vec![SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::LightPluginNotSupported,
            format!(
                "\"{}\" is a light master, but [Skyrim VR ESL Support](https://www.nexusmods.com/skyrimspecialedition/mods/106712/) seems to be missing. Please ensure you have correctly installed [Skyrim VR ESL Support](https://www.nexusmods.com/skyrimspecialedition/mods/106712/) and all its requirements.",
                escape_markdown_ascii_punctuation(plugin.name())
            ),
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_report_unsupported_light_plugins() {
        let mut game = TestGame::new(GameId::FO4);
        game.supports_light_plugins = false;

        let mut plugin = TestPlugin::new(BLANK_ESP);
        plugin.is_light_plugin = true;

        let expected = vec![expected_plain(
            MessageType::Warn,
            MessageSource::LightPluginNotSupported,
            "\"Blank.esp\" is flagged as a light plugin, but the game does not support such plugins, and will load it as a full plugin.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));

        // Skyrim VR gets a different message.
        let mut game = TestGame::new(GameId::TES5VR);
        game.supports_light_plugins = false;

        let expected = vec![SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::LightPluginNotSupported,
            format!(
                "\"{}\" is a light plugin, but [Skyrim VR ESL Support](https://www.nexusmods.com/skyrimspecialedition/mods/106712/) seems to be missing. Please ensure you have correctly installed [Skyrim VR ESL Support](https://www.nexusmods.com/skyrimspecialedition/mods/106712/) and all its requirements.",
                escape_markdown_ascii_punctuation(plugin.name())
            ),
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_evaluate_file_constraints_in_requirements() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let mut game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(BLANK_ESM)
            .with_file("Optional.esp");
        let constraint = "condition";
        game.constraints.insert(constraint.to_owned(), true);

        let mut metadata = metadata();
        metadata.set_requirements(vec![
            File::new("Optional.esp".to_owned()).with_constraint(constraint.to_owned()),
        ]);

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata));

        // Now make the constraint evaluate to false to check that the
        // plugin is now treated as missing.
        game.constraints.insert(constraint.to_owned(), false);

        let expected = vec![SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::RequirementMetadata,
            format!(
                "This plugin requires \"{}\" to be installed, but it is missing.",
                escape_markdown_ascii_punctuation("Optional.esp")
            ),
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_ignore_inactive_incompatible_plugins() {
        let plugin = TestPlugin::new(BLANK_ESM);
        let filename = "Other.esp";
        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(BLANK_ESM)
            .with_file(filename);

        let mut metadata = metadata();
        metadata.set_incompatibilities(vec![File::new(filename.to_owned())]);

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata));
    }

    #[test]
    fn should_report_invalid_update_plugins() {
        let mut plugin = TestPlugin::new("Update.esm");
        plugin.is_update_plugin = true;
        plugin.is_valid_as_update_plugin = false;

        let game = TestGame::new(GameId::TES5SE);

        let expected = vec![expected_plain(
            MessageType::Error,
            MessageSource::InvalidUpdatePlugin,
            "This plugin is an update plugin but adds new records. Using this plugin may cause irreversible damage to your game saves.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_report_unsupported_blueprint_plugins() {
        let mut plugin = TestPlugin::new("Blueprint.esm");
        plugin.is_blueprint_plugin = true;

        let game = TestGame::new(GameId::Starfield);

        let expected = vec![expected_plain(
            MessageType::Warn,
            MessageSource::BlueprintNonMaster,
            "This plugin is a blueprint plugin but not a master. Blueprint non-masters are unsupported as they cannot be reliably activated.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_report_blueprint_ships_plugins_that_have_the_wrong_file_extension() {
        let game = TestGame::new(GameId::Starfield);
        let mut plugin = TestPlugin::new("blueprintships-Test.ESP");
        plugin.is_blueprint_plugin = true;
        plugin.is_master = true;

        let expected = vec![expected_plain(
            MessageType::Warn,
            MessageSource::BlueprintShipsNonEsm,
            "This plugin's name starts with \"BlueprintShips-\" but it does not use the \".esm\" file extension. This is unsupported as it means that this plugin cannot be reliably activated.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_report_blueprint_ships_plugins_that_are_not_blueprint_flagged() {
        let game = TestGame::new(GameId::Starfield);
        let mut plugin = TestPlugin::new("blueprintships-test.esm");
        plugin.is_master = true;

        let expected = vec![expected_plain(
            MessageType::Warn,
            MessageSource::BlueprintShipsNonBlueprint,
            "This plugin's name starts with \"BlueprintShips-\" but it is not a blueprint plugin. This is unsupported as it means that this plugin may not be given a consistent load order position.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_not_report_blueprint_ships_plugins_with_the_correct_extension_and_flag() {
        let game = TestGame::new(GameId::Starfield);
        let mut plugin = TestPlugin::new("blueprintships-test.esm");
        plugin.is_blueprint_plugin = true;
        plugin.is_master = true;

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_report_conflicting_bash_tags() {
        let plugin = TestPlugin::new("TagPlugin.esp");
        let mut game = TestGame::new(GameId::TES5SE);
        game.bash_tags.insert(
            plugin.name.clone(),
            vec![Tag::new("Delev".to_owned(), TagSuggestion::Removal)],
        );

        let mut metadata = metadata();
        metadata.set_tags(vec![Tag::new("Delev".to_owned(), TagSuggestion::Addition)]);

        let expected = vec![expected_plain(
            MessageType::Say,
            MessageSource::BashTagsOverride,
            "This plugin has a BashTags file that will override the suggestions made by LOOT for the following Bash Tags: Delev.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata));
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn should_report_missing_masters_of_an_active_plugin_as_errors(game_id: GameId) {
        let mut plugin = TestPlugin::new("Dependent.esp");
        plugin.masters.push("Missing.esm".to_owned());

        let game = TestGame::new(game_id).with_active_plugin(plugin.name());

        let expected = vec![expected_plain(
            MessageType::Error,
            MessageSource::MissingMaster,
            "This plugin requires \"Missing.esm\" to be installed, but it is missing.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn should_report_missing_masters_of_an_inactive_plugin_for_morrowind_and_starfield(
        game_id: GameId,
    ) {
        let mut plugin = TestPlugin::new("Dependent.esp");
        plugin.masters.push("Missing.esm".to_owned());

        let game = TestGame::new(game_id);

        if matches!(game_id, GameId::TES3 | GameId::OpenMW | GameId::Starfield) {
            let expected = vec![expected_plain(
                MessageType::Warn,
                MessageSource::MissingMaster,
                "This plugin requires \"Missing.esm\" to be installed, but it is missing.",
            )];

            assert_eq!(expected, validate(&game, &plugin, &metadata()));
        } else {
            assert_eq_empty_slice!(
                SourcedMessage,
                validate(&TestGame::new(GameId::TES5SE), &plugin, &metadata())
            );
        }
    }

    #[test]
    fn should_report_self_masters_case_insensitively() {
        let mut plugin = TestPlugin::new("Self.esp");
        plugin.masters.push("self.ESP".to_owned());

        let game = TestGame::new(GameId::TES5SE);

        let expected = vec![expected_plain(
            MessageType::Error,
            MessageSource::SelfMaster,
            "This plugin has itself as a master.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_not_report_missing_masters_for_filter_plugins() {
        let mut plugin = TestPlugin::new("Dependent.esp");
        plugin.masters.push("Missing.esm".to_owned());
        plugin.bash_tags.push("Filter".to_owned());

        let game = TestGame::new(GameId::TES5SE).with_active_plugin(plugin.name());

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_check_light_masters_against_loaded_masters() {
        let master_name = "Regular.esp";
        let mut plugin = TestPlugin::new("Light.esm");
        plugin.is_light_plugin = true;
        plugin.masters.push(master_name.to_owned());

        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(plugin.name())
            .with_active_plugin(master_name)
            .with_file(master_name)
            .with_plugin(TestPlugin::new(master_name));

        let expected = vec![expected_plain(
            MessageType::Error,
            MessageSource::LightPluginRequiresNonMaster,
            "This plugin is a light master and requires the non-master plugin \"Regular.esp\". This can cause issues in-game, and sorting will fail while this plugin is installed.",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_not_report_when_all_of_the_masters_of_a_light_master_are_loaded() {
        let mut master = TestPlugin::new("Regular.esp");
        master.is_master = true;

        let mut plugin = TestPlugin::new("Light.esm");
        plugin.is_light_plugin = true;
        plugin.masters.push(master.name().to_owned());

        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin("Light.esm")
            .with_active_plugin(master.name())
            .with_file(master.name())
            .with_plugin(master);

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_report_blueprint_masters_as_masters_of_non_masters_in_starfield() {
        let mut plugin = TestPlugin::new("Dependent.esm");
        plugin.masters.push("Blueprint.esm".to_owned());

        let mut blueprint_master = TestPlugin::new("Blueprint.esm");
        blueprint_master.is_blueprint_plugin = true;
        blueprint_master.is_master = true;

        let game = TestGame::new(GameId::Starfield)
            .with_active_plugin(plugin.name())
            .with_active_plugin(blueprint_master.name())
            .with_file(blueprint_master.name())
            .with_plugin(blueprint_master);

        let expected = vec![expected_plain(
            MessageType::Warn,
            MessageSource::BlueprintMasterMaster,
            "This plugin is not a blueprint master and requires the blueprint master \"Blueprint.esm\". This can cause issues in-game, as this plugin will always load before \"Blueprint.esm\".",
        )];

        assert_eq!(expected, validate(&game, &plugin, &metadata()));
    }

    #[test]
    fn should_skip_blueprint_and_light_master_checks_for_masters_that_are_not_loaded() {
        let master_name = "Regular.esp";
        let mut plugin = TestPlugin::new("Light.esm");
        plugin.is_light_plugin = true;
        plugin.masters.push(master_name.to_owned());

        let game = TestGame::new(GameId::TES5SE)
            .with_active_plugin(plugin.name())
            .with_active_plugin(master_name)
            .with_file(master_name);

        assert_eq_empty_slice!(SourcedMessage, validate(&game, &plugin, &metadata()));
    }
}

mod validate_active_plugin_counts {
    use crate::tests::assert_eq_empty_slice;

    use super::*;

    #[test]
    fn should_warn_when_active_plugin_count_limits_are_breached() {
        let counts = ActivePluginCounts {
            full: 256,
            light: 4097,
            medium: 256,
        };

        let mut messages = Vec::new();
        validate_active_plugin_counts(&mut messages, GameId::TES5SE, &counts, false).unwrap();

        let expected: Vec<SourcedMessage> = vec![
            expected_plain(
                MessageType::Warn,
                MessageSource::ActivePluginsCountCheck,
                "You have 256 active full plugins but the game only supports up to 255.",
            ),
            expected_plain(
                MessageType::Warn,
                MessageSource::ActivePluginsCountCheck,
                "You have 4097 active light plugins but the game only supports up to 4096.",
            ),
            expected_plain(
                MessageType::Warn,
                MessageSource::ActivePluginsCountCheck,
                "You have a full plugin and 4097 light plugins sharing the FE load order index. Deactivate a full plugin or your light plugins to avoid potential issues.",
            ),
            expected_plain(
                MessageType::Warn,
                MessageSource::ActivePluginsCountCheck,
                "You have 256 active medium plugins but the game only supports up to 255.",
            ),
            expected_plain(
                MessageType::Warn,
                MessageSource::ActivePluginsCountCheck,
                "You have a full plugin and at least one medium plugin sharing the FD load order index. Deactivate a full plugin or all your medium plugins to avoid potential issues.",
            ),
        ];

        assert_eq!(expected, messages);
    }

    #[test]
    fn should_refer_to_light_plugins_as_small_plugins_for_starfield() {
        let counts = ActivePluginCounts {
            full: 256,
            light: 4097,
            medium: 256,
        };

        let mut messages = Vec::new();
        validate_active_plugin_counts(&mut messages, GameId::Starfield, &counts, false).unwrap();

        let expected: Vec<SourcedMessage> = vec![
            expected_plain(
                MessageType::Warn,
                MessageSource::ActivePluginsCountCheck,
                "You have 256 active full plugins but the game only supports up to 255.",
            ),
            expected_plain(
                MessageType::Warn,
                MessageSource::ActivePluginsCountCheck,
                "You have 4097 active small plugins but the game only supports up to 4096.",
            ),
            expected_plain(
                MessageType::Warn,
                MessageSource::ActivePluginsCountCheck,
                "You have a full plugin and 4097 small plugins sharing the FE load order index. Deactivate a full plugin or your small plugins to avoid potential issues.",
            ),
            expected_plain(
                MessageType::Warn,
                MessageSource::ActivePluginsCountCheck,
                "You have 256 active medium plugins but the game only supports up to 255.",
            ),
            expected_plain(
                MessageType::Warn,
                MessageSource::ActivePluginsCountCheck,
                "You have a full plugin and at least one medium plugin sharing the FD load order index. Deactivate a full plugin or all your medium plugins to avoid potential issues.",
            ),
        ];

        assert_eq!(expected, messages);
    }

    #[test]
    fn should_warn_when_active_full_count_is_between_morrowind_max_and_mwse_max() {
        let mut messages = Vec::new();

        validate_active_plugin_counts(
            &mut messages,
            GameId::TES3,
            &ActivePluginCounts {
                full: 256,
                light: 0,
                medium: 0,
            },
            true,
        )
        .unwrap();

        let expected = vec![expected_plain(
            MessageType::Warn,
            MessageSource::ActivePluginsCountCheck,
            "Do not launch Morrowind without the use of MWSE or it will cause severe damage to your game.",
        )];

        assert_eq!(expected, messages);
    }

    #[test]
    fn should_not_add_message_when_active_full_count_is_below_max() {
        let mut messages = Vec::new();
        validate_active_plugin_counts(
            &mut messages,
            GameId::OpenMW,
            &ActivePluginCounts {
                full: 300,
                light: 0,
                medium: 0,
            },
            false,
        )
        .unwrap();

        assert_eq_empty_slice!(SourcedMessage, messages);
    }
}

mod get_safe_max_active_full_plugins {
    use super::*;

    #[test]
    fn should_be_i32_max_minus_1_for_openmw() {
        let expected = 0x7FFF_FFFE;
        assert_eq!(
            expected,
            get_safe_max_active_full_plugins(GameId::OpenMW, false)
        );
        assert_eq!(
            expected,
            get_safe_max_active_full_plugins(GameId::OpenMW, true)
        );
    }

    #[test]
    fn should_be_1023_for_morrowind_with_mwse() {
        assert_eq!(1023, get_safe_max_active_full_plugins(GameId::TES3, true));
    }
}

mod validate_game_paths {
    use crate::tests::assert_eq_empty_slice;

    use super::*;

    #[test]
    fn should_add_warning_when_data_path_given_does_not_exist() {
        // It should never not exist by the time this function is called, but it
        // appears not to, it might be because it does exist but the path is
        // case-sensitive and was given in the wrong case.
        let temp = tempdir().unwrap();
        let data_path = temp.path().join("MissingData");

        let mut messages = Vec::new();

        validate_game_paths(&mut messages, "Test Game", &data_path, None, true).unwrap();

        let expected = vec![expected_plain(
            MessageType::Warn,
            MessageSource::CaseSensitivePathCheck,
            "Test Game is installed in a case-sensitive location. This may cause issues as the game, mods and LOOT may assume that filesystem paths are not case-sensitive, which is the default on Windows.",
        )];

        assert_eq!(expected, messages);
    }

    #[test]
    fn should_create_game_local_path_if_it_does_not_exist() {
        let temp = tempdir().unwrap();
        let data_path = temp.path().join("MissingData");
        let game_local_path = temp.path().join("MissingLocal");

        let mut messages = Vec::new();

        validate_game_paths(
            &mut messages,
            "Test Game",
            &data_path,
            Some(&game_local_path),
            true,
        )
        .unwrap();

        assert!(game_local_path.exists());
    }

    #[test]
    fn should_create_game_local_path_if_it_does_not_exist_and_warnings_are_disabled() {
        let temp = tempdir().unwrap();
        let data_path = temp.path().join("MissingData");
        let game_local_path = temp.path().join("MissingLocal");

        let mut messages = Vec::new();

        validate_game_paths(
            &mut messages,
            "Test Game",
            &data_path,
            Some(&game_local_path),
            false,
        )
        .unwrap();

        assert!(game_local_path.exists());
    }

    // Assume the tests are running on a case-insensitive filesystem.
    #[cfg(windows)]
    #[test]
    fn should_not_warn_when_data_and_game_local_paths_are_case_insensitive() {
        let temp = tempdir().unwrap();
        let data_path = temp.path().join("Data");
        let game_local_path = temp.path().join("Local");

        std::fs::create_dir_all(&data_path).unwrap();
        std::fs::create_dir_all(&game_local_path).unwrap();

        let mut messages = Vec::new();

        validate_game_paths(
            &mut messages,
            "Test Game",
            &data_path,
            Some(&game_local_path),
            true,
        )
        .unwrap();

        assert_eq_empty_slice!(SourcedMessage, messages);
    }

    // Assume the tests are running on a case-sensitive filesystem.
    #[cfg(target_os = "linux")]
    #[test]
    fn should_warn_when_data_and_game_local_paths_are_case_sensitive() {
        let temp = tempdir().unwrap();
        let data_path = temp.path().join("Data");
        let game_local_path = temp.path().join("Local");

        std::fs::create_dir_all(&data_path).unwrap();
        std::fs::create_dir_all(&game_local_path).unwrap();

        let mut messages = Vec::new();

        validate_game_paths(
            &mut messages,
            "Test Game",
            &data_path,
            Some(&game_local_path),
            true,
        )
        .unwrap();

        let expected = vec![
            expected_plain(
                MessageType::Warn,
                MessageSource::CaseSensitivePathCheck,
                "Test Game is installed in a case-sensitive location. This may cause issues as the game, mods and LOOT may assume that filesystem paths are not case-sensitive, which is the default on Windows.",
            ),
            expected_plain(
                MessageType::Warn,
                MessageSource::CaseSensitivePathCheck,
                "Test Game's local application data is stored in a case-sensitive location. This may cause issues as the game, mods and LOOT may assume that filesystem paths are not case-sensitive, which is the default on Windows.",
            ),
        ];

        assert_eq!(expected, messages);
    }

    // Assume the tests are running on a case-sensitive filesystem.
    #[cfg(target_os = "linux")]
    #[test]
    fn should_not_warn_when_data_and_game_local_paths_are_case_sensitive_and_warnings_are_disabled()
    {
        let temp = tempdir().unwrap();
        let data_path = temp.path().join("Data");
        let game_local_path = temp.path().join("Local");

        std::fs::create_dir_all(&data_path).unwrap();
        std::fs::create_dir_all(&game_local_path).unwrap();

        let mut messages = Vec::new();

        validate_game_paths(
            &mut messages,
            "Test Game",
            &data_path,
            Some(&game_local_path),
            false,
        )
        .unwrap();

        assert_eq_empty_slice!(SourcedMessage, messages);
    }
}
