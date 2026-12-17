use loot_rs::libloot;

use delegate::delegate;

use crate::{
    ffi::TagSuggestion,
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
