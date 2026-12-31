use std::sync::LazyLock;

use libloot::metadata::{Message, MessageType, select_message_content};
use regex::Regex;

// As defined by <https://github.github.com/gfm/#ascii-punctuation-character>.
#[expect(clippy::expect_used)]
static ASCII_PUNCTUATION_CHARACTERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("([!\"#$%&'()*+,\\-./:;<=>?@\\[\\\\\\]^_`{|}~])")
        .expect("hardcoded regex should be valid")
});

#[expect(clippy::exhaustive_enums)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MessageSource {
    MessageMetadata,
    RequirementMetadata,
    IncompatibilityMetadata,
    CleaningMetadata,
    MissingMaster,
    InactiveMaster,
    LightPluginRequiresNonMaster,
    InvalidLightPlugin,
    InvalidUpdatePlugin,
    InvalidHeaderVersion,
    MissingGroup,
    BashTagsOverride,
    Init,
    AutoSortCancellation,
    UpdateCheck,
    LoadLoadOrderStateFailed,
    UnsortedLoadOrderCheck,
    ActivePluginsCountCheck,
    RemovedPluginsCheck,
    CaseSensitivePathCheck,
    SelfMaster,
    LightPluginNotSupported,
    InvalidMediumPlugin,
    BlueprintMasterMaster,
    BlueprintNonMaster,
    BlueprintShipsNonEsm,
    BlueprintShipsNonBlueprint,
    RecoveredGroup,
    RecoveredGroupDetected,
    CyclicInteraction,
    ConditionEvalFailed,
    ParsingMetadataFailed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SourcedMessage {
    pub message_type: MessageType,
    pub source: MessageSource,
    pub text: String,
}

impl SourcedMessage {
    #[must_use]
    pub fn from_plain_text(message_type: MessageType, source: MessageSource, text: &str) -> Self {
        let text = escape_markdown_ascii_punctuation(text);
        Self {
            message_type,
            source,
            text,
        }
    }

    pub(crate) fn from_formatted_text(
        message_type: MessageType,
        source: MessageSource,
        text: String,
    ) -> Self {
        Self {
            message_type,
            source,
            text,
        }
    }
}

#[must_use]
pub(crate) fn to_sourced_messages(
    messages: &[Message],
    source: MessageSource,
    language: &str,
) -> Vec<SourcedMessage> {
    messages
        .iter()
        .filter_map(|m| {
            select_message_content(m.content(), language).map(|c| SourcedMessage {
                message_type: m.message_type(),
                source,
                text: c.text().to_owned(),
            })
        })
        .collect()
}

pub fn escape_markdown_ascii_punctuation(text: &str) -> String {
    ASCII_PUNCTUATION_CHARACTERS
        .replace_all(text, "\\$1")
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sourced_message_from_plain_text_should_escape_markdown_special_characters() {
        let message = SourcedMessage::from_plain_text(
            MessageType::Say,
            MessageSource::Init,
            "normal text\\`*_{}[]()#+-.!",
        );

        assert_eq!(r"normal text\\\`\*\_\{\}\[\]\(\)\#\+\-\.\!", message.text);
    }

    mod escape_markdown_ascii_punctuation {
        use super::*;

        #[test]
        fn should_escape_backslash() {
            assert_eq!("\\\\", escape_markdown_ascii_punctuation("\\"));
        }

        #[test]
        fn should_escape_backtick() {
            assert_eq!("\\`", escape_markdown_ascii_punctuation("`"));
        }

        #[test]
        fn should_escape_asterisk() {
            assert_eq!("\\*", escape_markdown_ascii_punctuation("*"));
        }

        #[test]
        fn should_escape_underscore() {
            assert_eq!("\\_", escape_markdown_ascii_punctuation("_"));
        }

        #[test]
        fn should_escape_curly_braces() {
            assert_eq!("\\{", escape_markdown_ascii_punctuation("{"));
            assert_eq!("\\}", escape_markdown_ascii_punctuation("}"));
        }

        #[test]
        fn should_escape_square_brackets() {
            assert_eq!("\\[", escape_markdown_ascii_punctuation("["));
            assert_eq!("\\]", escape_markdown_ascii_punctuation("]"));
        }

        #[test]
        fn should_escape_parentheses() {
            assert_eq!("\\(", escape_markdown_ascii_punctuation("("));
            assert_eq!("\\)", escape_markdown_ascii_punctuation(")"));
        }

        #[test]
        fn should_escape_hash() {
            assert_eq!("\\#", escape_markdown_ascii_punctuation("#"));
        }

        #[test]
        fn should_escape_plus() {
            assert_eq!("\\+", escape_markdown_ascii_punctuation("+"));
        }

        #[test]
        fn should_escape_hyphen() {
            assert_eq!("\\-", escape_markdown_ascii_punctuation("-"));
        }

        #[test]
        fn should_escape_period() {
            assert_eq!("\\.", escape_markdown_ascii_punctuation("."));
        }

        #[test]
        fn should_escape_exclamation_mark() {
            assert_eq!("\\!", escape_markdown_ascii_punctuation("!"));
        }
    }

    mod to_sourced_messages {
        use libloot::metadata::MessageContent;

        use super::*;

        #[test]
        fn should_skip_messages_without_content_in_the_given_language() {
            let messages = vec![
                Message::multilingual(
                    MessageType::Say,
                    vec![
                        MessageContent::new("1_en".to_owned()),
                        MessageContent::new("1_fr".to_owned()).with_language("fr".to_owned()),
                    ],
                )
                .unwrap(),
                Message::multilingual(MessageType::Warn, Vec::new()).unwrap(),
                Message::multilingual(
                    MessageType::Error,
                    vec![
                        MessageContent::new("3_en".to_owned()),
                        MessageContent::new("3_fr".to_owned()).with_language("fr".to_owned()),
                    ],
                )
                .unwrap(),
            ];

            let sourced_messages = to_sourced_messages(&messages, MessageSource::Init, "fr");

            assert_eq!(2, sourced_messages.len());
            assert_eq!(MessageType::Say, sourced_messages[0].message_type);
            assert_eq!(MessageSource::Init, sourced_messages[0].source);
            assert_eq!("1_fr", sourced_messages[0].text);
            assert_eq!(MessageType::Error, sourced_messages[1].message_type);
            assert_eq!(MessageSource::Init, sourced_messages[1].source);
            assert_eq!("3_fr", sourced_messages[1].text);
        }
    }
}
