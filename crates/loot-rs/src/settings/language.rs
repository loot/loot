use crate::Error;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Language {
    pub locale: String,
    pub name: String,
}

impl Language {
    pub(super) fn new(locale: String, name: String) -> Language {
        Language { locale, name }
    }

    pub(super) fn from_toml_table(language_table: &toml::Table) -> Result<Language, Error> {
        let Some(locale) = language_table.get("locale").and_then(toml::Value::as_str) else {
            return Err("'locale' key missing from language table".into());
        };

        let Some(name) = language_table.get("name").and_then(toml::Value::as_str) else {
            return Err("'name' key missing from language table".into());
        };

        Ok(Language {
            locale: locale.to_owned(),
            name: name.to_owned(),
        })
    }

    pub(super) fn as_toml_table(&self) -> toml::Table {
        let mut table = toml::Table::new();
        table.insert("locale".to_owned(), self.locale.clone().into());
        table.insert("name".to_owned(), self.name.clone().into());
        table
    }
}

/// Find the first of the given preferred UI languages that matches one of the
/// given supported languages. Preferred UI languages may be given as BCP 47
/// language tags (e.g. pt-BR) or as POSIX locale names (e.g. pt_BR.UTF-8).
#[must_use]
pub fn find_preferred_language<S: AsRef<str>>(
    preferred_ui_languages: &[S],
    supported_languages: &[Language],
) -> Option<String> {
    for preferred_language in preferred_ui_languages {
        // Strip any codeset and modifier, e.g. the .UTF-8 in ru_RU.UTF-8.
        let tag = preferred_language
            .as_ref()
            .split_once(['.', '@'])
            .map_or_else(|| preferred_language.as_ref(), |(s, _)| s)
            .replace('-', "_");

        let language = tag.split_once('_').map_or_else(|| tag.as_str(), |(s, _)| s);
        if language.is_empty() {
            continue;
        }

        // The tag may also contain a script, e.g. zh_Hans_CN, but LOOT's locale
        // codes only ever contain a language and a region.
        let mut candidates = vec![tag.clone()];
        if let Some(region) = tag.rsplit_once('_').map(|(_, s)| s) {
            candidates.push(format!("{language}_{region}"));
        }
        candidates.push(language.to_owned());

        for candidate in candidates {
            let locale = supported_languages
                .iter()
                .find_map(|l| (l.locale == candidate).then(|| l.locale.clone()));
            if locale.is_some() {
                return locale;
            }
        }

        // Fall back to the first supported regional variant of the language,
        // e.g. tr_TR for tr or uk_UA for uk.
        let locale = supported_languages.iter().find_map(|l| {
            l.locale
                .starts_with(&format!("{language}_"))
                .then(|| l.locale.clone())
        });
        if locale.is_some() {
            return locale;
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    mod find_preferred_language {
        use std::sync::LazyLock;

        use super::*;

        static LANGUAGES: LazyLock<[Language; 20]> = LazyLock::new(|| {
            [
                Language::new("en".to_owned(), "English".to_owned()),
                Language::new("bg".to_owned(), "Български".to_owned()),
                Language::new("cs".to_owned(), "Čeština".to_owned()),
                Language::new("da".to_owned(), "Dansk".to_owned()),
                Language::new("de".to_owned(), "Deutsch".to_owned()),
                Language::new("es".to_owned(), "Español".to_owned()),
                Language::new("fi".to_owned(), "Suomi".to_owned()),
                Language::new("fr".to_owned(), "Français".to_owned()),
                Language::new("it".to_owned(), "Italiano".to_owned()),
                Language::new("ja".to_owned(), "日本語".to_owned()),
                Language::new("ko".to_owned(), "한국어".to_owned()),
                Language::new("pl".to_owned(), "Polski".to_owned()),
                Language::new("pt_BR".to_owned(), "Português do Brasil".to_owned()),
                Language::new("pt_PT".to_owned(), "Português de Portugal".to_owned()),
                Language::new("ru".to_owned(), "Русский".to_owned()),
                Language::new("sv".to_owned(), "Svenska".to_owned()),
                Language::new("ta".to_owned(), "தமிழ்".to_owned()),
                Language::new("tr_TR".to_owned(), "Türkçe".to_owned()),
                Language::new("uk_UA".to_owned(), "Українська".to_owned()),
                Language::new("zh_CN".to_owned(), "简体中文".to_owned()),
            ]
        });

        #[test]
        fn should_return_none_if_given_no_preferred_ui_languages() {
            assert_eq!(
                None,
                find_preferred_language::<&str>(&[], LANGUAGES.as_slice())
            );
        }

        #[test]
        fn should_return_none_if_no_preferred_language_is_supported() {
            assert_eq!(None, find_preferred_language(&["C"], LANGUAGES.as_slice()));
            assert_eq!(None, find_preferred_language(&[""], LANGUAGES.as_slice()));
            assert_eq!(
                None,
                find_preferred_language(&["nl-NL", "nl"], LANGUAGES.as_slice())
            );
        }

        #[test]
        fn should_match_a_language_tag_to_a_locale_code() {
            let cases = [
                ("ru", "ru"),
                ("ru", "ru-RU"),
                ("de", "de-AT"),
                ("en", "en-GB"),
                ("pt_BR", "pt-BR"),
                ("pt_PT", "pt-PT"),
                ("zh_CN", "zh-CN"),
                ("zh_CN", "zh-Hans-CN"),
            ];

            for (expected, preferred) in cases {
                assert_eq!(
                    Some(expected.to_owned()),
                    find_preferred_language(&[preferred], LANGUAGES.as_slice()),
                    "preferred: {preferred}"
                );
            }
        }

        #[test]
        fn should_match_a_posix_locale_name_to_a_locale_code() {
            let cases = [
                ("ru", "ru_RU.UTF-8"),
                ("pt_BR", "pt_BR.UTF-8"),
                ("uk_UA", "uk_UA"),
                ("de", "de_DE@euro"),
            ];

            for (expected, preferred) in cases {
                assert_eq!(
                    Some(expected.to_owned()),
                    find_preferred_language(&[preferred], LANGUAGES.as_slice()),
                    "preferred: {preferred}"
                );
            }
        }

        #[test]
        fn should_fall_back_to_a_regional_variant_of_the_same_language() {
            let cases = [
                ("tr_TR", "tr"),
                ("uk_UA", "uk"),
                ("tr_TR", "tr-CY"),
                ("pt_BR", "pt"),
            ];

            for (expected, preferred) in cases {
                assert_eq!(
                    Some(expected.to_owned()),
                    find_preferred_language(&[preferred], LANGUAGES.as_slice()),
                    "preferred: {preferred}"
                );
            }
        }

        #[test]
        fn should_return_the_first_preferred_language_that_matches() {
            let cases = [
                ("ru", &["ru-RU", "ru", "en-US"]),
                ("en", &["en-US", "en", "ru"]),
                ("de", &["nl-NL", "nl", "de-DE"]),
            ];

            for (expected, preferred) in cases {
                assert_eq!(
                    Some(expected.to_owned()),
                    find_preferred_language(preferred, LANGUAGES.as_slice()),
                    "preferred: {preferred:?}"
                );
            }
        }
    }

    mod from_toml_table {
        use toml::toml;

        use super::*;

        #[test]
        fn should_return_error_if_locale_is_missing() {
            let table = toml! {
                name = "English"
            };

            assert_eq!(
                "'locale' key missing from language table",
                Language::from_toml_table(&table).unwrap_err().to_string()
            );
        }

        #[test]
        fn should_return_error_if_name_is_missing() {
            let table = toml! {
                locale = "en"
            };

            assert_eq!(
                "'name' key missing from language table",
                Language::from_toml_table(&table).unwrap_err().to_string()
            );
        }
    }
}
