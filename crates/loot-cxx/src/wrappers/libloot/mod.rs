mod database;
mod metadata;
mod plugin;

pub use database::{Vertex, new_vertex};
pub(crate) use loot_rs::libloot::{libloot_revision, libloot_version};
pub(crate) use metadata::{
    File, Filename, Group, Location, Message, MessageContent, PluginCleaningData, PluginMetadata,
    Tag, TransparentWrapper, group_default_name, message_content_default_language,
    multilingual_message, new_file, new_filename, new_group, new_location, new_message,
    new_message_content, new_plugin_cleaning_data, new_plugin_metadata, new_tag,
    select_message_content,
};
pub use plugin::Plugin;

use crate::EmptyOptionalError;

type VerboseError = Box<dyn std::error::Error>;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct UnsupportedEnumValueError;

impl std::fmt::Display for UnsupportedEnumValueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Enum value is unsupported")
    }
}

impl std::error::Error for UnsupportedEnumValueError {}

#[derive(Debug)]
pub struct Optional<T>(Option<T>);

impl<T> Optional<T> {
    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }

    pub fn as_ref(&self) -> Result<&T, EmptyOptionalError> {
        match &self.0 {
            Some(t) => Ok(t),
            None => Err(EmptyOptionalError),
        }
    }
}

impl<T> From<Option<T>> for Optional<T> {
    fn from(value: Option<T>) -> Self {
        Self(value)
    }
}

pub type OptionalPlugin = Optional<Plugin>;

pub type OptionalPluginMetadata = Optional<PluginMetadata>;

pub type OptionalCrc = Optional<u32>;
