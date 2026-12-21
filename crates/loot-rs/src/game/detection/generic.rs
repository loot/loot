use std::path::Path;

use super::gog::get_gog_game_ids;
use super::{GameInstall, InstallSource, is_valid_game_path};
use crate::game::GameId;
use crate::settings::GameSettings;

use super::registry::{ReadRegistry, RegistryPath, RegistryRootKey};

fn get_registry_paths(game_id: GameId) -> Vec<RegistryPath> {
    match game_id {
        GameId::TES3 => vec![RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Bethesda Softworks\\Morrowind".to_owned(),
            "Installed Path",
        )],
        GameId::TES4 => vec![RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Bethesda Softworks\\Oblivion".to_owned(),
            "Installed Path",
        )],
        GameId::Nehrim => vec![RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nehrim - At Fate's Edge_is1"
                .to_owned(),
            "InstallLocation",
        )],
        GameId::TES5 => vec![RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Bethesda Softworks\\Skyrim".to_owned(),
            "Installed Path",
        )],
        GameId::Enderal => vec![RegistryPath::new(
            RegistryRootKey::CurrentUser,
            "SOFTWARE\\SureAI\\Enderal".to_owned(),
            "Install_Path",
        )],
        GameId::TES5SE => vec![RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Bethesda Softworks\\Skyrim Special Edition".to_owned(),
            "Installed Path",
        )],
        GameId::EnderalSE => vec![RegistryPath::new(
            RegistryRootKey::CurrentUser,
            "SOFTWARE\\SureAI\\EnderalSE".to_owned(),
            "Install_Path",
        )],
        GameId::TES5VR => vec![RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Bethesda Softworks\\Skyrim VR".to_owned(),
            "Installed Path",
        )],
        GameId::FO3 => vec![RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Bethesda Softworks\\Fallout3".to_owned(),
            "Installed Path",
        )],
        GameId::FONV => vec![RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Bethesda Softworks\\FalloutNV".to_owned(),
            "Installed Path",
        )],
        GameId::FO4 => vec![RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Bethesda Softworks\\Fallout4".to_owned(),
            "Installed Path",
        )],
        GameId::FO4VR => vec![RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Bethesda Softworks\\Fallout 4 VR".to_owned(),
            "Installed Path",
        )],
        GameId::Starfield | GameId::OblivionRemastered => Vec::new(),
        GameId::OpenMW => vec![
            RegistryPath::new(
                RegistryRootKey::LocalMachine,
                "Software\\OpenMW.org\\OpenMW 0.48.0".to_owned(),
                "",
            ),
            RegistryPath::new(
                RegistryRootKey::LocalMachine,
                "Software\\OpenMW.org\\OpenMW 0.49.0".to_owned(),
                "",
            ),
            RegistryPath::new(
                RegistryRootKey::LocalMachine,
                "Software\\OpenMW.org\\OpenMW 0.50.0".to_owned(),
                "",
            ),
            RegistryPath::new(
                RegistryRootKey::LocalMachine,
                "Software\\OpenMW.org\\OpenMW 0.51.0".to_owned(),
                "",
            ),
        ],
    }
}

type IsInstallFn = fn(GameId, &Path) -> bool;

fn is_steam_install(game_id: GameId, install_path: &Path) -> bool {
    match game_id {
        GameId::TES3 => install_path.join("steam_autocloud.vdf").exists(),
        GameId::Nehrim => install_path.join("steam_api.dll").exists(),
        // Only released on Steam.
        GameId::TES5 | GameId::TES5VR | GameId::FO4VR => true,
        // Most games have an installscript.vdf file in their Steam install.
        GameId::TES4
        | GameId::TES5SE
        | GameId::Enderal
        | GameId::EnderalSE
        | GameId::FO3
        | GameId::FONV
        | GameId::FO4 => install_path.join("installscript.vdf").exists(),
        GameId::Starfield => install_path.join("steam_api64.dll").exists(),
        GameId::OpenMW => false,
        GameId::OblivionRemastered => install_path
            .join("Engine")
            .join("Binaries")
            .join("ThirdParty")
            .join("Steamworks")
            .join("Steamv153")
            .join("Win64")
            .join("steam_api64.dll")
            .exists(),
    }
}

fn is_gog_install(game_id: GameId, install_path: &Path) -> bool {
    for gog_game_id in get_gog_game_ids(game_id) {
        let icon_path = install_path.join(format!("goggame-{gog_game_id}.ico"));
        if icon_path.exists() {
            return true;
        }
    }
    false
}

fn is_epic_install(game_id: GameId, install_path: &Path) -> bool {
    match game_id {
        GameId::TES5SE => install_path.join("EOSSDK-Win64-Shipping.dll").exists(),
        GameId::FO3 => install_path.join("FalloutLauncherEpic.exe").exists(),
        GameId::FONV => install_path.join("EOSSDK-Win32-Shipping.dll").exists(),
        GameId::TES3
        | GameId::TES4
        | GameId::Nehrim
        | GameId::TES5
        | GameId::Enderal
        | GameId::EnderalSE
        | GameId::TES5VR
        | GameId::FO4
        | GameId::FO4VR
        | GameId::Starfield
        | GameId::OpenMW
        | GameId::OblivionRemastered => false,
    }
}

fn is_microsoft_install(game_id: GameId, install_path: &Path) -> bool {
    match game_id {
        // tes3, tes4, fo3 and fonv install paths are localised, with the
        // appxmanifest.xml file sitting in the parent directory.
        GameId::TES3 | GameId::TES4 | GameId::FO3 | GameId::FONV => install_path
            .parent()
            .is_some_and(|p| p.join("appxmanifest.xml").exists()),
        GameId::TES5SE | GameId::FO4 | GameId::Starfield | GameId::OblivionRemastered => {
            install_path.join("appxmanifest.xml").exists()
        }
        GameId::Nehrim
        | GameId::TES5
        | GameId::Enderal
        | GameId::EnderalSE
        | GameId::TES5VR
        | GameId::FO4VR
        | GameId::OpenMW => false,
    }
}

fn find_game_install_in_registry<T: ReadRegistry>(
    registry: &T,
    game_id: GameId,
    registry_path: &RegistryPath,
) -> Option<GameInstall> {
    let path = registry.read_path_value(registry_path);

    if let Some(path) = path
        && is_valid_game_path(game_id, game_id.master_filename(), &path)
    {
        // Need to check what source the game is from.
        // The generic registry keys are not written by EGS or the MS Store,
        // so treat anything other than Steam and GOG as unknown.

        let sources: [(InstallSource, IsInstallFn); 2] = [
            (InstallSource::Steam, is_steam_install),
            (InstallSource::Gog, is_gog_install),
        ];

        let source = sources
            .into_iter()
            .find(|(_, is_install)| is_install(game_id, &path))
            .map_or(InstallSource::Unknown, |(s, _)| s);

        Some(GameInstall {
            game_id,
            source,
            install_path: path,
            local_path: None,
        })
    } else {
        None
    }
}

fn find_game_install_in_registry_any<T: ReadRegistry>(
    registry: &T,
    game_id: GameId,
) -> Option<GameInstall> {
    get_registry_paths(game_id)
        .iter()
        .find_map(|v| find_game_install_in_registry(registry, game_id, v))
}

#[cfg(windows)]
fn find_sibling_game_install(game_id: GameId) -> Option<GameInstall> {
    let path = std::env::current_dir().ok()?.parent()?.to_path_buf();

    if !is_valid_game_path(game_id, game_id.master_filename(), &path) {
        return None;
    }

    let sources: [(InstallSource, IsInstallFn); 4] = [
        (InstallSource::Steam, is_steam_install),
        (InstallSource::Gog, is_gog_install),
        (InstallSource::Epic, is_epic_install),
        (InstallSource::Microsoft, is_microsoft_install),
    ];

    let source = sources
        .into_iter()
        .find(|(_, is_install)| is_install(game_id, &path))
        .map_or(InstallSource::Unknown, |(s, _)| s);

    Some(GameInstall {
        game_id,
        source,
        install_path: path,
        local_path: None,
    })
}

#[cfg(target_os = "linux")]
fn find_openmw_linux_installs() -> Vec<GameInstall> {
    const OPENMW_PATHS: [&str; 5] = [
        // Ubuntu, Debian
        "/usr/games",
        // Ubuntu, Debian from inside a Flatpak sandbox
        "/run/host/usr/games",
        // Arch, OpenSUSE
        "/usr/bin",
        // Arch, OpenSUSE from inside a Flatpak sandbox
        "/run/host/usr/bin",
        // System Flatpak
        "/var/lib/flatpak/app/org.openmw.OpenMW/current/active/files/bin",
    ];

    let master_filename = GameId::OpenMW.master_filename();

    let mut installs = OPENMW_PATHS
        .iter()
        .filter(|p| is_valid_game_path(GameId::OpenMW, master_filename, Path::new(p)))
        .map(|p| GameInstall {
            game_id: GameId::OpenMW,
            source: InstallSource::Unknown,
            install_path: std::path::PathBuf::from(p),
            local_path: None,
        })
        .collect();

    let Some(home_dir) = dirs::home_dir() else {
        log::warn!(
            "Could not find user's home directory, skipping OpenMW user-installed Flatpak detection"
        );
        return installs;
    };

    // User Flatpak
    let path = home_dir.join(".local/share/flatpak/app/org.openmw.OpenMW/current/active/files/bin");
    if is_valid_game_path(GameId::OpenMW, master_filename, &path) {
        installs.push(GameInstall {
            game_id: GameId::OpenMW,
            source: InstallSource::Unknown,
            install_path: path,
            local_path: None,
        });
    }

    installs
}

pub(super) fn find_game_installs<T: ReadRegistry>(
    registry: &T,
    game_id: GameId,
) -> Vec<GameInstall> {
    let mut installs = Vec::new();

    #[cfg(windows)]
    {
        // Only run on Windows because it assumes the current user's %LOCALAPPDATA%
        // path is used.
        installs.extend(find_sibling_game_install(game_id));
    }
    #[cfg(target_os = "linux")]
    {
        if game_id == GameId::OpenMW {
            installs.extend(find_openmw_linux_installs());
        }
    }

    installs.extend(find_game_install_in_registry_any(registry, game_id));

    installs
}

// Check if the given game settings resolve to an installed game, and
// detect its ID and install source.
pub(super) fn detect_game_install(settings: &GameSettings) -> Option<GameInstall> {
    if !is_valid_game_path(
        settings.id(),
        settings.master_filename(),
        settings.game_path(),
    ) {
        return None;
    }

    let sources: [(InstallSource, IsInstallFn); 4] = [
        (InstallSource::Steam, is_steam_install),
        (InstallSource::Gog, is_gog_install),
        (InstallSource::Epic, is_epic_install),
        (InstallSource::Microsoft, is_microsoft_install),
    ];

    let game_id = settings.id();
    let install_path = settings.game_path();

    let source = sources
        .into_iter()
        .find(|(_, is_install)| is_install(game_id, install_path))
        .map_or(InstallSource::Unknown, |(s, _)| s);

    Some(GameInstall {
        game_id,
        source,
        install_path: install_path.to_path_buf(),
        local_path: settings.game_local_path().map(std::path::Path::to_path_buf),
    })
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use tempfile::{TempDir, tempdir};

    use super::*;
    use crate::game::ALL_GAME_IDS;
    use crate::game::detection::registry::TestRegistry;
    use crate::game::detection::tests::{assert_game_install, create_valid_game_install};
    use crate::settings::GameSettings;
    use array_parameterized_test::parameterized_test;

    struct CurrentDirGuard(PathBuf);

    impl CurrentDirGuard {
        fn enter(path: &Path) -> Self {
            let previous_path = std::env::current_dir().unwrap();
            std::env::set_current_dir(path).unwrap();
            Self(previous_path)
        }
    }

    impl Drop for CurrentDirGuard {
        fn drop(&mut self) {
            std::env::set_current_dir(&self.0).unwrap();
        }
    }

    struct GameInstallFixture {
        _tempdir: TempDir,
        game_id: GameId,
        game_path: PathBuf,
        data_path: PathBuf,
        neutral_working_directory: PathBuf,
    }

    impl GameInstallFixture {
        fn new(game_id: GameId) -> Self {
            let tempdir = tempdir().unwrap();
            let game_path = tempdir.path().join("game");
            let data_path = game_id.data_path(&game_path);

            create_valid_game_install(game_id, &game_path);

            let neutral_working_directory = tempdir.path().join("neutral").join("LOOT");
            std::fs::create_dir_all(&neutral_working_directory).unwrap();

            Self {
                _tempdir: tempdir,
                game_id,
                game_path,
                data_path,
                neutral_working_directory,
            }
        }

        fn settings(&self) -> GameSettings {
            let mut settings = GameSettings::new(self.game_id, String::new());
            settings.set_game_path(self.game_path.clone());
            settings
        }

        fn enter_neutral_working_directory(&self) -> CurrentDirGuard {
            CurrentDirGuard::enter(&self.neutral_working_directory)
        }

        fn enter_game_subdirectory(&self) -> CurrentDirGuard {
            let loot_path = self.game_path.join("LOOT");
            std::fs::create_dir_all(&loot_path).unwrap();
            CurrentDirGuard::enter(&loot_path)
        }

        fn create_steam_marker(&self) {
            let relative_path = match self.game_id {
                GameId::TES3 => PathBuf::from("steam_autocloud.vdf"),
                GameId::Nehrim => PathBuf::from("steam_api.dll"),
                GameId::Starfield => PathBuf::from("steam_api64.dll"),
                GameId::OblivionRemastered => PathBuf::from(
                    "Engine/Binaries/ThirdParty/Steamworks/Steamv153/Win64/steam_api64.dll",
                ),
                GameId::TES4
                | GameId::TES5
                | GameId::Enderal
                | GameId::TES5SE
                | GameId::EnderalSE
                | GameId::TES5VR
                | GameId::FO3
                | GameId::FONV
                | GameId::FO4
                | GameId::FO4VR
                | GameId::OpenMW => PathBuf::from("installscript.vdf"),
            };
            let marker_path = self.game_path.join(relative_path);
            std::fs::create_dir_all(marker_path.parent().unwrap()).unwrap();
            std::fs::write(marker_path, []).unwrap();
        }

        fn create_gog_marker(&self) {
            if let Some(game_id) = get_gog_game_ids(self.game_id).first() {
                std::fs::write(self.game_path.join(format!("goggame-{game_id}.ico")), []).unwrap();
            }
        }

        fn create_epic_marker(&self) {
            let marker = match self.game_id {
                GameId::TES5SE => Some("EOSSDK-Win64-Shipping.dll"),
                GameId::FO3 => Some("FalloutLauncherEpic.exe"),
                GameId::FONV => Some("EOSSDK-Win32-Shipping.dll"),
                GameId::TES3
                | GameId::TES4
                | GameId::Nehrim
                | GameId::TES5
                | GameId::Enderal
                | GameId::EnderalSE
                | GameId::TES5VR
                | GameId::FO4
                | GameId::FO4VR
                | GameId::Starfield
                | GameId::OpenMW
                | GameId::OblivionRemastered => None,
            };

            if let Some(marker) = marker {
                std::fs::write(self.game_path.join(marker), []).unwrap();
            }
        }

        fn create_microsoft_marker(&self) {
            let path = match self.game_id {
                GameId::TES5SE | GameId::FO4 | GameId::Starfield | GameId::OpenMW => {
                    self.game_path.join("appxmanifest.xml")
                }
                GameId::TES3
                | GameId::TES4
                | GameId::Nehrim
                | GameId::TES5
                | GameId::Enderal
                | GameId::EnderalSE
                | GameId::TES5VR
                | GameId::FO3
                | GameId::FONV
                | GameId::FO4VR
                | GameId::OblivionRemastered => {
                    self.game_path.parent().unwrap().join("appxmanifest.xml")
                }
            };
            std::fs::write(path, []).unwrap();
        }

        fn registry_with_game_path(&self, path: &Path) -> TestRegistry {
            let mut registry = TestRegistry::default();
            if let Some(registry_path) = get_registry_paths(self.game_id).into_iter().next() {
                registry.set_string_value(registry_path, path.to_string_lossy().into_owned());
            }
            registry
        }

        fn registry_with_invalid_game_path(&self) -> TestRegistry {
            let mut registry = TestRegistry::default();
            if let Some(registry_path) = get_registry_paths(self.game_id).into_iter().next() {
                registry.set_string_value(registry_path, "invalid".to_owned());
            }
            registry
        }
    }

    fn assert_install(
        install: &GameInstall,
        game_id: GameId,
        source: InstallSource,
        install_path: &Path,
    ) {
        assert_game_install(install, game_id, source, install_path, None);
    }

    fn expected_default_source(game_id: GameId) -> InstallSource {
        if matches!(game_id, GameId::TES5 | GameId::TES5VR | GameId::FO4VR) {
            InstallSource::Steam
        } else {
            InstallSource::Unknown
        }
    }

    fn expected_gog_source(game_id: GameId) -> InstallSource {
        if matches!(game_id, GameId::TES5 | GameId::TES5VR | GameId::FO4VR) {
            InstallSource::Steam
        } else if get_gog_game_ids(game_id).is_empty() {
            InstallSource::Unknown
        } else {
            InstallSource::Gog
        }
    }

    fn expected_epic_source(game_id: GameId) -> InstallSource {
        if matches!(game_id, GameId::TES5 | GameId::TES5VR | GameId::FO4VR) {
            InstallSource::Steam
        } else if matches!(game_id, GameId::TES5SE | GameId::FO3 | GameId::FONV) {
            InstallSource::Epic
        } else {
            InstallSource::Unknown
        }
    }

    fn expected_microsoft_source(game_id: GameId) -> InstallSource {
        if matches!(game_id, GameId::TES5 | GameId::TES5VR | GameId::FO4VR) {
            InstallSource::Steam
        } else if matches!(
            game_id,
            GameId::TES3
                | GameId::TES4
                | GameId::TES5SE
                | GameId::FO3
                | GameId::FONV
                | GameId::FO4
                | GameId::Starfield
        ) {
            InstallSource::Microsoft
        } else {
            InstallSource::Unknown
        }
    }

    mod find_game_installs {

        use crate::tests::assert_eq_empty_slice;

        use super::*;

        // The current directory is the same for all threads, and Rust tests run
        // in parallel using multiple threads by default, so this will not play
        // nice with any other test involving the current directory or paths
        // relative to it.
        // This wasn't a problem in the C++ tests because they were run in
        // parallel using multiple processes.
        // This lock only protects the tests that use it - it will need to be
        // exposed to tests outside of this module if any that must rely on the
        // current directory are added.
        static CURRENT_DIR_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

        #[cfg(windows)]
        fn assert_single_install(
            installs: &[GameInstall],
            game_id: GameId,
            source: InstallSource,
            install_path: &Path,
        ) {
            assert_eq!(1, installs.len());
            assert_install(&installs[0], game_id, source, install_path);
        }

        fn assert_install_at_path(
            installs: &[GameInstall],
            game_id: GameId,
            source: InstallSource,
            install_path: &Path,
        ) {
            let matching_installs: Vec<_> = installs
                .iter()
                .filter(|install| install.install_path == install_path)
                .collect();
            assert_eq!(1, matching_installs.len());
            assert_install(matching_installs[0], game_id, source, install_path);
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_not_find_invalid_sibling_games(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_game_subdirectory();
            std::fs::remove_dir_all(&fixture.data_path).unwrap();

            let installs = find_game_installs(&TestRegistry::default(), game_id);

            assert_eq_empty_slice!(GameInstall, installs);
        }

        #[cfg(windows)]
        #[parameterized_test(ALL_GAME_IDS)]
        fn should_find_valid_sibling_games(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_game_subdirectory();

            let installs = find_game_installs(&TestRegistry::default(), game_id);

            assert_single_install(
                &installs,
                game_id,
                expected_default_source(game_id),
                &fixture.game_path,
            );
        }

        #[cfg(not(windows))]
        #[parameterized_test(ALL_GAME_IDS)]
        fn should_not_find_sibling_games(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_game_subdirectory();

            let installs = find_game_installs(&TestRegistry::default(), game_id);

            assert_eq_empty_slice!(GameInstall, installs);
        }

        #[cfg(windows)]
        #[parameterized_test(ALL_GAME_IDS)]
        fn should_identify_steam_sibling_games(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_game_subdirectory();
            fixture.create_steam_marker();

            let installs = find_game_installs(&TestRegistry::default(), game_id);
            let expected_source = if game_id == GameId::OpenMW {
                InstallSource::Unknown
            } else {
                InstallSource::Steam
            };

            assert_single_install(&installs, game_id, expected_source, &fixture.game_path);
        }

        #[cfg(windows)]
        #[parameterized_test(ALL_GAME_IDS)]
        fn should_identify_gog_sibling_games(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_game_subdirectory();
            fixture.create_gog_marker();

            let installs = find_game_installs(&TestRegistry::default(), game_id);

            assert_single_install(
                &installs,
                game_id,
                expected_gog_source(game_id),
                &fixture.game_path,
            );
        }

        #[cfg(windows)]
        #[parameterized_test(ALL_GAME_IDS)]
        fn should_identify_epic_sibling_games(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_game_subdirectory();
            fixture.create_epic_marker();

            let installs = find_game_installs(&TestRegistry::default(), game_id);

            assert_single_install(
                &installs,
                game_id,
                expected_epic_source(game_id),
                &fixture.game_path,
            );
        }

        #[cfg(windows)]
        #[parameterized_test(ALL_GAME_IDS)]
        fn should_identify_microsoft_sibling_games(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_game_subdirectory();
            fixture.create_microsoft_marker();

            let installs = find_game_installs(&TestRegistry::default(), game_id);

            assert_single_install(
                &installs,
                game_id,
                expected_microsoft_source(game_id),
                &fixture.game_path,
            );
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_find_valid_registry_games(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_neutral_working_directory();
            let registry = fixture.registry_with_game_path(&fixture.game_path);

            let installs = find_game_installs(&registry, game_id);
            if get_registry_paths(game_id).is_empty() {
                assert_eq_empty_slice!(GameInstall, installs);
            } else {
                assert_install_at_path(
                    &installs,
                    game_id,
                    expected_default_source(game_id),
                    &fixture.game_path,
                );
            }
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_ignore_invalid_registry_paths(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_neutral_working_directory();
            let registry = fixture.registry_with_invalid_game_path();

            let installs = find_game_installs(&registry, game_id);

            assert_eq_empty_slice!(GameInstall, installs);
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_identify_steam_registry_games(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_neutral_working_directory();
            fixture.create_steam_marker();
            let registry = fixture.registry_with_game_path(&fixture.game_path);

            let installs = find_game_installs(&registry, game_id);
            if get_registry_paths(game_id).is_empty() {
                assert_eq_empty_slice!(GameInstall, installs);
            } else {
                let expected_source = if game_id == GameId::OpenMW {
                    InstallSource::Unknown
                } else {
                    InstallSource::Steam
                };
                assert_install_at_path(&installs, game_id, expected_source, &fixture.game_path);
            }
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_identify_gog_registry_games(game_id: GameId) {
            let _current_dir_lock = CURRENT_DIR_LOCK.lock().unwrap();

            let fixture = GameInstallFixture::new(game_id);
            let _current_dir = fixture.enter_neutral_working_directory();
            fixture.create_gog_marker();
            let registry = fixture.registry_with_game_path(&fixture.game_path);

            let installs = find_game_installs(&registry, game_id);
            if get_registry_paths(game_id).is_empty() {
                assert_eq_empty_slice!(GameInstall, installs);
            } else {
                assert_install_at_path(
                    &installs,
                    game_id,
                    expected_gog_source(game_id),
                    &fixture.game_path,
                );
            }
        }
    }

    mod detect_game_install {

        use super::*;

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_reject_invalid_game_paths(game_id: GameId) {
            let settings = GameSettings::new(game_id, String::new());

            assert!(detect_game_install(&settings).is_none());
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_find_valid_games(game_id: GameId) {
            let fixture = GameInstallFixture::new(game_id);

            let install = detect_game_install(&fixture.settings()).unwrap();

            assert_install(
                &install,
                game_id,
                expected_default_source(game_id),
                &fixture.game_path,
            );
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_detect_steam_games(game_id: GameId) {
            let fixture = GameInstallFixture::new(game_id);
            fixture.create_steam_marker();

            let install = detect_game_install(&fixture.settings()).unwrap();
            let expected_source = if game_id == GameId::OpenMW {
                InstallSource::Unknown
            } else {
                InstallSource::Steam
            };

            assert_install(&install, game_id, expected_source, &fixture.game_path);
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_detect_gog_games(game_id: GameId) {
            let fixture = GameInstallFixture::new(game_id);
            fixture.create_gog_marker();

            let install = detect_game_install(&fixture.settings()).unwrap();

            assert_install(
                &install,
                game_id,
                expected_gog_source(game_id),
                &fixture.game_path,
            );
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_detect_epic_games(game_id: GameId) {
            let fixture = GameInstallFixture::new(game_id);
            fixture.create_epic_marker();

            let install = detect_game_install(&fixture.settings()).unwrap();

            assert_install(
                &install,
                game_id,
                expected_epic_source(game_id),
                &fixture.game_path,
            );
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_detect_microsoft_games(game_id: GameId) {
            let fixture = GameInstallFixture::new(game_id);
            fixture.create_microsoft_marker();

            let install = detect_game_install(&fixture.settings()).unwrap();

            assert_install(
                &install,
                game_id,
                expected_microsoft_source(game_id),
                &fixture.game_path,
            );
        }
    }
}
