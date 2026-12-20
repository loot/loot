use std::path::{Path, PathBuf};

#[cfg(windows)]
use std::{
    ffi::OsStr,
    fs::{File, read_dir},
    io::BufReader,
};

#[cfg(windows)]
use serde::Deserialize;

#[cfg(windows)]
use crate::Error;
use crate::game::GameId;

use super::registry::ReadRegistry;
use super::{GameInstall, LocalisedGameInstallPath, localised_game_install_path};

#[cfg(windows)]
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct EglManifestData {
    #[serde(rename = "AppName")]
    app_name: String,
    #[serde(rename = "InstallLocation")]
    install_location: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EgsGameId {
    SkyrimSE,
    Fallout3,
    FalloutNV,
    Fallout4,
}

impl EgsGameId {
    pub(super) fn from_game_id(value: GameId) -> Option<Self> {
        match value {
            GameId::TES5SE => Some(EgsGameId::SkyrimSE),
            GameId::FO3 => Some(EgsGameId::Fallout3),
            GameId::FONV => Some(EgsGameId::FalloutNV),
            GameId::FO4 => Some(EgsGameId::Fallout4),
            GameId::TES3
            | GameId::TES4
            | GameId::Nehrim
            | GameId::TES5
            | GameId::Enderal
            | GameId::EnderalSE
            | GameId::TES5VR
            | GameId::FO4VR
            | GameId::Starfield
            | GameId::OpenMW
            | GameId::OblivionRemastered => None,
        }
    }

    pub(super) fn egs_app_name(self) -> &'static str {
        match self {
            // The Skyrim Anniversary Edition DLC has an AppName of
            // 5d600e4f59974aeba0259c7734134e27 but I don't think there's any
            // benefit to checking for it too.
            EgsGameId::SkyrimSE => "ac82db5035584c7f8a2c548d98c86b2c",
            EgsGameId::Fallout3 => "adeae8bbfc94427db57c7dfecce3f1d4",
            EgsGameId::FalloutNV => "5daeb974a22a435988892319b3a4f476",
            EgsGameId::Fallout4 => "61d52ce4d09d41e48800c22784d13ae8",
        }
    }

    #[cfg(not(windows))]
    pub(super) fn app_data_folder_name(self) -> &'static str {
        match self {
            EgsGameId::SkyrimSE => "Skyrim Special Edition EPIC",
            EgsGameId::Fallout3 => "Fallout3",
            EgsGameId::FalloutNV => "FalloutNV_Epic",
            EgsGameId::Fallout4 => "Fallout4 EPIC",
        }
    }

    fn localisation_directories(self, base_path: &Path) -> Vec<LocalisedGameInstallPath> {
        match self {
            // There's only one path, it could be for any language that
            // the game supports, so just use en (the choice doesn't
            // matter).
            EgsGameId::SkyrimSE | EgsGameId::Fallout4 => {
                vec![LocalisedGameInstallPath::new(base_path.to_path_buf(), "en")]
            }
            EgsGameId::Fallout3 => vec![
                LocalisedGameInstallPath::new(base_path.join("Fallout 3 GOTY English"), "en"),
                LocalisedGameInstallPath::new(base_path.join("Fallout 3 GOTY French"), "fr"),
                LocalisedGameInstallPath::new(base_path.join("Fallout 3 GOTY German"), "de"),
                LocalisedGameInstallPath::new(base_path.join("Fallout 3 GOTY Italian"), "it"),
                LocalisedGameInstallPath::new(base_path.join("Fallout 3 GOTY Spanish"), "es"),
            ],
            EgsGameId::FalloutNV => vec![
                LocalisedGameInstallPath::new(base_path.join("Fallout New Vegas English"), "en"),
                LocalisedGameInstallPath::new(base_path.join("Fallout New Vegas French"), "fr"),
                LocalisedGameInstallPath::new(base_path.join("Fallout New Vegas German"), "de"),
                LocalisedGameInstallPath::new(base_path.join("Fallout New Vegas Italian"), "it"),
                LocalisedGameInstallPath::new(base_path.join("Fallout New Vegas Spanish"), "es"),
            ],
        }
    }
}

impl From<EgsGameId> for GameId {
    fn from(value: EgsGameId) -> Self {
        match value {
            EgsGameId::SkyrimSE => GameId::TES5SE,
            EgsGameId::Fallout3 => GameId::FO3,
            EgsGameId::FalloutNV => GameId::FONV,
            EgsGameId::Fallout4 => GameId::FO4,
        }
    }
}

#[cfg(windows)]
fn egl_manifests_path<T: ReadRegistry>(registry: &T) -> Result<Option<PathBuf>, Error> {
    use super::registry::{RegistryPath, RegistryRootKey};

    let app_data_path = registry.read_path_value(&RegistryPath::new(
        RegistryRootKey::LocalMachine,
        "Software\\Epic Games\\EpicGamesLauncher".to_owned(),
        "AppDataPath",
    ));

    if app_data_path.is_some() {
        return Ok(app_data_path.map(|p| p.join("Manifests")));
    }

    log::warn!(
        "Could not find the Epic Games Launcher app data path in the Registry, so assuming it's in %ProgramData%."
    );

    let path = crate::os::program_data_path()?
        .join("Epic")
        .join("EpicGamesLauncher")
        .join("Data")
        .join("Manifests");

    Ok(Some(path))
}

#[cfg(windows)]
fn egl_manifest_data(manifest_path: &Path) -> Result<EglManifestData, Error> {
    log::trace!("Reading EGL manifest file at {}.", manifest_path.display());

    let file = File::open(manifest_path).map_err(|e| {
        format!(
            "Failed to open EGL manifest file at {}: {}",
            manifest_path.display(),
            e
        )
    })?;
    let buffer = BufReader::new(file);

    let data: EglManifestData = serde_json::from_reader(buffer).map_err(|e| {
        format!(
            "Failed to parse EGL manifest file at {}: {}",
            manifest_path.display(),
            e
        )
    })?;

    if data.app_name.is_empty() {
        log::warn!(
            "AppName in the EGL manifest file at {} is an empty string.",
            manifest_path.display()
        );
    }

    if data.install_location.is_empty() {
        log::warn!(
            "InstallLocation in the EGL manifest file at {} is an empty string.",
            manifest_path.display()
        );
    }

    Ok(data)
}

#[cfg(windows)]
fn egl_game_install_path<T: ReadRegistry>(
    registry: &T,
    game_id: EgsGameId,
) -> Result<Option<PathBuf>, Error> {
    // Unfortunately we don't know which is the right manifest file, so iterate
    // over them until the one containing the correct AppName is found.

    let expected_app_name = game_id.egs_app_name();

    let egl_manifests_path = match egl_manifests_path(registry)? {
        Some(path) if path.exists() => path,
        _ => return Ok(None),
    };

    log::trace!(
        "Checking if game \"{}\" if installed through the Epic Games Launcher.",
        GameId::from(game_id).game_name()
    );

    let dir_entries = read_dir(egl_manifests_path)?.filter_map(Result::ok);
    for dir_entry in dir_entries {
        #[expect(
            clippy::filetype_is_file,
            reason = "EGL .item files are only expected to be regular files."
        )]
        if dir_entry.file_type()?.is_file()
            && ends_with_ignore_ascii_case(&dir_entry.file_name(), ".item")
        {
            let manifest_data = egl_manifest_data(&dir_entry.path())?;

            if manifest_data.app_name == expected_app_name {
                log::trace!(
                    "Extracted install location {} from manifest file at {}.",
                    manifest_data.install_location,
                    dir_entry.path().display()
                );
            }

            return Ok(Some(manifest_data.install_location.into()));
        }
    }

    Ok(None)
}

#[cfg(windows)]
fn ends_with_ignore_ascii_case(os_string: &OsStr, suffix: &str) -> bool {
    // as_encoded_bytes() returns the string encoded in a superset of ASCII.
    os_string.len() >= suffix.len()
        && os_string
            .as_encoded_bytes()
            .iter()
            .rev()
            .zip(suffix.as_bytes().iter().rev())
            .all(|(string_byte, suffix_byte)| string_byte.eq_ignore_ascii_case(suffix_byte))
}

pub(super) fn find_game_install_path<S: AsRef<str>>(
    game_id: EgsGameId,
    root_install_path: &Path,
    preferred_ui_languages: &[S],
) -> Option<PathBuf> {
    localised_game_install_path(
        game_id.into(),
        preferred_ui_languages,
        game_id.localisation_directories(root_install_path),
    )
}

#[cfg(windows)]
pub(super) fn find_game_installs<R: ReadRegistry, S: AsRef<str>>(
    registry: &R,
    game_id: GameId,
    preferred_ui_languages: &[S],
) -> Option<GameInstall> {
    let egs_game_id = EgsGameId::from_game_id(game_id)?;

    match egl_game_install_path(registry, egs_game_id) {
        Ok(Some(install_path)) => {
            if let Some(localised_install_path) =
                find_game_install_path(egs_game_id, &install_path, preferred_ui_languages)
            {
                return Some(GameInstall {
                    game_id,
                    source: super::InstallSource::Epic,
                    install_path: localised_install_path,
                    local_path: None,
                });
            }
        }
        Ok(None) => return None,
        Err(e) => {
            log::error!(
                "Error while checking if game \"{}\" is installed through the Epic Games Launcher: {}",
                game_id.game_name(),
                e
            );
        }
    }

    None
}

#[cfg(not(windows))]
pub(super) fn find_game_installs<R: ReadRegistry, S: AsRef<str>>(
    _registry: &R,
    _game_id: GameId,
    _preferred_ui_languages: &[S],
) -> Option<GameInstall> {
    // Although Epic Games are working on native Linux support for their
    // launcher, only a preview build is currently available. Until that's
    // had a stable release, there's nothing to look for on Linux (Epic games
    // installed by other utilities like Heroic don't use the same set of
    // manifest files).
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn from_game_id_maps_supported_game_ids_to_epic_ids() {
        assert_eq!(
            Some(EgsGameId::SkyrimSE),
            EgsGameId::from_game_id(GameId::TES5SE),
        );
        assert_eq!(
            Some(EgsGameId::Fallout3),
            EgsGameId::from_game_id(GameId::FO3),
        );
        assert_eq!(None, EgsGameId::from_game_id(GameId::TES3));
    }

    #[test]
    fn find_game_install_path_picks_localised_epic_path_by_language_order() {
        let tempdir = tempdir().unwrap();
        let english = tempdir.path().join("Fallout 3 GOTY English");
        let french = tempdir.path().join("Fallout 3 GOTY French");

        std::fs::create_dir_all(english.join("Data")).unwrap();
        std::fs::create_dir_all(french.join("Data")).unwrap();
        std::fs::write(english.join("Data").join("Fallout3.esm"), []).unwrap();
        std::fs::write(french.join("Data").join("Fallout3.esm"), []).unwrap();
        std::fs::write(english.join("Fallout3.exe"), []).unwrap();
        std::fs::write(french.join("Fallout3.exe"), []).unwrap();

        assert_eq!(
            find_game_install_path(EgsGameId::Fallout3, tempdir.path(), &["fr", "en"]),
            Some(french)
        );
    }

    // Epic game installs can only be found using a Registry entry to find the
    // Epic Games Launcher manifests path, so there's no point testing this onl
    // Registry entry, no point testing that stub on Linux.
    #[cfg(windows)]
    mod find_game_installs {
        use crate::game::detection::registry::TestRegistry;

        use array_parameterized_test::parameterized_test;

        use crate::game::ALL_GAME_IDS;
        use crate::game::detection::InstallSource;
        use crate::game::detection::registry::{RegistryPath, RegistryRootKey};
        use crate::game::detection::tests::{assert_game_install, create_valid_game_install};
        use tempfile::TempDir;

        use super::*;

        struct FindGameInstallsFixture {
            _tempdir: TempDir,
            game_id: GameId,
            game_path: std::path::PathBuf,
            manifests_path: std::path::PathBuf,
            registry: TestRegistry,
        }

        impl FindGameInstallsFixture {
            fn new(game_id: GameId) -> Self {
                let tempdir = tempdir().unwrap();
                let game_path = tempdir.path().join("game");
                let manifests_path = tempdir.path().join("Manifests");

                #[expect(clippy::wildcard_enum_match_arm, clippy::panic)]
                match game_id {
                    GameId::TES5SE | GameId::FO4 => {
                        create_valid_game_install(game_id, &game_path);
                    }
                    GameId::FO3 => {
                        create_valid_game_install(
                            game_id,
                            &game_path.join("Fallout 3 GOTY English"),
                        );
                        create_valid_game_install(
                            game_id,
                            &game_path.join("Fallout 3 GOTY French"),
                        );
                    }
                    _ => panic!("Unsupported test game ID: {game_id}"),
                }

                std::fs::create_dir_all(&manifests_path).unwrap();
                let manifest = serde_json::json!({
                    "AppName": expected_app_name(game_id),
                    "InstallLocation": game_path.to_string_lossy(),
                });
                std::fs::write(manifests_path.join("manifest.item"), manifest.to_string()).unwrap();

                let mut registry = TestRegistry::default();
                registry.set_string_value(
                    RegistryPath::new(
                        RegistryRootKey::LocalMachine,
                        "Software\\Epic Games\\EpicGamesLauncher".to_owned(),
                        "AppDataPath",
                    ),
                    tempdir.path().to_string_lossy().into_owned(),
                );

                Self {
                    _tempdir: tempdir,
                    game_id,
                    game_path,
                    manifests_path,
                    registry,
                }
            }

            fn find_install(&self, preferred_ui_languages: &[&str]) -> Option<GameInstall> {
                find_game_installs(&self.registry, self.game_id, preferred_ui_languages)
            }
        }

        fn expected_app_name(game_id: GameId) -> &'static str {
            #[expect(clippy::wildcard_enum_match_arm, clippy::panic)]
            match game_id {
                GameId::TES5SE => "ac82db5035584c7f8a2c548d98c86b2c",
                GameId::FO3 => "adeae8bbfc94427db57c7dfecce3f1d4",
                GameId::FO4 => "61d52ce4d09d41e48800c22784d13ae8",
                _ => panic!("Unsupported test game ID: {game_id}"),
            }
        }

        fn assert_install(install: Option<GameInstall>, game_id: GameId, path: &Path) {
            assert_game_install(&install.unwrap(), game_id, InstallSource::Epic, path, None);
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_not_panic_for_any_game_id(game_id: GameId) {
            let registry = TestRegistry::default();

            drop(find_game_installs::<_, &str>(&registry, game_id, &[]));
        }

        #[test]
        fn should_find_a_valid_epic_install() {
            for game_id in [GameId::TES5SE, GameId::FO3, GameId::FO4] {
                let fixture = FindGameInstallsFixture::new(game_id);
                let expected_path = if game_id == GameId::FO3 {
                    fixture.game_path.join("Fallout 3 GOTY English")
                } else {
                    fixture.game_path.clone()
                };

                assert_install(fixture.find_install(&[]), game_id, &expected_path);
            }
        }

        #[test]
        fn should_not_find_an_epic_install_with_an_invalid_game_path() {
            for game_id in [GameId::TES5SE, GameId::FO3, GameId::FO4] {
                let fixture = FindGameInstallsFixture::new(game_id);
                std::fs::remove_dir_all(&fixture.game_path).unwrap();

                assert!(fixture.find_install(&[]).is_none());
            }
        }

        #[test]
        fn should_not_find_an_epic_install_without_a_manifests_directory() {
            for game_id in [GameId::TES5SE, GameId::FO3, GameId::FO4] {
                let fixture = FindGameInstallsFixture::new(game_id);
                std::fs::remove_dir_all(&fixture.manifests_path).unwrap();

                assert!(fixture.find_install(&[]).is_none());
            }
        }

        #[test]
        fn should_find_localised_epic_installs_using_preferred_language_order() {
            for game_id in [GameId::TES5SE, GameId::FO3, GameId::FO4] {
                let fixture = FindGameInstallsFixture::new(game_id);
                let expected_path = if game_id == GameId::FO3 {
                    fixture.game_path.join("Fallout 3 GOTY French")
                } else {
                    fixture.game_path.clone()
                };

                assert_install(fixture.find_install(&["fr", "en"]), game_id, &expected_path);
            }
        }
    }
}
