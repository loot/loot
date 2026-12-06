#![cfg_attr(test, allow(clippy::non_ascii_literal, clippy::unwrap_used,))]

mod encoding;
mod gettext;
mod str;

pub use encoding::{from_windows_1252, to_windows_1252};
pub use gettext::{set_up_translations, translate, translate_with_plural};
pub use str::{
    contains, contains_ignore_ascii_case, ends_with, ends_with_ignore_ascii_case, join,
    replace_all, split, starts_with, starts_with_ignore_ascii_case, to_lowercase, to_uppercase,
    trim_ascii_whitespace,
};

pub type Error = Box<dyn std::error::Error>;
