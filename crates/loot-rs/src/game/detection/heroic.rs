use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use serde_json::{Map, Value};

use crate::Error;
use crate::game::{ALL_GAME_IDS, GameId};

use super::epic_games_launcher::{EgsGameId, find_game_install_path};
use super::gog::get_gog_game_ids;
use super::{GameInstall, InstallSource, is_valid_game_path};

static GOG_GAME_ID_MAP: LazyLock<HashMap<String, GameId>> = LazyLock::new(|| {
    ALL_GAME_IDS
        .into_iter()
        .flat_map(|ga| {
            get_gog_game_ids(ga)
                .iter()
                .map(move |go| ((*go).to_owned(), ga))
        })
        .collect()
});
static EGS_GAME_ID_MAP: LazyLock<HashMap<String, GameId>> = LazyLock::new(|| {
    ALL_GAME_IDS
        .into_iter()
        .filter_map(|g| EgsGameId::from_game_id(g).map(|e| (e.egs_app_name().to_owned(), g)))
        .collect()
});

struct HeroicGame {
    game_id: GameId,
    app_name: String,
    install_path: PathBuf,
}

fn read_json_object_from_file(path: &Path) -> Result<Map<String, Value>, Error> {
    log::trace!("Reading Heroic file at {}.", path.display());

    let content = std::fs::read(path)
        .map_err(|e| format!("Failed to read Heroic file at {}: {}", path.display(), e))?;
    let object = serde_json::from_slice::<Value>(&content)
        .map_err(|e| {
            format!(
                "Failed to parse Heroic file at {} as JSON: {}",
                path.display(),
                e
            )
        })?
        .as_object()
        .cloned()
        .unwrap_or_default();

    Ok(object)
}

fn get_game_metadata(
    ref_value: &Value,
    app_name_key: &str,
    game_id_map: &HashMap<String, GameId>,
) -> Option<HeroicGame> {
    let Some(app_name) = ref_value.get(app_name_key) else {
        log::trace!("Could not find key {app_name_key} in {ref_value}");
        return None;
    };

    let Some(app_name) = app_name.as_str() else {
        log::trace!("Skipping app name {app_name} as it is not a string");
        return None;
    };

    let Some(game_id) = game_id_map.get(app_name) else {
        log::trace!("Skipping app name {app_name} as it is not a supported game");
        return None;
    };

    let Some(install_path) = ref_value.get("install_path") else {
        log::trace!("Skipping app name {app_name} as it has no install_path key");
        return None;
    };

    let Some(install_path) = install_path.as_str().map(PathBuf::from) else {
        log::trace!("Skipping app name {app_name} as its install_path value is not a string");
        return None;
    };

    Some(HeroicGame {
        game_id: *game_id,
        app_name: app_name.to_owned(),
        install_path,
    })
}

#[cfg(windows)]
pub(super) fn get_heroic_games_launcher_config_paths() -> Vec<PathBuf> {
    if let Some(user_config_path) = dirs::config_dir() {
        vec![user_config_path.join("heroic")]
    } else {
        Vec::new()
    }
}

#[cfg(not(windows))]
pub(super) fn get_heroic_games_launcher_config_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(user_config_path) = dirs::config_dir() {
        paths.push(user_config_path.join("heroic"));
    }
    if let Some(home_path) = dirs::home_dir() {
        paths.push(home_path.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"));
    }
    paths
}

fn get_installed_gog_games(heroic_config_path: &Path) -> Result<Vec<HeroicGame>, Error> {
    let installed_games_path = heroic_config_path.join("gog_store/installed.json");

    let json = read_json_object_from_file(&installed_games_path)?;

    let games = match json.get("installed").and_then(|v| v.as_array()) {
        Some(installed) => installed
            .iter()
            .filter_map(|v| get_game_metadata(v, "appName", &GOG_GAME_ID_MAP))
            .collect(),
        None => Vec::new(),
    };

    Ok(games)
}

fn get_installed_egs_games(heroic_config_path: &Path) -> Result<Vec<HeroicGame>, Error> {
    let installed_games_path = heroic_config_path
        .join("legendaryConfig")
        .join("legendary")
        .join("installed.json");

    log::trace!(
        "Reading Heroic installed EGS games file at {}.",
        installed_games_path.display()
    );

    let json = read_json_object_from_file(&installed_games_path)?;

    let games = json
        .iter()
        .filter_map(|(_, v)| get_game_metadata(v, "app_name", &EGS_GAME_ID_MAP))
        .collect();

    Ok(games)
}

#[cfg(not(windows))]
fn get_game_local_path(
    heroic_config_path: &Path,
    app_name: &str,
    game_folder_name: &str,
) -> Result<PathBuf, Error> {
    let game_config_path = heroic_config_path
        .join("GamesConfig")
        .join(format!("{app_name}.json"));

    log::trace!(
        "Reading Heroic game config file at {}.",
        game_config_path.display()
    );

    let json = read_json_object_from_file(&game_config_path)?;

    let Some(config) = json.get(app_name) else {
        log::error!(
            "Could not find app name {} in file {}",
            app_name,
            game_config_path.display()
        );
        return Err(format!(
            "Could not find expected app name in Heroic game config file at {}",
            game_config_path.display()
        )
        .into());
    };

    let Some(wine_prefix) = config.get("winePrefix") else {
        log::error!(
            "Could not find winePrefix for app name {} in file {}",
            app_name,
            game_config_path.display()
        );
        return Err(format!(
            "Could not find winePrefix in Heroic game config file at {}",
            game_config_path.display()
        )
        .into());
    };

    let Some(wine_prefix) = wine_prefix.as_str() else {
        log::error!(
            "Could not find read winePrefix as string for app name {} in file {}",
            app_name,
            game_config_path.display()
        );
        return Err(format!(
            "Could not read winePrefix as string in Heroic game config file at {}",
            game_config_path.display()
        )
        .into());
    };

    Ok(PathBuf::from(wine_prefix)
        .join("pfx/drive_c/users/steamuser/AppData/Local")
        .join(game_folder_name))
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "The non-Windows version can error"
)]
#[cfg(windows)]
fn find_gog_game_local_path(
    _heroic_config_path: &Path,
    _game: &HeroicGame,
) -> Result<Option<PathBuf>, Error> {
    // The game's config file does not hold the game's local path on Windows.
    Ok(None)
}

#[cfg(not(windows))]
fn find_gog_game_local_path(
    heroic_config_path: &Path,
    game: &HeroicGame,
) -> Result<Option<PathBuf>, Error> {
    super::gog::get_app_data_folder_name(game.game_id)?
        .map(|folder_name| get_game_local_path(heroic_config_path, &game.app_name, folder_name))
        .transpose()
}

fn find_gog_game_install(
    heroic_config_path: &Path,
    game: &HeroicGame,
) -> Result<Option<GameInstall>, Error> {
    if !is_valid_game_path(
        game.game_id,
        game.game_id.master_filename(),
        &game.install_path,
    ) {
        return Ok(None);
    }

    let local_path = find_gog_game_local_path(heroic_config_path, game)?;

    Ok(Some(GameInstall {
        game_id: game.game_id,
        source: InstallSource::Gog,
        install_path: game.install_path.clone(),
        local_path,
    }))
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "The non-Windows version can error"
)]
#[cfg(windows)]
fn find_egs_game_local_path(
    _heroic_config_path: &Path,
    _app_name: &str,
    _egs_game_id: EgsGameId,
) -> Result<Option<PathBuf>, Error> {
    Ok(None)
}

#[cfg(not(windows))]
fn find_egs_game_local_path(
    heroic_config_path: &Path,
    app_name: &str,
    egs_game_id: EgsGameId,
) -> Result<Option<PathBuf>, Error> {
    Ok(Some(get_game_local_path(
        heroic_config_path,
        app_name,
        egs_game_id.app_data_folder_name(),
    )?))
}

fn find_egs_game_install<S: AsRef<str>>(
    heroic_config_path: &Path,
    preferred_ui_languages: &[S],
    game: &HeroicGame,
) -> Result<Option<GameInstall>, Error> {
    let Some(egs_game_id) = EgsGameId::from_game_id(game.game_id) else {
        return Ok(None);
    };

    let Some(localised_install_path) =
        find_game_install_path(egs_game_id, &game.install_path, preferred_ui_languages)
    else {
        return Ok(None);
    };

    let local_path = find_egs_game_local_path(heroic_config_path, &game.app_name, egs_game_id)?;

    Ok(Some(GameInstall {
        game_id: game.game_id,
        source: InstallSource::Epic,
        install_path: localised_install_path,
        local_path,
    }))
}

#[derive(Clone, Copy, Debug)]
enum HeroicGameSource {
    Gog,
    Egs,
}

impl HeroicGameSource {
    fn get_installed_games(self, heroic_config_path: &Path) -> Result<Vec<HeroicGame>, Error> {
        match self {
            HeroicGameSource::Gog => get_installed_gog_games(heroic_config_path),
            HeroicGameSource::Egs => get_installed_egs_games(heroic_config_path),
        }
    }

    fn find_game_install<S: AsRef<str>>(
        self,
        heroic_config_path: &Path,
        preferred_ui_languages: &[S],
        game: &HeroicGame,
    ) -> Result<Option<GameInstall>, Error> {
        match self {
            HeroicGameSource::Gog => find_gog_game_install(heroic_config_path, game),
            HeroicGameSource::Egs => {
                find_egs_game_install(heroic_config_path, preferred_ui_languages, game)
            }
        }
    }
}

impl std::fmt::Display for HeroicGameSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HeroicGameSource::Gog => f.write_str("GOG"),
            HeroicGameSource::Egs => f.write_str("Epic Games Store"),
        }
    }
}

fn find_game_installs_for_source<S: AsRef<str>>(
    heroic_config_path: &Path,
    preferred_ui_languages: &[S],
    source: HeroicGameSource,
) -> Vec<GameInstall> {
    match source.get_installed_games(heroic_config_path) {
        Ok(games) => {
            let mut installs = Vec::new();
            for game in games {
                match source.find_game_install(heroic_config_path, preferred_ui_languages, &game) {
                    Ok(Some(install)) => installs.push(install),
                    Ok(None) => {}
                    Err(e) => log::error!(
                        "Failed to find install for Heroic {} game with app name {} and install path {}: {}",
                        source,
                        game.app_name,
                        game.install_path.display(),
                        e
                    ),
                }
            }
            installs
        }
        Err(e) => {
            log::error!(
                "Failed to find {} games installed through Heroic Games Launcher, using config path {}: {}",
                source,
                heroic_config_path.display(),
                e
            );
            Vec::new()
        }
    }
}

pub(super) fn find_game_installs<S: AsRef<str>>(
    heroic_config_path: &Path,
    preferred_ui_languages: &[S],
) -> Vec<GameInstall> {
    let mut installs = Vec::new();

    installs.extend(find_game_installs_for_source(
        heroic_config_path,
        preferred_ui_languages,
        HeroicGameSource::Gog,
    ));
    installs.extend(find_game_installs_for_source(
        heroic_config_path,
        preferred_ui_languages,
        HeroicGameSource::Egs,
    ));

    installs
}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashMap,
        path::{Path, PathBuf},
    };

    use serde_json::json;
    use tempfile::{TempDir, tempdir};

    use super::*;
    use crate::game::detection::tests::{assert_game_install, create_valid_game_install};
    use crate::tests::assert_eq_empty_slice;

    struct HeroicTestFixture {
        _tempdir: TempDir,
        root_path: PathBuf,
        gog_installed_path: PathBuf,
        egs_installed_path: PathBuf,
        #[cfg(not(windows))]
        games_config_path: PathBuf,
    }

    impl HeroicTestFixture {
        fn new() -> Self {
            let tempdir = tempdir().unwrap();
            let root_path = tempdir.path().to_path_buf();
            let gog_installed_path = root_path.join("gog_store").join("installed.json");
            let egs_installed_path = root_path
                .join("legendaryConfig")
                .join("legendary")
                .join("installed.json");
            #[cfg(not(windows))]
            let games_config_path = root_path.join("GamesConfig");

            std::fs::create_dir_all(gog_installed_path.parent().unwrap()).unwrap();
            std::fs::create_dir_all(egs_installed_path.parent().unwrap()).unwrap();
            #[cfg(not(windows))]
            std::fs::create_dir_all(&games_config_path).unwrap();

            Self {
                _tempdir: tempdir,
                root_path,
                gog_installed_path,
                egs_installed_path,
                #[cfg(not(windows))]
                games_config_path,
            }
        }

        fn write_gog_installed_games(&self, games: &Value) {
            std::fs::write(&self.gog_installed_path, games.to_string()).unwrap();
        }

        fn write_egs_installed_games(&self, games: &Value) {
            std::fs::write(&self.egs_installed_path, games.to_string()).unwrap();
        }

        #[cfg(not(windows))]
        fn write_game_config(&self, app_name: &str, config: &Value) {
            std::fs::write(
                self.games_config_path.join(format!("{app_name}.json")),
                config.to_string(),
            )
            .unwrap();
        }
    }

    fn assert_heroic_game(game: &HeroicGame, game_id: GameId, app_name: &str, path: &Path) {
        assert_eq!(game_id, game.game_id);
        assert_eq!(app_name, game.app_name);
        assert_eq!(path, game.install_path);
    }

    mod get_game_metadata {
        use super::*;

        #[test]
        fn should_read_supported_app_and_install_path() {
            let game_id_map = HashMap::from([("1435828767".to_owned(), GameId::TES3)]);

            let game = get_game_metadata(
                &json!({
                    "appName": "1435828767",
                    "install_path": "C:\\Games\\Morrowind",
                }),
                "appName",
                &game_id_map,
            )
            .unwrap();

            assert_eq!(game.game_id, GameId::TES3);
            assert_eq!(game.app_name, "1435828767");
            assert_eq!(game.install_path, PathBuf::from("C:\\Games\\Morrowind"));
        }

        #[test]
        fn should_reject_unsupported_app_name() {
            let game_id_map = HashMap::from([("1435828767".to_owned(), GameId::TES3)]);
            let game = get_game_metadata(
                &json!({
                    "appName": "unsupported",
                    "install_path": "C:\\Games\\Unknown",
                }),
                "appName",
                &game_id_map,
            );

            assert!(game.is_none());
        }

        #[test]
        fn should_reject_missing_app_name() {
            let game_id_map = HashMap::from([("1435828767".to_owned(), GameId::TES3)]);
            let game = get_game_metadata(
                &json!({
                    "install_path": "C:\\Games\\Morrowind",
                }),
                "appName",
                &game_id_map,
            );

            assert!(game.is_none());
        }

        #[test]
        fn should_reject_non_string_app_name() {
            let game_id_map = HashMap::from([("1435828767".to_owned(), GameId::TES3)]);
            let game = get_game_metadata(
                &json!({
                    "appName": 1_435_828_767,
                    "install_path": "C:\\Games\\Morrowind",
                }),
                "appName",
                &game_id_map,
            );

            assert!(game.is_none());
        }

        #[test]
        fn should_reject_missing_install_path() {
            let game_id_map = HashMap::from([("1435828767".to_owned(), GameId::TES3)]);
            let game = get_game_metadata(
                &json!({
                    "appName": "1435828767",
                }),
                "appName",
                &game_id_map,
            );

            assert!(game.is_none());
        }

        #[test]
        fn should_reject_non_string_install_path() {
            let game_id_map = HashMap::from([("1435828767".to_owned(), GameId::TES3)]);
            let game = get_game_metadata(
                &json!({
                    "appName": "1435828767",
                    "install_path": 1_435_828_767,
                }),
                "appName",
                &game_id_map,
            );

            assert!(game.is_none());
        }
    }

    #[test]
    fn heroic_config_paths_should_match_the_platform_defaults() {
        let paths = get_heroic_games_launcher_config_paths();

        #[cfg(windows)]
        {
            assert_eq!(vec![dirs::config_dir().unwrap().join("heroic")], paths);
        }

        #[cfg(not(windows))]
        {
            let mut expected_paths = Vec::new();
            if let Some(config_path) = dirs::config_dir() {
                expected_paths.push(config_path.join("heroic"));
            }
            if let Some(home_path) = dirs::home_dir() {
                expected_paths
                    .push(home_path.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"));
            }
            assert_eq!(expected_paths, paths);
        }
    }

    #[test]
    fn missing_installed_files_should_produce_no_installs() {
        let fixture = HeroicTestFixture::new();

        assert!(get_installed_gog_games(&fixture.root_path).is_err());
        assert!(get_installed_egs_games(&fixture.root_path).is_err());
        assert_eq_empty_slice!(
            GameInstall,
            find_game_installs::<&str>(&fixture.root_path, &[])
        );
    }

    mod get_installed_gog_games {

        use super::*;

        #[test]
        fn should_ignore_unsupported_apps() {
            let fixture = HeroicTestFixture::new();
            fixture.write_gog_installed_games(&json!({
                "installed": [{
                    "install_path": "/home/user/Games/Heroic/Oblivion",
                    "appName": "unsupported",
                }]
            }));

            assert!(
                get_installed_gog_games(&fixture.root_path)
                    .unwrap()
                    .is_empty()
            );
        }

        #[test]
        fn should_return_supported_apps() {
            let fixture = HeroicTestFixture::new();
            fixture.write_gog_installed_games(&json!({
                "installed": [
                    {
                        "install_path": "/home/user/Games/Heroic/Oblivion",
                        "appName": "unsupported",
                    },
                    {
                        "install_path": "/home/user/Games/Heroic/Morrowind",
                        "appName": "1435828767",
                    },
                    {
                        "install_path": "/home/user/Games/Heroic/Fallout 3",
                        "appName": "1454315831",
                    }
                ]
            }));

            let games = get_installed_gog_games(&fixture.root_path).unwrap();

            assert_eq!(2, games.len());
            assert_heroic_game(
                &games[0],
                GameId::TES3,
                "1435828767",
                Path::new("/home/user/Games/Heroic/Morrowind"),
            );
            assert_heroic_game(
                &games[1],
                GameId::FO3,
                "1454315831",
                Path::new("/home/user/Games/Heroic/Fallout 3"),
            );
        }
    }

    mod get_installed_egs_games {
        use super::*;

        #[test]
        fn should_ignore_unsupported_apps() {
            let fixture = HeroicTestFixture::new();
            fixture.write_egs_installed_games(&json!({
                "unsupported": {
                    "install_path": "/home/user/Games/Heroic/Oblivion",
                    "app_name": "unsupported",
                }
            }));

            assert!(
                get_installed_egs_games(&fixture.root_path)
                    .unwrap()
                    .is_empty()
            );
        }

        #[test]
        fn should_return_supported_apps() {
            let fixture = HeroicTestFixture::new();
            fixture.write_egs_installed_games(&json!({
                "unsupported": {
                    "install_path": "/home/user/Games/Heroic/Oblivion",
                    "app_name": "unsupported",
                },
                "ac82db5035584c7f8a2c548d98c86b2c": {
                    "install_path": "/home/user/Games/Heroic/Skyrim Special Edition",
                    "app_name": "ac82db5035584c7f8a2c548d98c86b2c",
                },
                "adeae8bbfc94427db57c7dfecce3f1d4": {
                    "install_path": "/home/user/Games/Heroic/Fallout 3",
                    "app_name": "adeae8bbfc94427db57c7dfecce3f1d4",
                }
            }));

            let games = get_installed_egs_games(&fixture.root_path).unwrap();

            assert_eq!(2, games.len());
            assert_heroic_game(
                &games[0],
                GameId::TES5SE,
                "ac82db5035584c7f8a2c548d98c86b2c",
                Path::new("/home/user/Games/Heroic/Skyrim Special Edition"),
            );
            assert_heroic_game(
                &games[1],
                GameId::FO3,
                "adeae8bbfc94427db57c7dfecce3f1d4",
                Path::new("/home/user/Games/Heroic/Fallout 3"),
            );
        }
    }

    #[cfg(not(windows))]
    mod get_game_local_path {
        use super::*;

        #[test]
        fn should_error_when_config_file_is_missing() {
            let fixture = HeroicTestFixture::new();

            let expected_err_string = format!(
                "Failed to read Heroic file at {}/GamesConfig/1454315831.json: No such file or directory (os error 2)",
                fixture.root_path.display()
            );

            assert_eq!(
                expected_err_string,
                get_game_local_path(&fixture.root_path, "1454315831", "Fallout3")
                    .unwrap_err()
                    .to_string()
            );
        }

        #[test]
        fn should_error_when_app_name_is_missing_from_config() {
            let fixture = HeroicTestFixture::new();
            fixture.write_game_config(
                "1454315831",
                &json!({
                    "1435828767": {
                        "winePrefix": "/home/user/Games/Heroic/default",
                    }
                }),
            );

            let expected_message = format!(
                "Could not find expected app name in Heroic game config file at {}/GamesConfig/1454315831.json",
                fixture.root_path.display()
            );
            assert_eq!(
                expected_message,
                get_game_local_path(&fixture.root_path, "1454315831", "Fallout3")
                    .unwrap_err()
                    .to_string()
            );
        }

        #[test]
        fn should_error_when_wine_prefix_is_missing() {
            let fixture = HeroicTestFixture::new();
            fixture.write_game_config("1454315831", &json!({"1454315831": {}}));

            let expected_message = format!(
                "Could not find winePrefix in Heroic game config file at {}/GamesConfig/1454315831.json",
                fixture.root_path.display()
            );
            assert_eq!(
                expected_message,
                get_game_local_path(&fixture.root_path, "1454315831", "Fallout3")
                    .unwrap_err()
                    .to_string()
            );
        }

        #[test]
        fn should_use_wine_prefix_and_game_folder() {
            let fixture = HeroicTestFixture::new();
            fixture.write_game_config(
                "1454315831",
                &json!({
                    "1454315831": {
                        "winePrefix": "/home/user/Games/Heroic/default",
                    }
                }),
            );

            assert_eq!(
                PathBuf::from(
                    "/home/user/Games/Heroic/default/pfx/drive_c/users/steamuser/AppData/Local/Fallout3"
                ),
                get_game_local_path(&fixture.root_path, "1454315831", "Fallout3").unwrap()
            );
        }
    }

    mod find_game_installs {
        use crate::tests::assert_eq_empty_slice;

        use super::*;

        #[test]
        fn should_ignore_invalid_gog_game_paths() {
            let fixture = HeroicTestFixture::new();
            fixture.write_gog_installed_games(&json!({
                "installed": [{
                    "install_path": "invalid path",
                    "appName": "1458058109",
                }]
            }));

            assert_eq_empty_slice!(
                GameInstall,
                find_game_installs::<&str>(&fixture.root_path, &[])
            );
        }

        #[test]
        fn should_ignore_invalid_egs_game_paths() {
            let fixture = HeroicTestFixture::new();
            fixture.write_egs_installed_games(&json!({
                "adeae8bbfc94427db57c7dfecce3f1d4": {
                    "install_path": "invalid path",
                    "app_name": "adeae8bbfc94427db57c7dfecce3f1d4",
                }
            }));

            assert_eq_empty_slice!(
                GameInstall,
                find_game_installs::<&str>(&fixture.root_path, &[])
            );
        }

        #[cfg(not(windows))]
        #[test]
        fn should_return_morrowind_without_a_game_config() {
            let fixture = HeroicTestFixture::new();
            let install_path = fixture.root_path.join("Morrowind");
            create_valid_game_install(GameId::TES3, &install_path);
            fixture.write_gog_installed_games(&json!({
                "installed": [{
                    "appName": "1435828767",
                    "install_path": install_path,
                }]
            }));

            let installs = find_game_installs::<&str>(&fixture.root_path, &[]);

            assert_eq!(1, installs.len());
            assert_game_install(
                &installs[0],
                GameId::TES3,
                InstallSource::Gog,
                &fixture.root_path.join("Morrowind"),
                None,
            );
        }

        #[cfg(not(windows))]
        #[test]
        fn should_ignore_non_morrowind_games_without_game_config() {
            let fixture = HeroicTestFixture::new();
            let install_path = fixture.root_path.join("Oblivion");
            create_valid_game_install(GameId::TES4, &install_path);
            fixture.write_gog_installed_games(&json!({
                "installed": [{
                    "appName": "1458058109",
                    "install_path": install_path,
                }]
            }));

            assert_eq_empty_slice!(
                GameInstall,
                find_game_installs::<&str>(&fixture.root_path, &[])
            );
        }

        #[cfg(not(windows))]
        #[test]
        fn should_ignore_non_morrowind_games_with_invalid_game_config() {
            let fixture = HeroicTestFixture::new();
            let install_path = fixture.root_path.join("Oblivion");
            create_valid_game_install(GameId::TES4, &install_path);
            fixture.write_gog_installed_games(&json!({
                "installed": [{
                    "appName": "1458058109",
                    "install_path": install_path,
                }]
            }));
            fixture.write_game_config(
                "1458058109",
                &json!({
                    "invalid": {
                        "winePrefix": "/home/user/Games/Heroic/Oblivion",
                    }
                }),
            );

            assert_eq_empty_slice!(
                GameInstall,
                find_game_installs::<&str>(&fixture.root_path, &[])
            );
        }

        #[test]
        fn should_return_valid_gog_and_egs_installs() {
            let fixture = HeroicTestFixture::new();
            let oblivion_path = fixture.root_path.join("Oblivion");
            let fallout3_base_path = fixture.root_path.join("Fallout 3");
            let fallout3_path = fallout3_base_path.join("Fallout 3 GOTY English");
            create_valid_game_install(GameId::TES4, &oblivion_path);
            create_valid_game_install(GameId::FO3, &fallout3_path);

            fixture.write_gog_installed_games(&json!({
                "installed": [{
                    "appName": "1458058109",
                    "install_path": oblivion_path,
                }]
            }));
            fixture.write_egs_installed_games(&json!({
                "adeae8bbfc94427db57c7dfecce3f1d4": {
                    "app_name": "adeae8bbfc94427db57c7dfecce3f1d4",
                    "install_path": fallout3_base_path,
                }
            }));

            #[cfg(not(windows))]
            {
                fixture.write_game_config(
                    "1458058109",
                    &json!({
                        "1458058109": {
                            "winePrefix": "/home/user/Games/Heroic/Oblivion",
                        }
                    }),
                );
                fixture.write_game_config(
                    "adeae8bbfc94427db57c7dfecce3f1d4",
                    &json!({
                        "adeae8bbfc94427db57c7dfecce3f1d4": {
                            "winePrefix": "/home/user/Games/Heroic/Fallout 3",
                        }
                    }),
                );
            }

            let installs = find_game_installs::<&str>(&fixture.root_path, &[]);

            assert_eq!(2, installs.len());
            #[cfg(windows)]
            {
                assert_game_install(
                    &installs[0],
                    GameId::TES4,
                    InstallSource::Gog,
                    &oblivion_path,
                    None,
                );
                assert_game_install(
                    &installs[1],
                    GameId::FO3,
                    InstallSource::Epic,
                    &fallout3_path,
                    None,
                );
            }
            #[cfg(not(windows))]
            {
                assert_game_install(
                    &installs[0],
                    GameId::TES4,
                    InstallSource::Gog,
                    &oblivion_path,
                    Some(Path::new(
                        "/home/user/Games/Heroic/Oblivion/pfx/drive_c/users/steamuser/AppData/Local/Oblivion",
                    )),
                );
                assert_game_install(
                    &installs[1],
                    GameId::FO3,
                    InstallSource::Epic,
                    &fallout3_path,
                    Some(Path::new(
                        "/home/user/Games/Heroic/Fallout 3/pfx/drive_c/users/steamuser/AppData/Local/Fallout3",
                    )),
                );
            }
        }

        #[test]
        fn should_prefer_the_requested_egs_language() {
            let fixture = HeroicTestFixture::new();
            let fallout3_base_path = fixture.root_path.join("Fallout 3");
            let fallout3_english_path = fallout3_base_path.join("Fallout 3 GOTY English");
            let fallout3_french_path = fallout3_base_path.join("Fallout 3 GOTY French");
            create_valid_game_install(GameId::FO3, &fallout3_english_path);
            create_valid_game_install(GameId::FO3, &fallout3_french_path);

            fixture.write_egs_installed_games(&json!({
                "adeae8bbfc94427db57c7dfecce3f1d4": {
                    "app_name": "adeae8bbfc94427db57c7dfecce3f1d4",
                    "install_path": fallout3_base_path,
                }
            }));

            #[cfg(not(windows))]
            fixture.write_game_config(
                "adeae8bbfc94427db57c7dfecce3f1d4",
                &json!({
                    "adeae8bbfc94427db57c7dfecce3f1d4": {
                        "winePrefix": "/home/user/Games/Heroic/Fallout 3",
                    }
                }),
            );

            let installs = find_game_installs(&fixture.root_path, &["fr", "en"]);

            assert_eq!(1, installs.len());
            #[cfg(windows)]
            assert_game_install(
                &installs[0],
                GameId::FO3,
                InstallSource::Epic,
                &fallout3_french_path,
                None,
            );
            #[cfg(not(windows))]
            assert_game_install(
                &installs[0],
                GameId::FO3,
                InstallSource::Epic,
                &fallout3_french_path,
                Some(Path::new(
                    "/home/user/Games/Heroic/Fallout 3/pfx/drive_c/users/steamuser/AppData/Local/Fallout3",
                )),
            );
        }
    }
}
