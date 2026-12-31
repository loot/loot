use std::path::Path;
use std::sync::RwLock;

use crate::Error;
use crate::to_usize;

use super::parse::{Translations, parse_mo_file};

pub(crate) const SOURCE_LANGUAGE: &str = "en";

pub(super) fn set_up_translations(
    translations: &RwLock<Option<Translations>>,
    locale: &str,
    locales_path: &Path,
) -> Result<(), Error> {
    if locale == SOURCE_LANGUAGE {
        if let Ok(mut global) = translations.write() {
            *global = None;
        }
        return Ok(());
    }

    log::debug!(
        "Setting up translations for locale {} using locales path {}",
        locale,
        locales_path.display()
    );

    let path = locales_path
        .join(locale)
        .join("LC_MESSAGES")
        .join("loot.mo");

    let parsed = parse_mo_file(&path)?;

    if !parsed.language.starts_with(locale.as_bytes()) {
        log::warn!(
            "The loaded translation's language {:?} does not match the given locale {}",
            parsed.language.escape_ascii(),
            locale
        );
    }

    if let Ok(mut global) = translations.write() {
        *global = Some(parsed);
    }

    Ok(())
}

pub(super) fn translate(translations: &RwLock<Option<Translations>>, untranslated: &str) -> String {
    match translations.read().as_deref() {
        Ok(Some(translations)) => translations
            .messages
            .get(untranslated)
            .and_then(|v| v.first())
            .cloned()
            .unwrap_or_else(|| untranslated.to_owned()),
        Ok(None) => untranslated.to_owned(),
        Err(e) => {
            log::error!("Error acquiring translations read lock: {e}");
            untranslated.to_owned()
        }
    }
}

pub(super) fn translate_with_plural(
    translations: &RwLock<Option<Translations>>,
    singular: &str,
    plural: &str,
    count: u32,
) -> String {
    let fallback = if count == 1 { singular } else { plural };

    match translations.read().as_deref() {
        Ok(Some(translations)) => translations
            .messages
            .get(singular)
            .and_then(|v| {
                translations.plural_forms.as_ref().and_then(|p| {
                    let index = p.plural.eval(count);
                    v.get(to_usize(index))
                })
            })
            .cloned()
            .unwrap_or_else(|| fallback.to_owned()),
        Ok(None) => fallback.to_owned(),
        Err(e) => {
            log::error!("Error acquiring translations read lock: {e}");
            fallback.to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const L10N_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/l10n");

    fn set_up(locale: &str) -> RwLock<Option<Translations>> {
        let lock = RwLock::new(None);

        set_up_translations(&lock, locale, Path::new(L10N_PATH)).unwrap();

        lock
    }

    mod set_up_translations {
        use super::*;

        #[test]
        fn should_succeed_for_all_current_translations() {
            let lock = RwLock::new(None);

            let languages = std::fs::read_dir(L10N_PATH)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.file_name().to_str().unwrap().to_owned())
                .filter(|f| f != "en");

            for language in languages {
                set_up_translations(&lock, &language, Path::new(L10N_PATH)).unwrap();
            }
        }

        #[test]
        fn should_error_if_mo_file_cannot_be_found() {
            let lock = RwLock::new(None);

            // It's unlikely that LOOT will ever be translated into Latin.
            let result = set_up_translations(&lock, "la", Path::new(L10N_PATH));

            #[cfg(windows)]
            let expected_err_string = format!(
                "failed to read {}: The system cannot find the path specified. (os error 3)",
                Path::new(L10N_PATH)
                    .join("la")
                    .join("LC_MESSAGES")
                    .join("loot.mo")
                    .display()
            );

            #[cfg(not(windows))]
            let expected_err_string = format!(
                "failed to read {}: No such file or directory (os error 2)",
                Path::new(L10N_PATH)
                    .join("la")
                    .join("LC_MESSAGES")
                    .join("loot.mo")
                    .display()
            );

            assert_eq!(expected_err_string, result.unwrap_err().to_string());
        }
    }

    mod translate {
        use super::*;

        #[test]
        fn should_return_untranslated_string_if_no_translations_are_loaded() {
            let lock = RwLock::new(None);

            assert_eq!(
                "Hide version numbers",
                translate(&lock, "Hide version numbers")
            );
        }

        #[test]
        fn should_succeed_for_a_translation_that_exists() {
            let lock = set_up("de");

            assert_eq!(
                "Versionsnummern ausblenden",
                translate(&lock, "Hide version numbers")
            );
        }

        #[test]
        fn should_return_untranslated_string_for_translation_that_does_not_exist() {
            let lock = set_up("de");

            assert_eq!("Missing string", translate(&lock, "Missing string"));
        }
    }

    mod translate_with_plural {
        use super::*;

        #[test]
        fn should_return_untranslated_string_if_no_translations_are_loaded() {
            let lock = set_up("en");

            assert_eq!(
                "{0} ITM record",
                translate_with_plural(&lock, "{0} ITM record", "{0} ITM records", 1)
            );
            assert_eq!(
                "{0} ITM records",
                translate_with_plural(&lock, "{0} ITM record", "{0} ITM records", 2)
            );
        }

        #[test]
        fn should_succeed_for_a_translation_that_has_a_plural() {
            let lock = set_up("de");

            assert_eq!(
                "{0} ITM-Eintrag",
                translate_with_plural(&lock, "{0} ITM record", "{0} ITM records", 1)
            );
            assert_eq!(
                "{0} ITM-Einträge",
                translate_with_plural(&lock, "{0} ITM record", "{0} ITM records", 2)
            );
        }

        #[test]
        fn should_return_untranslated_string_for_translation_that_does_not_exist() {
            let lock = set_up("de");

            assert_eq!(
                "{0} record",
                translate_with_plural(&lock, "{0} record", "{0} records", 1)
            );
            assert_eq!(
                "{0} records",
                translate_with_plural(&lock, "{0} record", "{0} records", 2)
            );
        }
    }

    #[test]
    fn should_be_able_to_substitute_placeholders_in_translated_text() {
        let lock = set_up("de");

        let count = 2;
        assert_eq!(
            "2 ITM-Einträge",
            formatx::formatx!(
                translate_with_plural(&lock, "{0} ITM record", "{0} ITM records", count),
                count
            )
            .unwrap()
        );
    }
}
