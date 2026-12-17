mod database;
mod metadata;

pub use database::{Vertex, new_vertex};
pub use metadata::{
    Message, MessageContent, PluginCleaningData, Tag, TransparentWrapper,
    message_content_default_language, multilingual_message, new_message, new_message_content,
    new_plugin_cleaning_data, new_tag,
};

type VerboseError = Box<dyn std::error::Error>;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct UnsupportedEnumValueError;

impl std::fmt::Display for UnsupportedEnumValueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Enum value is unsupported")
    }
}

impl std::error::Error for UnsupportedEnumValueError {}
