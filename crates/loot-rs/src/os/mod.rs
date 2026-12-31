#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
mod linux;

// TODO: Most of the internals of are_paths_equivalent could probably be
// replaced with the same-file dependency, since that's already in the
// dependency tree through walkdir.

use std::{cmp::Ordering, path::PathBuf};

use unicase::UniCase;

#[cfg(windows)]
pub(crate) use windows::{
    are_paths_equivalent, find_xbox_gaming_root_paths, get_preferred_ui_languages,
    program_data_path,
};

#[cfg(windows)]
pub use windows::is_dll_loaded;

#[cfg(target_os = "linux")]
pub(crate) use linux::{
    are_paths_equivalent, find_xbox_gaming_root_paths, get_preferred_ui_languages,
};

#[cfg(target_os = "linux")]
pub use linux::is_dll_loaded;

use crate::Error;

pub(crate) fn get_executable_directory() -> Result<PathBuf, Error> {
    let exe_path = std::env::current_exe()?;
    if let Some(parent) = exe_path.parent() {
        Ok(parent.to_path_buf())
    } else {
        Err(format!(
            "The current executable path {} has no parent directory",
            exe_path.display()
        )
        .into())
    }
}

// This could be implemented on Windows using CompareStringOrdinal, but libloot
// and lower libraries use unicase, so use that for consistency.
#[must_use]
pub fn compare_filenames(lhs: &str, rhs: &str) -> Ordering {
    UniCase::new(lhs).cmp(&UniCase::new(rhs))
}

#[must_use]
pub fn get_user_profile_path() -> Option<PathBuf> {
    dirs::home_dir()
}

#[must_use]
pub(crate) fn get_local_app_data() -> Option<PathBuf> {
    dirs::data_local_dir()
}

#[cfg(test)]
mod tests {
    use crate::tests::assert_ne_empty_slice;

    use super::*;

    #[test]
    fn get_preferred_ui_languages_should_return_at_least_one_language() {
        assert_ne_empty_slice!(String, get_preferred_ui_languages());
    }

    #[test]
    fn compare_filenames_should_be_case_insensitive() {
        assert_eq!(Ordering::Equal, compare_filenames("i", "I"));
        assert_eq!(Ordering::Less, compare_filenames("i", "\u{0130}"));
        assert_eq!(Ordering::Less, compare_filenames("i", "\u{0131}"));
        assert_eq!(Ordering::Less, compare_filenames("I", "\u{0130}"));
        assert_eq!(Ordering::Less, compare_filenames("I", "\u{0131}"));
        assert_eq!(Ordering::Less, compare_filenames("\u{0130}", "\u{0131}"));

        assert_eq!(Ordering::Equal, compare_filenames("\u{03f1}", "\u{03a1}"));
        assert_eq!(Ordering::Equal, compare_filenames("\u{03f1}", "\u{03c1}"));

        assert_eq!(Ordering::Equal, compare_filenames("\u{03a1}", "\u{03c1}"));
    }
}
