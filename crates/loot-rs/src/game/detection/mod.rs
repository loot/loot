mod detail;
mod epic_games_launcher;
mod generic;
mod gog;
mod heroic;
mod microsoft_store;
mod registry;
mod steam;

use std::path::{Path, PathBuf};

use crate::settings::GameSettings;

use self::detail::{
    append_new_games_settings, are_install_paths_equivalent, count_game_installs,
    detect_configured_installs, find_all_game_installs, update_matching_settings,
};
use self::heroic::get_heroic_games_launcher_config_paths;
pub(crate) use self::registry::{ReadRegistry, Registry};

#[cfg(test)]
pub(crate) use self::registry::TestRegistry;

#[cfg(all(test, windows))]
pub(crate) use self::registry::{RegistryPath, RegistryRootKey};

use super::GameId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum InstallSource {
    Steam,
    Gog,
    Epic,
    Microsoft,
    Unknown,
}

impl InstallSource {
    /// Returns a suffix for the game name based on the `InstallSource`.
    fn name_suffix(self) -> &'static str {
        match self {
            InstallSource::Steam => " (Steam)",
            InstallSource::Gog => " (GOG)",
            InstallSource::Epic => " (EGS)",
            InstallSource::Microsoft => " (MS Store)",
            InstallSource::Unknown => "",
        }
    }
}

impl std::fmt::Display for InstallSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InstallSource::Steam => f.write_str("Steam"),
            InstallSource::Gog => f.write_str("GOG"),
            InstallSource::Epic => f.write_str("the Epic Games Store"),
            InstallSource::Microsoft => f.write_str("the Microsoft Store"),
            InstallSource::Unknown => f.write_str("an unknown source"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GameInstall {
    game_id: GameId,
    source: InstallSource,
    install_path: PathBuf,
    local_path: Option<PathBuf>,
}

struct LocalisedGameInstallPath {
    install_path: PathBuf,
    language: &'static str,
}

impl LocalisedGameInstallPath {
    fn new(install_path: PathBuf, language: &'static str) -> Self {
        Self {
            install_path,
            language,
        }
    }
}

/// Returns true if the game is installed (valid path).
#[must_use]
pub(crate) fn is_installed(
    game_id: GameId,
    game_folder_name: &str,
    master_filename: &str,
    game_path: &Path,
) -> bool {
    log::trace!("Checking if game with folder name \"{game_folder_name}\" is installed.");
    is_valid_game_path(game_id, master_filename, game_path)
}

/// Finds all installed games, updating and returning the settings list.
#[must_use]
pub(crate) fn find_installed_games<P: AsRef<Path>, S: AsRef<str>, R: ReadRegistry>(
    mut games_settings: Vec<GameSettings>,
    xbox_gaming_root_paths: &[P],
    preferred_ui_languages: &[S],
    registry: &R,
) -> Vec<GameSettings> {
    let heroic_config_paths = get_heroic_games_launcher_config_paths();

    update_installed_games_settings(
        &mut games_settings,
        registry,
        &heroic_config_paths,
        xbox_gaming_root_paths,
        preferred_ui_languages,
    );

    games_settings.sort_by(|lhs, rhs| lhs.name().cmp(rhs.name()));

    games_settings
}

fn is_valid_game_path(game_id: GameId, master_filename: &str, game_path: &Path) -> bool {
    !game_path.is_empty()
        && game_id.data_path(game_path).join(master_filename).exists()
        && game_id.executable_exists(game_path)
}

fn localised_game_install_path<S: AsRef<str>>(
    game_id: GameId,
    preferred_languages: &[S],
    mut paths: Vec<LocalisedGameInstallPath>,
) -> Option<PathBuf> {
    paths.sort_by_cached_key(|p| find_language_index(p, preferred_languages));

    paths
        .into_iter()
        .find(|path| {
            log::warn!(
                "Checking if game install path {} for language {} is valid",
                path.install_path.display(),
                path.language
            );

            is_valid_game_path(game_id, game_id.master_filename(), &path.install_path)
        })
        .map(|p| p.install_path)
}

fn find_language_index<S: AsRef<str>>(
    localised_path: &LocalisedGameInstallPath,
    preferred_languages: &[S],
) -> usize {
    // The input languages are two-letter ISO-639-1 codes.
    // Preferred languages may be ISO-639-1 codes or they may be more
    // like IETF BCP 47 language codes, so only check against their start.
    // If the language isn't in the preferred list, return one past the last
    // index so that its path is sorted after those that do appear in the list.
    preferred_languages
        .iter()
        .position(|l| l.as_ref().starts_with(localised_path.language))
        .unwrap_or(preferred_languages.len())
}

/// Updates the installed games settings in-place, adding new settings for new
/// installs and updating paths for existing ones.
fn update_installed_games_settings<
    R: ReadRegistry,
    PH: AsRef<Path>,
    PX: AsRef<Path>,
    S: AsRef<str>,
>(
    games_settings: &mut Vec<GameSettings>,
    registry: &R,
    heroic_config_paths: &[PH],
    xbox_gaming_root_paths: &[PX],
    preferred_ui_languages: &[S],
) {
    let game_installs = find_all_game_installs(
        registry,
        heroic_config_paths,
        xbox_gaming_root_paths,
        preferred_ui_languages,
    );

    let new_game_installs =
        update_matching_settings(games_settings, &game_installs, are_install_paths_equivalent);

    let configured_installs = detect_configured_installs(games_settings);

    let game_source_counts = count_game_installs(&configured_installs, &new_game_installs);

    append_new_games_settings(games_settings, &game_source_counts, &new_game_installs);
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;
    use crate::game::detection::registry::TestRegistry;

    pub(super) fn assert_game_install(
        install: &GameInstall,
        game_id: GameId,
        source: InstallSource,
        install_path: &Path,
        local_path: Option<&Path>,
    ) {
        assert_eq!(game_id, install.game_id);
        assert_eq!(source, install.source);
        assert_eq!(install_path, install.install_path);
        assert_eq!(local_path, install.local_path.as_deref());
    }

    fn create_microsoft_store_install(xbox_gaming_root_path: &Path) -> PathBuf {
        let install_path = xbox_gaming_root_path
            .join("The Elder Scrolls V- Skyrim Special Edition (PC)")
            .join("Content");
        create_valid_game_install(GameId::TES5SE, &install_path);
        install_path
    }

    pub(super) fn create_valid_game_install(game_id: GameId, install_path: &Path) {
        let data_path = game_id.data_path(install_path);
        std::fs::create_dir_all(&data_path).unwrap();
        std::fs::write(data_path.join(game_id.master_filename()), []).unwrap();

        let executable_path = install_path.join(game_id.executable_name());
        std::fs::create_dir_all(executable_path.parent().unwrap()).unwrap();
        std::fs::write(executable_path, []).unwrap();
    }

    #[test]
    fn is_valid_game_path_should_support_non_ascii_master_files() {
        let tempdir = tempdir().unwrap();
        let data_dir = tempdir.path().join("Data");
        std::fs::create_dir_all(&data_dir).unwrap();
        std::fs::write(data_dir.join("André.esm"), []).unwrap();
        std::fs::write(tempdir.path().join("TESV.exe"), []).unwrap();

        assert!(is_valid_game_path(
            GameId::TES5,
            "André.esm",
            tempdir.path(),
        ));
    }

    mod is_installed {
        use super::*;

        #[test]
        fn should_return_true_for_a_valid_game_path() {
            let tempdir = tempdir().unwrap();
            create_valid_game_install(GameId::TES5, tempdir.path());

            assert!(is_installed(
                GameId::TES5,
                "Skyrim",
                "Skyrim.esm",
                tempdir.path(),
            ));
        }

        #[test]
        fn should_return_false_for_an_empty_game_path() {
            assert!(!is_installed(
                GameId::TES5,
                "Skyrim",
                "Skyrim.esm",
                Path::new(""),
            ));
        }

        #[test]
        fn should_return_false_when_the_master_file_is_missing() {
            let tempdir = tempdir().unwrap();
            create_valid_game_install(GameId::TES5, tempdir.path());
            std::fs::remove_file(tempdir.path().join("Data").join("Skyrim.esm")).unwrap();

            assert!(!is_installed(
                GameId::TES5,
                "Skyrim",
                "Skyrim.esm",
                tempdir.path(),
            ));
        }

        #[test]
        fn should_return_false_when_the_executable_is_missing() {
            let tempdir = tempdir().unwrap();
            create_valid_game_install(GameId::TES5, tempdir.path());
            std::fs::remove_file(tempdir.path().join("TESV.exe")).unwrap();

            assert!(!is_installed(
                GameId::TES5,
                "Skyrim",
                "Skyrim.esm",
                tempdir.path(),
            ));
        }
    }

    mod update_installed_games_settings {
        use super::*;

        #[test]
        fn should_add_new_installs() {
            let tempdir = tempdir().unwrap();
            let install_path = create_microsoft_store_install(tempdir.path());
            let registry = TestRegistry::default();
            let heroic_config_paths: [PathBuf; 0] = [];
            let mut games_settings = Vec::new();

            update_installed_games_settings(
                &mut games_settings,
                &registry,
                &heroic_config_paths,
                &[tempdir.path()],
                &["en"],
            );

            assert_eq!(games_settings.len(), 1);
            assert_eq!(games_settings[0].id(), GameId::TES5SE);
            assert_eq!(games_settings[0].game_path(), install_path);
        }

        #[test]
        fn should_update_matching_settings() {
            let tempdir = tempdir().unwrap();
            let install_path = create_microsoft_store_install(tempdir.path());
            let registry = TestRegistry::default();
            let heroic_config_paths: [PathBuf; 0] = [];
            let mut games_settings = vec![GameSettings::new(
                GameId::TES5SE,
                GameId::TES5SE.default_loot_folder_name().to_owned(),
            )];

            update_installed_games_settings(
                &mut games_settings,
                &registry,
                &heroic_config_paths,
                &[tempdir.path()],
                &["en"],
            );

            assert_eq!(games_settings.len(), 1);
            assert_eq!(games_settings[0].game_path(), install_path);
        }
    }

    #[test]
    fn localised_game_install_path_should_use_preferred_language_order() {
        let tempdir = tempdir().unwrap();
        let english = tempdir.path().join("English");
        let french = tempdir.path().join("French");
        std::fs::create_dir_all(english.join("Data")).unwrap();
        std::fs::create_dir_all(french.join("Data")).unwrap();
        std::fs::write(english.join("Data").join("Skyrim.esm"), []).unwrap();
        std::fs::write(french.join("Data").join("Skyrim.esm"), []).unwrap();
        std::fs::write(english.join("TESV.exe"), []).unwrap();
        std::fs::write(french.join("TESV.exe"), []).unwrap();

        let paths = vec![
            LocalisedGameInstallPath::new(english.clone(), "en"),
            LocalisedGameInstallPath::new(french.clone(), "fr"),
        ];

        assert_eq!(
            localised_game_install_path(GameId::TES5, &["fr", "en"], paths),
            Some(french)
        );
    }

    #[test]
    fn find_language_index_should_sort_unknown_languages_last() {
        let path = LocalisedGameInstallPath::new("test".into(), "de");

        assert_eq!(find_language_index(&path, &["en", "fr"]), 2);
        assert_eq!(find_language_index(&path, &["de", "en"]), 0);
    }
}
