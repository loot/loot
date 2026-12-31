mod parse;
mod plural_forms;
mod translate;

use std::path::Path;
use std::sync::RwLock;

use crate::Error;

use self::parse::Translations;

pub(crate) use translate::SOURCE_LANGUAGE;

static TRANSLATIONS: RwLock<Option<Translations>> = RwLock::new(None);

pub(crate) fn set_up_translations(locale: &str, locales_path: &Path) -> Result<(), Error> {
    translate::set_up_translations(&TRANSLATIONS, locale, locales_path)
}

#[must_use]
pub fn translate(untranslated: &str) -> String {
    translate::translate(&TRANSLATIONS, untranslated)
}

#[must_use]
pub fn translate_with_plural(singular: &str, plural: &str, count: u32) -> String {
    translate::translate_with_plural(&TRANSLATIONS, singular, plural, count)
}
