#![allow(unsafe_code)]

use loot_rs::{
    contains, contains_ignore_ascii_case, ends_with, ends_with_ignore_ascii_case,
    from_windows_1252, join, replace_all, split, starts_with, starts_with_ignore_ascii_case,
    to_lowercase, to_uppercase, to_windows_1252, trim_ascii_whitespace,
};

#[allow(clippy::allow_attributes, clippy::multiple_unsafe_ops_per_block)]
#[cxx::bridge(namespace = "loot::rust")]
mod ffi {
    extern "Rust" {
        fn to_windows_1252(text: &str) -> Result<Vec<u8>>;

        fn from_windows_1252(text: &[u8]) -> String;

        fn join(parts: &[&str], separator: &str) -> String;

        unsafe fn split<'a>(text: &'a str, split_on: &str) -> Vec<&'a str>;

        fn starts_with(text: &str, prefix: &str) -> bool;

        fn starts_with_ignore_ascii_case(text: &str, prefix: &str) -> bool;

        fn ends_with(text: &str, suffix: &str) -> bool;

        fn ends_with_ignore_ascii_case(text: &str, suffix: &str) -> bool;

        fn contains(text: &str, needle: &str) -> bool;

        fn contains_ignore_ascii_case(text: &str, needle: &str) -> bool;

        fn replace_all(haystack: &str, needle: &str, replacement: &str) -> String;

        fn trim_ascii_whitespace(text: &str) -> &str;

        fn to_lowercase(text: &str) -> String;

        fn to_uppercase(text: &str) -> String;
    }
}
