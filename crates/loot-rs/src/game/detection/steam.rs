use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use crate::Error;
use crate::game::detection::registry::RegistryRootKey;
use crate::game::{ALL_GAME_IDS, GameId};

use super::registry::{ReadRegistry, RegistryPath};
use super::{GameInstall, InstallSource, is_valid_game_path};

static STEAM_GAME_ID_MAP: LazyLock<HashMap<String, GameId>> = LazyLock::new(|| {
    ALL_GAME_IDS
        .into_iter()
        .flat_map(|g| {
            get_steam_game_ids(g)
                .into_iter()
                .map(move |s| (s.to_owned(), g))
        })
        .collect()
});

fn get_steam_game_ids(game_id: GameId) -> Vec<&'static str> {
    match game_id {
        GameId::TES3 => vec!["22320"],
        GameId::TES4 => vec![
            // GOTY edition
            "22330", // GOTY edition deluxe
            "900883",
        ],
        GameId::Nehrim => vec!["1014940"],
        GameId::TES5 => vec!["72850"],
        GameId::Enderal => vec!["933480"],
        GameId::TES5SE => vec!["489830"],
        GameId::EnderalSE => vec!["976620"],
        GameId::TES5VR => vec!["611670"],
        GameId::FO3 => vec![
            // Original release
            "22300", // GOTY edition
            "22370",
        ],
        GameId::FONV => vec![
            // Original release
            "22380", // PCR release (Polish, Czech, Russian?)
            "22490",
        ],
        GameId::FO4 => vec!["377160"],
        GameId::FO4VR => vec!["611660"],
        GameId::Starfield => vec!["1716740"],
        GameId::OpenMW => vec![],
        GameId::OblivionRemastered => vec!["2623190"],
    }
}

#[cfg(not(windows))]
fn get_app_data_folder_name(game_id: GameId) -> Option<&'static str> {
    match game_id {
        GameId::TES3 | GameId::OpenMW | GameId::OblivionRemastered => None,
        GameId::TES4 | GameId::Nehrim => Some("Oblivion"),
        GameId::TES5 => Some("Skyrim"),
        GameId::Enderal => Some("enderal"),
        GameId::TES5SE => Some("Skyrim Special Edition"),
        GameId::EnderalSE => Some("Enderal Special Edition"),
        GameId::TES5VR => Some("Skyrim VR"),
        GameId::FO3 => Some("Fallout3"),
        GameId::FONV => Some("FalloutNV"),
        GameId::FO4 => Some("Fallout4"),
        GameId::FO4VR => Some("Fallout4VR"),
        GameId::Starfield => Some("Starfield"),
    }
}

fn get_registry_values(game_id: GameId) -> Vec<RegistryPath> {
    get_steam_game_ids(game_id)
        .into_iter()
        .map(|steam_id| {
            RegistryPath::new(
                RegistryRootKey::LocalMachine,
                format!(
                    "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steam App {steam_id}"
                ),
                "InstallLocation",
            )
        })
        .collect()
}

fn parse_library_folders_vdf<R: Read>(reader: R) -> Vec<PathBuf> {
    let content = match std::io::read_to_string(reader) {
        Ok(v) => v,
        Err(e) => {
            log::error!("Failed to read Steam libraryfolders.vdf file: {e}");
            return Vec::new();
        }
    };

    let vdf = match keyvalues_parser::parse(&content).map(keyvalues_parser::Vdf::from) {
        Ok(v) => v,
        Err(e) => {
            log::error!("Failed to parse Steam libraryfolders.vdf file: {e}");
            return Vec::new();
        }
    };

    if vdf.key != "libraryfolders" {
        log::error!(
            "Steam library folders VDF file has unexpected root node name {}",
            vdf.key
        );
        return Vec::new();
    }

    let Some(library_folders) = vdf.value.get_obj() else {
        log::error!(
            "Steam library folders VDF file has an unexpected non-object root node named {}",
            vdf.key
        );
        return Vec::new();
    };

    let mut app_manifest_paths = Vec::new();
    for library in library_folders.0.values().filter_map(|l| l.first()) {
        if let Some(path) = library
            .get_obj()
            .and_then(|o| property_as_str(o, "path").ok())
        {
            app_manifest_paths.push(PathBuf::from(path));
        } else {
            log::error!(
                "Steam library folders VDF file has an object with no 'path' key, skipping it"
            );
        }
    }
    app_manifest_paths.sort();
    app_manifest_paths
}

#[derive(Debug)]
struct SteamAppManifest {
    app_id: String,
    install_dir: String,
}

fn parse_app_manifest<R: Read>(reader: R) -> Result<SteamAppManifest, Error> {
    let content = std::io::read_to_string(reader)?;

    let vdf = keyvalues_parser::parse(&content).map(keyvalues_parser::Vdf::from)?;

    if vdf.key != "AppState" {
        return Err(format!(
            "Steam app manifest ACF file has unexpected root node name {}",
            vdf.key
        )
        .into());
    }

    let Some(app_state) = vdf.value.get_obj() else {
        return Err("Steam app manifest ACF file has unexpected root node type".into());
    };

    let app_id = property_as_str(app_state, "appid")?.to_owned();
    let install_dir = property_as_str(app_state, "installdir")?.to_owned();

    Ok(SteamAppManifest {
        app_id,
        install_dir,
    })
}

fn property_as_str<'a>(
    object: &'a keyvalues_parser::Obj,
    key: &'static str,
) -> Result<&'a str, Error> {
    let Some(values) = object.get(key) else {
        return Err(format!("Keyvalues object does not have a \"{key}\" key").into());
    };

    let Some(value) = values.first() else {
        return Err(format!("Keyvalues object's \"{key}\" key has no value").into());
    };

    let Some(string) = value.get_str() else {
        return Err(format!("Keyvalues object's \"{key}\" key's value is not a string").into());
    };

    Ok(string)
}

fn fix_nehrim_install_path(game_id: GameId, install_path: PathBuf) -> PathBuf {
    // The Steam install of Nehrim puts all the game files inside a NehrimFiles
    // subdirectory.
    if game_id == GameId::Nehrim {
        install_path.join("NehrimFiles")
    } else {
        install_path
    }
}

#[cfg(windows)]
pub(super) fn get_steam_install_paths<T: ReadRegistry>(registry: &T) -> Vec<PathBuf> {
    registry
        .read_path_value(&RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Valve\\Steam".to_owned(),
            "InstallPath",
        ))
        .into_iter()
        .collect()
}

#[cfg(not(windows))]
pub(super) fn get_steam_install_paths<T: ReadRegistry>(_registry: &T) -> Vec<PathBuf> {
    let mut paths = Vec::new();

    if let Some(local_app_data) = dirs::data_local_dir() {
        paths.push(local_app_data.join("Steam"));
    }

    if let Some(home) = dirs::home_dir() {
        paths.push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
    }

    paths
}

pub(super) fn get_steam_library_paths(steam_install_path: &Path) -> Vec<PathBuf> {
    let vdf_path = steam_install_path.join("config").join("libraryfolders.vdf");

    log::trace!("Reading libraryfolders.vdf file at {}", vdf_path.display());

    let Ok(file) = File::open(&vdf_path) else {
        log::warn!(
            "The file at {} could not be opened for reading",
            vdf_path.display()
        );
        return Vec::new();
    };

    parse_library_folders_vdf(BufReader::new(file))
}

pub(super) fn get_steam_app_manifest_paths(
    steam_library_path: &Path,
    game_id: GameId,
) -> Vec<PathBuf> {
    get_steam_game_ids(game_id)
        .into_iter()
        .map(|app_id| {
            steam_library_path
                .join("steamapps")
                .join(format!("appmanifest_{app_id}.acf"))
        })
        .collect()
}

pub(super) fn find_game_install(manifest_path: &Path) -> Option<GameInstall> {
    if !manifest_path.exists() {
        log::debug!(
            "The Steam app manifest at {} does not exist",
            manifest_path.display()
        );
        return None;
    }

    let file = match File::open(manifest_path) {
        Ok(f) => f,
        Err(e) => {
            log::error!(
                "The Steam app manifest at {} could not be opened for reading: {}",
                manifest_path.display(),
                e
            );
            return None;
        }
    };

    let manifest = match parse_app_manifest(BufReader::new(file)) {
        Ok(m) => m,
        Err(e) => {
            log::error!(
                "Failed to read data from the Steam app manifest at {}: {}",
                manifest_path.display(),
                e
            );
            return None;
        }
    };

    if manifest.app_id.is_empty() {
        log::error!(
            "The Steam app manifest at {} has an empty appid",
            manifest_path.display()
        );
        return None;
    }

    if manifest.install_dir.is_empty() {
        log::error!(
            "The Steam app manifest at {} has an empty installdir",
            manifest_path.display()
        );
        return None;
    }

    let Some(&game_id) = STEAM_GAME_ID_MAP.get(&manifest.app_id) else {
        log::error!(
            "The Steam app manifest at {} is not for a supported game",
            manifest_path.display()
        );
        return None;
    };

    let mut install_path = manifest_path
        .parent()?
        .join("common")
        .join(&manifest.install_dir);

    install_path = fix_nehrim_install_path(game_id, install_path);

    if !is_valid_game_path(game_id, game_id.master_filename(), &install_path) {
        log::debug!(
            "The install path given in the Steam app manifest at {} is not valid",
            manifest_path.display()
        );
        return None;
    }

    #[cfg(windows)]
    let local_path = None;

    #[cfg(not(windows))]
    let local_path = get_app_data_folder_name(game_id).and_then(|folder_name| {
        let parent = manifest_path.parent()?;

        Some(
            parent
                .join("compatdata")
                .join(&manifest.app_id)
                .join("pfx/drive_c/users/steamuser/AppData/Local")
                .join(folder_name),
        )
    });

    Some(GameInstall {
        game_id,
        source: InstallSource::Steam,
        install_path,
        local_path,
    })
}

pub(super) fn find_game_installs<T: ReadRegistry>(
    registry: &T,
    game_id: GameId,
) -> Vec<GameInstall> {
    let registry_values = get_registry_values(game_id);

    registry
        .read_path_values(&registry_values)
        .into_iter()
        .map(|p| fix_nehrim_install_path(game_id, p))
        .filter(|p| is_valid_game_path(game_id, game_id.master_filename(), p))
        .map(|install_path| GameInstall {
            game_id,
            source: InstallSource::Steam,
            install_path,
            local_path: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use tempfile::{TempDir, tempdir};

    use super::*;
    use crate::game::detection::registry::TestRegistry;
    use crate::game::detection::tests::{assert_game_install, create_valid_game_install};
    use crate::tests::assert_eq_empty_slice;

    struct FindGameInstallFixture {
        _tempdir: TempDir,
        #[cfg(not(windows))]
        steamapps_path: PathBuf,
        install_path: PathBuf,
        manifest_path: PathBuf,
    }

    impl FindGameInstallFixture {
        fn new() -> Self {
            let tempdir = tempdir().unwrap();
            let steamapps_path = tempdir.path().join("steamapps");
            let install_path = steamapps_path.join("common").join("Skyrim Special Edition");
            let manifest_path = steamapps_path.join("appmanifest.acf");

            create_valid_game_install(GameId::TES5SE, &install_path);

            Self {
                _tempdir: tempdir,
                #[cfg(not(windows))]
                steamapps_path,
                install_path,
                manifest_path,
            }
        }

        fn write_manifest(&self, contents: &str) {
            fs::write(&self.manifest_path, contents).unwrap();
        }
    }

    fn write_library_folders(root_path: &Path, contents: &str) {
        let config_path = root_path.join("config");
        fs::create_dir_all(&config_path).unwrap();
        fs::write(config_path.join("libraryfolders.vdf"), contents).unwrap();
    }

    mod get_steam_install_paths {
        use super::*;

        #[cfg(windows)]
        #[test]
        fn should_return_an_empty_vec_when_there_are_no_registry_entries() {
            assert_eq_empty_slice!(PathBuf, get_steam_install_paths(&TestRegistry::default()));
        }

        #[cfg(windows)]
        #[test]
        fn should_use_the_registry_value() {
            let mut registry = TestRegistry::default();
            let expected_path = PathBuf::from("C:\\Program Files (x86)\\Steam");
            registry.set_string_value(
                RegistryPath::new(
                    RegistryRootKey::LocalMachine,
                    "Software\\Valve\\Steam".to_owned(),
                    "InstallPath",
                ),
                expected_path.to_string_lossy().into_owned(),
            );

            assert_eq!(vec![expected_path], get_steam_install_paths(&registry));
        }

        #[cfg(not(windows))]
        #[test]
        fn should_use_the_platform_user_directories() {
            let mut expected_paths = Vec::new();
            if let Some(data_path) = dirs::data_local_dir() {
                expected_paths.push(data_path.join("Steam"));
            }
            if let Some(home_path) = dirs::home_dir() {
                expected_paths
                    .push(home_path.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
            }

            assert_eq!(
                expected_paths,
                get_steam_install_paths(&TestRegistry::default())
            );
        }
    }

    mod get_steam_library_paths {
        use super::*;

        #[test]
        fn should_return_an_empty_vec_when_there_is_no_library_folders_file() {
            let tempdir = tempdir().unwrap();

            assert_eq_empty_slice!(PathBuf, get_steam_library_paths(tempdir.path()));
        }

        #[test]
        fn steam_library_paths_require_the_libraryfolders_root_node() {
            let tempdir = tempdir().unwrap();
            write_library_folders(
                tempdir.path(),
                r#"
"wrong name"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"label"		""
		"contentid"		"1137098260226172853"
		"totalsize"		"0"
		"update_clean_bytes_tally"		"3302272801"
		"time_last_update_corruption"		"0"
		"apps"
		{
			"228980"		"181169252"
		}
	}
	"1"
	{
		"path"		"D:\\Games\\Steam"
		"label"		""
		"contentid"		"7286921146364631392"
		"totalsize"		"252496048128"
		"update_clean_bytes_tally"		"66203891438"
		"time_last_update_corruption"		"1637608828"
		"apps"
		{
			"203770"		"2554786621"
			"221640"		"22708311"
			"226840"		"4035469646"
			"489830"		"15345519558"
			"508440"		"4782028087"
			"736260"		"111159842"
			"763890"		"2204294236"
			"1985690"		"1902985401"
		}
	}
}
"#,
            );

            assert_eq_empty_slice!(PathBuf, get_steam_library_paths(tempdir.path()));
        }

        #[test]
        fn should_skip_entries_without_a_path() {
            let tempdir = tempdir().unwrap();
            write_library_folders(
                tempdir.path(),
                r#"
"libraryfolders"
{
	"0"
	{
		"label"		""
		"contentid"		"1137098260226172853"
		"totalsize"		"0"
		"update_clean_bytes_tally"		"3302272801"
		"time_last_update_corruption"		"0"
		"apps"
		{
			"228980"		"181169252"
			"22330"		"181169252"
		}
	}
	"1"
	{
		"path"		"D:\\Games\\Steam"
		"label"		""
		"contentid"		"7286921146364631392"
		"totalsize"		"252496048128"
		"update_clean_bytes_tally"		"66203891438"
		"time_last_update_corruption"		"1637608828"
		"apps"
		{
			"203770"		"2554786621"
			"221640"		"22708311"
			"226840"		"4035469646"
			"489830"		"15345519558"
			"508440"		"4782028087"
			"736260"		"111159842"
			"763890"		"2204294236"
			"1985690"		"1902985401"
		}
	}
}
"#,
            );

            assert_eq!(
                vec![PathBuf::from("D:\\Games\\Steam")],
                get_steam_library_paths(tempdir.path())
            );
        }

        #[test]
        fn should_return_all_paths_in_sorted_order() {
            let tempdir = tempdir().unwrap();
            write_library_folders(
                tempdir.path(),
                r#"
"libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"label"		""
		"contentid"		"1137098260226172853"
		"totalsize"		"0"
		"update_clean_bytes_tally"		"3302272801"
		"time_last_update_corruption"		"0"
		"apps"
		{
			"228980"		"181169252"
			"22330"		"181169252"
		}
	}
	"1"
	{
		"path"		"D:\\Games\\Steam"
		"label"		""
		"contentid"		"7286921146364631392"
		"totalsize"		"252496048128"
		"update_clean_bytes_tally"		"66203891438"
		"time_last_update_corruption"		"1637608828"
		"apps"
		{
			"203770"		"2554786621"
			"221640"		"22708311"
			"226840"		"4035469646"
			"489830"		"15345519558"
			"508440"		"4782028087"
			"736260"		"111159842"
			"763890"		"2204294236"
			"1985690"		"1902985401"
		}
	}
}
"#,
            );

            assert_eq!(
                vec![
                    PathBuf::from("C:\\Program Files (x86)\\Steam"),
                    PathBuf::from("D:\\Games\\Steam"),
                ],
                get_steam_library_paths(tempdir.path())
            );
        }
    }

    #[test]
    fn should_include_supported_app_ids() {
        let paths = get_steam_app_manifest_paths(&PathBuf::from("test"), GameId::TES4);

        assert_eq!(
            paths,
            vec![
                PathBuf::from("test/steamapps/appmanifest_22330.acf"),
                PathBuf::from("test/steamapps/appmanifest_900883.acf"),
            ]
        );
    }

    mod find_game_install {
        use super::*;

        #[test]
        fn should_return_none_when_manifest_is_missing() {
            let fixture = FindGameInstallFixture::new();

            assert!(find_game_install(&fixture.manifest_path).is_none());
        }

        #[test]
        fn should_return_none_when_manifest_has_wrong_root() {
            let fixture = FindGameInstallFixture::new();
            fixture.write_manifest(
                r#"
"wrong root"
{
    "appid" "489830"
    "installdir" "Skyrim Special Edition"
}
"#,
            );

            assert!(find_game_install(&fixture.manifest_path).is_none());
        }

        #[test]
        fn should_return_none_when_manifest_has_no_app_id() {
            let fixture = FindGameInstallFixture::new();
            fixture.write_manifest(
                r#"
"AppState"
{
    "installdir" "Skyrim Special Edition"
}
"#,
            );

            assert!(find_game_install(&fixture.manifest_path).is_none());
        }

        #[test]
        fn should_return_none_when_app_id_is_empty() {
            let fixture = FindGameInstallFixture::new();
            fixture.write_manifest(
                r#"
"AppState"
{
    "appid" ""
    "installdir" "Skyrim Special Edition"
}
"#,
            );

            assert!(find_game_install(&fixture.manifest_path).is_none());
        }

        #[test]
        fn should_return_none_when_manifest_has_no_install_dir() {
            let fixture = FindGameInstallFixture::new();
            fixture.write_manifest(
                r#"
"AppState"
{
    "appid" "489830"
}
"#,
            );

            assert!(find_game_install(&fixture.manifest_path).is_none());
        }

        #[test]
        fn should_return_none_when_install_dir_is_empty() {
            let fixture = FindGameInstallFixture::new();
            fixture.write_manifest(
                r#"
"AppState"
{
    "appid" "489830"
    "installdir" ""
}
"#,
            );

            assert!(find_game_install(&fixture.manifest_path).is_none());
        }

        #[test]
        fn should_return_none_for_an_unsupported_app_id() {
            let fixture = FindGameInstallFixture::new();
            fixture.write_manifest(
                r#"
"AppState"
{
    "appid" "736260"
    "installdir" "Baba Is You"
}
"#,
            );

            assert!(find_game_install(&fixture.manifest_path).is_none());
        }

        #[test]
        fn should_return_none_for_an_invalid_game_install_path() {
            let fixture = FindGameInstallFixture::new();
            fixture.write_manifest(
                r#"
"AppState"
{
    "appid" "489830"
    "installdir" "invalid"
}
"#,
            );

            assert!(find_game_install(&fixture.manifest_path).is_none());
        }

        #[test]
        fn should_return_install_details_for_a_supported_game() {
            let fixture = FindGameInstallFixture::new();
            fixture.write_manifest(
                r#"
"AppState"
{
    "appid" "489830"
    "installdir" "Skyrim Special Edition"
}
"#,
            );

            let install = find_game_install(&fixture.manifest_path).unwrap();

            #[cfg(windows)]
            assert_game_install(
                &install,
                GameId::TES5SE,
                InstallSource::Steam,
                &fixture.install_path,
                None,
            );
            #[cfg(not(windows))]
            assert_game_install(
                &install,
                GameId::TES5SE,
                InstallSource::Steam,
                &fixture.install_path,
                Some(
                    fixture
                        .steamapps_path
                        .join("compatdata")
                        .join("489830")
                        .join("pfx/drive_c/users/steamuser/AppData/Local/Skyrim Special Edition")
                        .as_path(),
                ),
            );
        }
    }

    mod find_game_installs {
        use array_parameterized_test::parameterized_test;

        use super::*;

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_return_empty_vec_when_there_are_no_registry_entries(game_id: GameId) {
            assert_eq_empty_slice!(
                GameInstall,
                find_game_installs(&TestRegistry::default(), game_id)
            );
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_ignore_invalid_registry_paths(game_id: GameId) {
            let mut registry = TestRegistry::default();
            if let Some(registry_path) = get_registry_values(game_id).into_iter().next() {
                registry.set_string_value(registry_path, "invalid".to_owned());
            }

            assert_eq_empty_slice!(GameInstall, find_game_installs(&registry, game_id));
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_return_valid_registry_installs(game_id: GameId) {
            let tempdir = tempdir().unwrap();
            let game_path = tempdir.path().join("game");
            let expected_install_path = if game_id == GameId::Nehrim {
                game_path.join("NehrimFiles")
            } else {
                game_path.clone()
            };
            create_valid_game_install(game_id, &expected_install_path);

            let Some(registry_path) = get_registry_values(game_id).into_iter().next() else {
                assert_eq_empty_slice!(
                    GameInstall,
                    find_game_installs(&TestRegistry::default(), game_id)
                );
                return;
            };

            let mut registry = TestRegistry::default();
            registry.set_string_value(registry_path, game_path.to_string_lossy().into_owned());

            let installs = find_game_installs(&registry, game_id);

            assert_eq!(1, installs.len());
            assert_game_install(
                &installs[0],
                game_id,
                InstallSource::Steam,
                &expected_install_path,
                None,
            );
        }
    }
}
