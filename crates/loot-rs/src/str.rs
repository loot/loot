#[must_use]
pub fn join(parts: &[&str], separator: &str) -> String {
    parts.join(separator)
}

#[must_use]
pub fn split<'a>(text: &'a str, split_on: &str) -> Vec<&'a str> {
    text.split(split_on).collect()
}

#[must_use]
pub fn starts_with(text: &str, prefix: &str) -> bool {
    text.starts_with(prefix)
}

#[must_use]
pub fn starts_with_ignore_ascii_case(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(prefix))
}

#[must_use]
pub fn ends_with(text: &str, suffix: &str) -> bool {
    text.ends_with(suffix)
}

#[must_use]
pub fn ends_with_ignore_ascii_case(text: &str, suffix: &str) -> bool {
    if suffix.len() > text.len() {
        return false;
    }

    text.get(text.len() - suffix.len()..)
        .is_some_and(|s| s.eq_ignore_ascii_case(suffix))
}

#[must_use]
pub fn contains(text: &str, needle: &str) -> bool {
    text.contains(needle)
}

#[must_use]
pub fn contains_ignore_ascii_case(text: &str, needle: &str) -> bool {
    text.to_ascii_lowercase()
        .contains(&needle.to_ascii_lowercase())
}

#[must_use]
pub fn replace_all(haystack: &str, needle: &str, replacement: &str) -> String {
    haystack.replace(needle, replacement)
}

#[must_use]
pub fn trim_ascii_whitespace(text: &str) -> &str {
    text.trim_ascii()
}

#[must_use]
pub fn to_lowercase(text: &str) -> String {
    text.to_lowercase()
}

#[must_use]
pub fn to_uppercase(text: &str) -> String {
    text.to_uppercase()
}

#[expect(
    clippy::non_ascii_literal,
    reason = "The tests are easier to understand when using the literals"
)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_concatenates_parts_with_separator() {
        assert_eq!(
            join(&["alpha", "beta", "gamma"], ", "),
            "alpha, beta, gamma",
            "join should concatenate every part"
        );
        assert_eq!(
            join(&[], ", "),
            "",
            "joining no parts should produce an empty string"
        );
        assert_eq!(
            join(&["alpha"], ", "),
            "alpha",
            "joining one part should return it unchanged"
        );
        assert_eq!(
            join(&["alpha", "", "gamma"], "-"),
            "alpha--gamma",
            "empty parts should remain in the result"
        );
    }

    #[test]
    fn split_divides_text_on_each_occurrence() {
        assert_eq!(
            split("alpha,beta,gamma", ","),
            vec!["alpha", "beta", "gamma"],
            "split should return all parts"
        );
        assert_eq!(
            split("alpha", ","),
            vec!["alpha"],
            "text without the separator should remain intact"
        );
        assert_eq!(
            split("", ","),
            vec![""],
            "Rust should return one empty part for an empty string"
        );
        assert_eq!(
            split("a--b--c", "--"),
            vec!["a", "b", "c"],
            "split should accept a multi-character separator"
        );
    }

    #[test]
    fn starts_with_checks_exact_prefix() {
        assert!(
            starts_with("LOOT", "LO"),
            "matching prefix should be accepted"
        );
        assert!(
            !starts_with("LOOT", "loot"),
            "prefix comparison should be case-sensitive"
        );
        assert!(
            !starts_with("LO", "LOOT"),
            "a longer prefix should not match"
        );
        assert!(
            starts_with("", ""),
            "an empty string should start with an empty prefix"
        );
    }

    #[test]
    fn starts_with_ignore_ascii_case_checks_ascii_prefix() {
        assert!(
            starts_with_ignore_ascii_case("LOOT", "lo"),
            "lowercase prefix should match uppercase text"
        );
        assert!(
            starts_with_ignore_ascii_case("loot", "LO"),
            "uppercase prefix should match lowercase text"
        );
        assert!(
            !starts_with_ignore_ascii_case("LOOT", "LOOTLOOT"),
            "a longer prefix should not match"
        );
        assert!(
            !starts_with_ignore_ascii_case("éLOOT", "E"),
            "non-ASCII text should not be folded"
        );
    }

    #[test]
    fn ends_with_checks_exact_suffix() {
        assert!(
            ends_with("LOOT", "OT"),
            "matching suffix should be accepted"
        );
        assert!(
            !ends_with("LOOT", "ot"),
            "suffix comparison should be case-sensitive"
        );
        assert!(!ends_with("OT", "LOOT"), "a longer suffix should not match");
        assert!(
            ends_with("", ""),
            "an empty string should end with an empty suffix"
        );
    }

    #[test]
    fn ends_with_ignore_ascii_case_checks_ascii_suffix() {
        assert!(
            ends_with_ignore_ascii_case("LOOT", "ot"),
            "lowercase suffix should match uppercase text"
        );
        assert!(
            ends_with_ignore_ascii_case("loot", "OT"),
            "uppercase suffix should match lowercase text"
        );
        assert!(
            !ends_with_ignore_ascii_case("OT", "loot"),
            "a longer suffix should not match"
        );
        assert!(
            !ends_with_ignore_ascii_case("LOOTé", "E"),
            "non-ASCII text should not be folded"
        );
    }

    #[test]
    fn contains_checks_exact_substring() {
        assert!(
            contains("alpha beta", "pha"),
            "matching substring should be accepted"
        );
        assert!(
            !contains("alpha beta", "PHA"),
            "substring comparison should be case-sensitive"
        );
        assert!(
            contains("alpha", ""),
            "an empty substring should be contained"
        );
        assert!(
            !contains("alpha", "alphabet"),
            "a longer needle should not be contained"
        );
    }

    #[test]
    fn contains_ignore_ascii_case_checks_ascii_substring() {
        assert!(
            contains_ignore_ascii_case("Alpha Beta", "PHa Be"),
            "mixed-case substring should match"
        );
        assert!(
            !contains_ignore_ascii_case("Alpha", "betamax"),
            "a missing substring should not match"
        );
        assert!(
            contains_ignore_ascii_case("Alpha", ""),
            "an empty substring should be contained"
        );
        assert!(
            !contains_ignore_ascii_case("Älpha", "ä"),
            "non-ASCII letters should not be folded"
        );
    }

    #[test]
    fn replace_all_replaces_every_occurrence() {
        assert_eq!(
            replace_all("one two one", "one", "three"),
            "three two three",
            "replace_all should replace every match"
        );
        assert_eq!(
            replace_all("unchanged", "missing", "new"),
            "unchanged",
            "a missing needle should leave text unchanged"
        );
        assert_eq!(
            replace_all("banana", "ana", "A"),
            "bAna",
            "non-overlapping matches should be replaced"
        );
        assert_eq!(
            replace_all("", "x", "y"),
            "",
            "an empty haystack should remain empty"
        );
    }

    #[test]
    fn trim_ascii_whitespace_removes_only_ascii_whitespace() {
        assert_eq!(
            trim_ascii_whitespace(" \t\n\r LOOT \t\r\n"),
            "LOOT",
            "ASCII whitespace should be trimmed"
        );
        assert_eq!(
            trim_ascii_whitespace(" \u{a0}LOOT\u{a0} "),
            "\u{a0}LOOT\u{a0}",
            "Unicode whitespace should not be trimmed"
        );
        assert_eq!(
            trim_ascii_whitespace("LOOT"),
            "LOOT",
            "text without surrounding whitespace should remain unchanged"
        );
        assert_eq!(
            trim_ascii_whitespace(" \t\r\n"),
            "",
            "all-ASCII-whitespace text should become empty"
        );
    }

    #[test]
    fn to_lowercase_uses_unicode_case_conversion() {
        assert_eq!(
            to_lowercase("LOOT"),
            "loot",
            "ASCII letters should be lowercased"
        );
        assert_eq!(
            to_lowercase("ÄÖÜ"),
            "äöü",
            "Unicode letters should be lowercased"
        );
        assert_eq!(
            to_lowercase("Loot 123"),
            "loot 123",
            "numbers and spaces should remain unchanged"
        );
    }

    #[test]
    fn to_uppercase_uses_unicode_case_conversion() {
        assert_eq!(
            to_uppercase("loot"),
            "LOOT",
            "ASCII letters should be uppercased"
        );
        assert_eq!(
            to_uppercase("äöü"),
            "ÄÖÜ",
            "Unicode letters should be uppercased"
        );
        assert_eq!(
            to_uppercase("Loot 123"),
            "LOOT 123",
            "numbers and spaces should remain unchanged"
        );
    }
}
