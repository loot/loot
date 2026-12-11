use crate::ffi;

pub fn find_preferred_language(
    preferred_ui_languages: &[&str],
    supported_languages: Vec<ffi::Language>,
) -> String {
    let supported_languages: Vec<_> = supported_languages
        .into_iter()
        .map(|l| loot_rs::Language {
            locale: l.locale,
            name: l.name,
        })
        .collect();
    loot_rs::find_preferred_language(preferred_ui_languages, &supported_languages)
        .unwrap_or_default()
}
