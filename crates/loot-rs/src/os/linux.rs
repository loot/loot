use std::path::{Path, PathBuf};

pub(crate) fn are_paths_equivalent(lhs: &Path, rhs: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;

    if lhs == rhs {
        return true;
    }

    let Ok(lhs_metadata) = lhs.metadata() else {
        return false;
    };

    let Ok(rhs_metadata) = rhs.metadata() else {
        return false;
    };

    lhs_metadata.dev() == rhs_metadata.dev() && lhs_metadata.ino() == rhs_metadata.ino()
}

#[must_use]
pub(crate) fn get_preferred_ui_languages() -> Vec<String> {
    let languages = if let Ok(language) = std::env::var("LANGUAGE") {
        language.split(':').map(str::to_owned).collect()
    } else if let Ok(lc_all) = std::env::var("LC_ALL") {
        vec![lc_all]
    } else if let Ok(lc_messages) = std::env::var("LC_MESSAGES") {
        vec![lc_messages]
    } else if let Ok(lang) = std::env::var("LANG") {
        vec![lang]
    } else {
        log::error!("Failed to get preferred UI language from environment");
        return Vec::new();
    };

    log::debug!("Preferred UI languages are {languages:?}");

    languages
}

#[must_use]
pub(crate) fn find_xbox_gaming_root_paths() -> Vec<PathBuf> {
    // Games cannot be installed from the Microsoft Store on non-Windows
    // platforms. While the logic for Windows would be able to detect Xbox
    // Gaming root paths on mounted Windows drives, game install detection would
    // not work correctly as it would be unable to find/choose the appropriate
    // local app data directory to use for each game, as there's no way of
    // knowing which Windows user is intended. As such, it's better to just
    // avoid MS Store game detection entirely. There is still legacy install
    // detection logic, but that will do nothing as it relies on Registry
    // interactions that similarly find no matches.
    Vec::new()
}

#[must_use]
pub fn is_dll_loaded(_: &str) -> bool {
    false
}
