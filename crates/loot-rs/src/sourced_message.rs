use std::sync::LazyLock;

use regex::Regex;

// As defined by <https://github.github.com/gfm/#ascii-punctuation-character>.
#[expect(clippy::expect_used)]
static ASCII_PUNCTUATION_CHARACTERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("([!\"#$%&'()*+,\\-./:;<=>?@\\[\\\\\\]^_`{|}~])")
        .expect("hardcoded regex should be valid")
});

pub fn escape_markdown_ascii_punctuation(text: &str) -> String {
    ASCII_PUNCTUATION_CHARACTERS
        .replace_all(text, "\\$1")
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
