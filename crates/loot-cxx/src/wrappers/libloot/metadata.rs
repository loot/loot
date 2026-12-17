use loot_rs::libloot;

use delegate::delegate;

use crate::{
    ffi::{MessageType, OptionalMessageContentRef, TagSuggestion},
    wrappers::libloot::{UnsupportedEnumValueError, VerboseError},
};

/// # Safety
///
/// Only implement this on structs that are #[repr(transparent)] and that have a
/// single field.
pub unsafe trait TransparentWrapper {
    type Wrapped;

    fn wrap_ref(value: &Self::Wrapped) -> &Self
    where
        Self: Sized,
    {
        let v: *const Self::Wrapped = value;
        // SAFETY: Reinterpreting the pointer of a transparent wrapper to the type it wraps is safe.
        unsafe {
            let v: *const Self = v.cast();
            &*v
        }
    }

    fn unwrap_ref(value: &Self) -> &Self::Wrapped
    where
        Self: Sized,
    {
        let v: *const Self = value;
        // SAFETY: Reinterpreting the pointer of a transparent wrapper to the type it wraps is safe.
        unsafe {
            let v: *const Self::Wrapped = v.cast();
            &*v
        }
    }

    fn wrap_mut_ref(value: &mut Self::Wrapped) -> &mut Self
    where
        Self: Sized,
    {
        let v: *mut Self::Wrapped = value;
        // SAFETY: Reinterpreting the pointer of a transparent wrapper to the type it wraps is safe.
        unsafe {
            let v: *mut Self = v.cast();
            &mut *v
        }
    }

    fn wrap_slice(slice: &[Self::Wrapped]) -> &[Self]
    where
        Self: Sized,
    {
        // SAFETY: This is safe because a transparent wrapper is the same in memory as the type it wraps.
        unsafe { std::slice::from_raw_parts(slice.as_ptr().cast(), slice.len()) }
    }

    fn unwrap_slice(slice: &[Self]) -> &[Self::Wrapped]
    where
        Self: Sized,
    {
        // SAFETY: This is safe because a transparent wrapper is the same in memory as the type it wraps.
        unsafe { std::slice::from_raw_parts(slice.as_ptr().cast(), slice.len()) }
    }
}

impl From<libloot::metadata::MessageType> for MessageType {
    fn from(value: libloot::metadata::MessageType) -> Self {
        match value {
            libloot::metadata::MessageType::Say => MessageType::Say,
            libloot::metadata::MessageType::Warn => MessageType::Warn,
            libloot::metadata::MessageType::Error => MessageType::Error,
        }
    }
}

impl TryFrom<MessageType> for libloot::metadata::MessageType {
    type Error = UnsupportedEnumValueError;

    fn try_from(value: MessageType) -> Result<Self, UnsupportedEnumValueError> {
        match value {
            MessageType::Say => Ok(libloot::metadata::MessageType::Say),
            MessageType::Warn => Ok(libloot::metadata::MessageType::Warn),
            MessageType::Error => Ok(libloot::metadata::MessageType::Error),
            _ => Err(UnsupportedEnumValueError),
        }
    }
}

#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct MessageContent(libloot::metadata::MessageContent);

#[expect(
    clippy::unnecessary_box_returns,
    reason = "MessageContent is an opaque type in CXX, it needs to be boxed."
)]
pub fn new_message_content(text: String, language: &str) -> Box<MessageContent> {
    let mut content = libloot::metadata::MessageContent::new(text);

    if !language.is_empty() {
        content = content.with_language(language.to_owned());
    }

    Box::new(MessageContent(content))
}

pub fn message_content_default_language() -> &'static str {
    libloot::metadata::MessageContent::DEFAULT_LANGUAGE
}

impl MessageContent {
    pub fn boxed_clone(&self) -> Box<Self> {
        Box::new(Self(self.0.clone()))
    }

    delegate! {
        to self.0 {
            pub fn text(&self) -> &str;

            pub fn language(&self) -> &str;
        }
    }
}

// SAFETY: MessageContent has #[repr(transparent)]
unsafe impl TransparentWrapper for MessageContent {
    type Wrapped = libloot::metadata::MessageContent;
}

impl From<MessageContent> for libloot::metadata::MessageContent {
    fn from(value: MessageContent) -> Self {
        value.0
    }
}

impl From<Box<MessageContent>> for libloot::metadata::MessageContent {
    fn from(value: Box<MessageContent>) -> Self {
        value.0
    }
}

pub fn select_message_content(
    contents: &[MessageContent],
    language: &str,
) -> OptionalMessageContentRef {
    let option =
        libloot::metadata::select_message_content(MessageContent::unwrap_slice(contents), language);

    option.map(MessageContent::wrap_ref).into()
}

#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct Message(libloot::metadata::Message);

pub fn new_message(
    message_type: MessageType,
    content: String,
    condition: &str,
) -> Result<Box<Message>, VerboseError> {
    let mut message = libloot::metadata::Message::new(message_type.try_into()?, content);

    if !condition.is_empty() {
        message = message.with_condition(condition.to_owned());
    }

    Ok(Box::new(Message(message)))
}

#[expect(
    clippy::vec_box,
    reason = "MessageContent is an opaque type to C++ so needs to be held in a Box."
)]
pub fn multilingual_message(
    message_type: MessageType,
    contents: Vec<Box<MessageContent>>,
    condition: &str,
) -> Result<Box<Message>, VerboseError> {
    let contents = to_vec_of_unwrapped(contents);

    let mut message = libloot::metadata::Message::multilingual(message_type.try_into()?, contents)?;

    if !condition.is_empty() {
        message = message.with_condition(condition.to_owned());
    }

    Ok(Box::new(Message(message)))
}

impl Message {
    pub fn condition(&self) -> &str {
        self.0.condition().unwrap_or("")
    }

    pub fn content(&self) -> &[MessageContent] {
        MessageContent::wrap_slice(self.0.content())
    }

    pub fn boxed_clone(&self) -> Box<Self> {
        Box::new(Self(self.0.clone()))
    }

    delegate! {
        to self.0 {
            #[into]
            pub fn message_type(&self) -> MessageType;
        }
    }
}

// SAFETY: Message has #[repr(transparent)]
unsafe impl TransparentWrapper for Message {
    type Wrapped = libloot::metadata::Message;
}

impl From<libloot::metadata::Message> for Message {
    fn from(value: libloot::metadata::Message) -> Self {
        Self(value)
    }
}

impl From<Box<Message>> for libloot::metadata::Message {
    fn from(value: Box<Message>) -> Self {
        value.0
    }
}

#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct Tag(libloot::metadata::Tag);

pub fn new_tag(
    name: String,
    suggestion: TagSuggestion,
    condition: &str,
) -> Result<Box<Tag>, VerboseError> {
    let mut tag = libloot::metadata::Tag::new(name, suggestion.try_into()?);

    if !condition.is_empty() {
        tag = tag.with_condition(condition.to_owned());
    }

    Ok(Box::new(Tag(tag)))
}

impl Tag {
    pub fn condition(&self) -> &str {
        self.0.condition().unwrap_or("")
    }

    pub fn boxed_clone(&self) -> Box<Self> {
        Box::new(Self(self.0.clone()))
    }

    delegate! {
        to self.0 {
            pub fn name(&self) -> &str;

            pub fn is_addition(&self) -> bool;
        }
    }
}

// SAFETY: Tag has #[repr(transparent)]
unsafe impl TransparentWrapper for Tag {
    type Wrapped = libloot::metadata::Tag;
}

impl From<Box<Tag>> for libloot::metadata::Tag {
    fn from(value: Box<Tag>) -> Self {
        value.0
    }
}

impl From<libloot::metadata::Tag> for Tag {
    fn from(value: libloot::metadata::Tag) -> Self {
        Tag(value)
    }
}

impl TryFrom<TagSuggestion> for libloot::metadata::TagSuggestion {
    type Error = UnsupportedEnumValueError;

    fn try_from(value: TagSuggestion) -> Result<Self, Self::Error> {
        match value {
            TagSuggestion::Addition => Ok(libloot::metadata::TagSuggestion::Addition),
            TagSuggestion::Removal => Ok(libloot::metadata::TagSuggestion::Removal),
            _ => Err(UnsupportedEnumValueError),
        }
    }
}

#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct PluginCleaningData(libloot::metadata::PluginCleaningData);

#[expect(
    clippy::vec_box,
    reason = "PluginCleaningData is an opaque type to C++ so needs to be held in a Box."
)]
pub fn new_plugin_cleaning_data(
    crc: u32,
    cleaning_utility: String,
    detail: Vec<Box<MessageContent>>,
    itm_count: u32,
    deleted_reference_count: u32,
    deleted_navmesh_count: u32,
    condition: String,
) -> Result<Box<PluginCleaningData>, VerboseError> {
    let mut data = libloot::metadata::PluginCleaningData::new(crc, cleaning_utility)
        .with_itm_count(itm_count)
        .with_deleted_reference_count(deleted_reference_count)
        .with_deleted_navmesh_count(deleted_navmesh_count);

    if !detail.is_empty() {
        data = data.with_detail(to_vec_of_unwrapped(detail))?;
    }

    if !condition.is_empty() {
        data = data.with_condition(condition);
    }

    Ok(Box::new(PluginCleaningData(data)))
}

impl PluginCleaningData {
    pub fn detail(&self) -> &[MessageContent] {
        MessageContent::wrap_slice(self.0.detail())
    }

    pub fn condition(&self) -> &str {
        self.0.condition().unwrap_or("")
    }

    pub fn boxed_clone(&self) -> Box<Self> {
        Box::new(Self(self.0.clone()))
    }

    delegate! {
        to self.0 {
            pub fn crc(&self) -> u32;

            pub fn itm_count(&self) -> u32;

            pub fn deleted_reference_count(&self) -> u32;

            pub fn deleted_navmesh_count(&self) -> u32;

            pub fn cleaning_utility(&self) -> &str;
        }
    }
}

// SAFETY: PluginCleaningData has #[repr(transparent)]
unsafe impl TransparentWrapper for PluginCleaningData {
    type Wrapped = libloot::metadata::PluginCleaningData;
}

impl From<Box<PluginCleaningData>> for libloot::metadata::PluginCleaningData {
    fn from(value: Box<PluginCleaningData>) -> Self {
        value.0
    }
}

fn to_vec_of_unwrapped<T: Clone, U: From<Box<T>>>(vec: Vec<Box<T>>) -> Vec<U> {
    vec.into_iter().map(Into::into).collect()
}
