use std::path::{Path, PathBuf};

use crate::{ffi, wrappers::libloot::TransparentWrapper};

pub mod backup;
pub mod game;
pub mod game_id;
pub mod game_settings;
pub mod groups_graph;
pub mod libloot;
pub mod metadata_revision;
pub mod os;
pub mod settings;

#[expect(
    clippy::vec_box,
    reason = "Simplifies moving GameSettings objects out of the Vec"
)]
pub(crate) fn find_installed_games(
    games_settings: Vec<Box<game_settings::GameSettings>>,
    xbox_gaming_root_paths: &[&str],
    preferred_ui_languages: &[&str],
) -> Vec<Box<game_settings::GameSettings>> {
    let games_settings: Vec<_> = games_settings
        .into_iter()
        .map(loot_rs::GameSettings::from)
        .collect();

    let xbox_paths: Vec<_> = xbox_gaming_root_paths.iter().map(Path::new).collect();

    loot_rs::find_installed_games(games_settings, &xbox_paths, preferred_ui_languages)
        .into_iter()
        .map(game_settings::GameSettings::from)
        .map(Box::new)
        .collect()
}

pub fn is_installed(
    game_id: ffi::GameId,
    game_folder_name: &str,
    master_filename: &str,
    game_path: &str,
) -> bool {
    loot_rs::is_installed(
        game_id.into(),
        game_folder_name,
        master_filename,
        Path::new(game_path),
    )
}

#[expect(
    clippy::vec_box,
    reason = "The Vertex objects are only available boxed, and C++ can't store &Vertex in Vec."
)]
pub fn describe_cycle(cycle: Vec<Box<libloot::Vertex>>) -> String {
    let vertexes: Vec<_> = cycle
        .into_iter()
        .map(loot_rs::libloot::Vertex::from)
        .collect();
    loot_rs::describe_cycle(&vertexes)
}

pub fn find_removed_plugin_names<'a>(
    plugin_names_before: &[&'a str],
    plugin_names_after: &[&str],
) -> Vec<&'a str> {
    loot_rs::find_removed_plugin_names(plugin_names_before, plugin_names_after)
        .into_iter()
        .copied()
        .collect()
}

pub fn read_bash_tags_file(
    data_path: &str,
    plugin_name: &str,
) -> Result<Vec<libloot::Tag>, loot_rs::Error> {
    Ok(
        loot_rs::read_bash_tags_file(Path::new(data_path), plugin_name)?
            .into_iter()
            .map(libloot::Tag::from)
            .collect(),
    )
}

#[expect(
    clippy::vec_box,
    reason = "The Tag objects are only available boxed, and C++ can't store &Tag in Vec."
)]
pub fn get_tag_conflicts(
    tags1: Vec<Box<libloot::Tag>>,
    tags2: Vec<Box<libloot::Tag>>,
) -> Vec<String> {
    let tags1: Vec<_> = tags1
        .into_iter()
        .map(loot_rs::libloot::metadata::Tag::from)
        .collect();
    let tags2: Vec<_> = tags2
        .into_iter()
        .map(loot_rs::libloot::metadata::Tag::from)
        .collect();

    loot_rs::get_tag_conflicts(&tags1, &tags2)
}

pub fn has_plugin_file_extension(game_id: ffi::GameId, filename: &str) -> bool {
    loot_rs::has_plugin_file_extension(game_id.into(), filename)
}

pub fn resolve_game_file_path(
    game_id: ffi::GameId,
    external_data_paths: &[&str],
    data_path: &str,
    filename: &str,
) -> String {
    let external_data_paths: Vec<_> = external_data_paths.iter().map(PathBuf::from).collect();
    loot_rs::resolve_game_file_path(
        game_id.into(),
        external_data_paths.as_slice(),
        Path::new(data_path),
        filename,
    )
    .map_or_default(|p| p.to_string_lossy().into_owned())
}

pub fn is_official_plugin(game_id: ffi::GameId, plugin_name: &str) -> bool {
    loot_rs::is_official_plugin(game_id.into(), plugin_name)
}

pub fn init_loot_game_folder(
    loot_data_path: &str,
    settings: &game_settings::GameSettings,
) -> Result<(), loot_rs::Error> {
    loot_rs::init_loot_game_folder(Path::new(loot_data_path), settings.as_ref())
}

pub fn get_loot_game_path(loot_data_path: &str, game_loot_folder_name: &str) -> String {
    loot_rs::get_loot_game_path(Path::new(loot_data_path), game_loot_folder_name)
        .to_string_lossy()
        .into_owned()
}

impl From<loot_rs::SourcedMessage> for ffi::SourcedMessage {
    fn from(value: loot_rs::SourcedMessage) -> Self {
        ffi::SourcedMessage {
            message_type: value.message_type.into(),
            source: value.source.into(),
            text: value.text.clone(),
        }
    }
}

impl From<ffi::SourcedMessage> for loot_rs::SourcedMessage {
    fn from(value: ffi::SourcedMessage) -> Self {
        #[expect(clippy::expect_used)]
        loot_rs::SourcedMessage {
            message_type: value
                .message_type
                .try_into()
                .expect("there should be no mismatch between message type enums"),
            source: value.source.into(),
            text: value.text.clone(),
        }
    }
}

impl From<loot_rs::MessageSource> for ffi::MessageSource {
    fn from(value: loot_rs::MessageSource) -> Self {
        use loot_rs::MessageSource;

        match value {
            MessageSource::MessageMetadata => Self::messageMetadata,
            MessageSource::RequirementMetadata => Self::requirementMetadata,
            MessageSource::IncompatibilityMetadata => Self::incompatibilityMetadata,
            MessageSource::CleaningMetadata => Self::cleaningMetadata,
            MessageSource::MissingMaster => Self::missingMaster,
            MessageSource::InactiveMaster => Self::inactiveMaster,
            MessageSource::LightPluginRequiresNonMaster => Self::lightPluginRequiresNonMaster,
            MessageSource::InvalidLightPlugin => Self::invalidLightPlugin,
            MessageSource::InvalidUpdatePlugin => Self::invalidUpdatePlugin,
            MessageSource::InvalidHeaderVersion => Self::invalidHeaderVersion,
            MessageSource::MissingGroup => Self::missingGroup,
            MessageSource::BashTagsOverride => Self::bashTagsOverride,
            MessageSource::Init => Self::init,
            MessageSource::AutoSortCancellation => Self::autoSortCancellation,
            MessageSource::UpdateCheck => Self::updateCheck,
            MessageSource::LoadLoadOrderStateFailed => Self::loadLoadOrderStateFailed,
            MessageSource::UnsortedLoadOrderCheck => Self::unsortedLoadOrderCheck,
            MessageSource::ActivePluginsCountCheck => Self::activePluginsCountCheck,
            MessageSource::RemovedPluginsCheck => Self::removedPluginsCheck,
            MessageSource::CaseSensitivePathCheck => Self::caseSensitivePathCheck,
            MessageSource::SelfMaster => Self::selfMaster,
            MessageSource::LightPluginNotSupported => Self::lightPluginNotSupported,
            MessageSource::InvalidMediumPlugin => Self::invalidMediumPlugin,
            MessageSource::BlueprintMasterMaster => Self::blueprintMasterMaster,
            MessageSource::BlueprintNonMaster => Self::blueprintNonMaster,
            MessageSource::BlueprintShipsNonEsm => Self::blueprintShipsNonEsm,
            MessageSource::BlueprintShipsNonBlueprint => Self::blueprintShipsNonBlueprint,
            MessageSource::RecoveredGroup => Self::recoveredGroup,
            MessageSource::RecoveredGroupDetected => Self::recoveredGroupDetected,
            MessageSource::CyclicInteraction => Self::cyclicInteraction,
            MessageSource::ConditionEvalFailed => Self::conditionEvalFailed,
            MessageSource::ParsingMetadataFailed => Self::parsingMetadataFailed,
        }
    }
}

impl From<ffi::MessageSource> for loot_rs::MessageSource {
    fn from(value: ffi::MessageSource) -> Self {
        match value {
            ffi::MessageSource::messageMetadata => Self::MessageMetadata,
            ffi::MessageSource::requirementMetadata => Self::RequirementMetadata,
            ffi::MessageSource::incompatibilityMetadata => Self::IncompatibilityMetadata,
            ffi::MessageSource::cleaningMetadata => Self::CleaningMetadata,
            ffi::MessageSource::missingMaster => Self::MissingMaster,
            ffi::MessageSource::inactiveMaster => Self::InactiveMaster,
            ffi::MessageSource::lightPluginRequiresNonMaster => Self::LightPluginRequiresNonMaster,
            ffi::MessageSource::invalidLightPlugin => Self::InvalidLightPlugin,
            ffi::MessageSource::invalidUpdatePlugin => Self::InvalidUpdatePlugin,
            ffi::MessageSource::invalidHeaderVersion => Self::InvalidHeaderVersion,
            ffi::MessageSource::missingGroup => Self::MissingGroup,
            ffi::MessageSource::bashTagsOverride => Self::BashTagsOverride,
            ffi::MessageSource::init => Self::Init,
            ffi::MessageSource::autoSortCancellation => Self::AutoSortCancellation,
            ffi::MessageSource::updateCheck => Self::UpdateCheck,
            ffi::MessageSource::loadLoadOrderStateFailed => Self::LoadLoadOrderStateFailed,
            ffi::MessageSource::unsortedLoadOrderCheck => Self::UnsortedLoadOrderCheck,
            ffi::MessageSource::activePluginsCountCheck => Self::ActivePluginsCountCheck,
            ffi::MessageSource::removedPluginsCheck => Self::RemovedPluginsCheck,
            ffi::MessageSource::caseSensitivePathCheck => Self::CaseSensitivePathCheck,
            ffi::MessageSource::selfMaster => Self::SelfMaster,
            ffi::MessageSource::lightPluginNotSupported => Self::LightPluginNotSupported,
            ffi::MessageSource::invalidMediumPlugin => Self::InvalidMediumPlugin,
            ffi::MessageSource::blueprintMasterMaster => Self::BlueprintMasterMaster,
            ffi::MessageSource::blueprintNonMaster => Self::BlueprintNonMaster,
            ffi::MessageSource::blueprintShipsNonEsm => Self::BlueprintShipsNonEsm,
            ffi::MessageSource::blueprintShipsNonBlueprint => Self::BlueprintShipsNonBlueprint,
            ffi::MessageSource::recoveredGroup => Self::RecoveredGroup,
            ffi::MessageSource::recoveredGroupDetected => Self::RecoveredGroupDetected,
            ffi::MessageSource::cyclicInteraction => Self::CyclicInteraction,
            ffi::MessageSource::conditionEvalFailed => Self::ConditionEvalFailed,
            ffi::MessageSource::parsingMetadataFailed => Self::ParsingMetadataFailed,
            #[expect(
                clippy::unreachable,
                reason = "The codebase should be in sync with itself."
            )]
            _ => unreachable!("invalid CXX MessageSource value"),
        }
    }
}

#[expect(
    clippy::vec_box,
    reason = "The Message objects are only available boxed, and C++ can't store &Message in Vec."
)]
pub fn to_sourced_messages(
    messages: Vec<Box<libloot::Message>>,
    source: ffi::MessageSource,
    language: &str,
) -> Vec<ffi::SourcedMessage> {
    let messages: Vec<_> = messages
        .into_iter()
        .map(loot_rs::libloot::metadata::Message::from)
        .collect();

    loot_rs::to_sourced_messages(&messages, source.into(), language)
        .into_iter()
        .map(ffi::SourcedMessage::from)
        .collect()
}

pub fn create_dirty_edits_warning(
    cleaning_data: &libloot::PluginCleaningData,
    language: &str,
) -> Result<ffi::SourcedMessage, loot_rs::Error> {
    let cleaning_data = TransparentWrapper::unwrap_ref(cleaning_data);
    loot_rs::create_dirty_edits_warning(cleaning_data, language).map(ffi::SourcedMessage::from)
}
