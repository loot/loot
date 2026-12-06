use std::sync::RwLock;

use crate::Error;
use crate::gettext::parse::to_usize;

use self::parse::Translations;

mod parse;
mod plural_forms;
mod translate;

static TRANSLATIONS: RwLock<Option<Translations>> = RwLock::new(None);

pub fn set_up_translations(locale: &str) -> Result<(), Error> {
    let current_exe = std::env::current_exe()?;
    let executable_directory = current_exe
        .parent()
        .ok_or("current executable has no parent path")?;

    let locales_path = executable_directory.join("resources").join("l10n");

    translate::set_up_translations(&TRANSLATIONS, locale, &locales_path)
}

#[must_use]
pub fn translate(untranslated: &str) -> String {
    translate::translate(&TRANSLATIONS, untranslated)
}

#[must_use]
pub fn translate_with_plural(singular: &str, plural: &str, count: u32) -> String {
    translate::translate_with_plural(&TRANSLATIONS, singular, plural, count)
}
