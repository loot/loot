use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::game::{ALL_GAME_IDS, GameId};
use crate::os::are_paths_equivalent;
use crate::settings::GameSettings;

use super::registry::ReadRegistry;
use super::{
    GameInstall, InstallSource, epic_games_launcher, generic, gog, heroic, microsoft_store, steam,
};

use unicase::UniCase;

/// Deduplicate `GameInstall` objects by checking for equivalent install paths,
/// keeping the first of each duplicate.
fn deduplicate_game_installs(game_installs: &[GameInstall]) -> Vec<GameInstall> {
    let mut unique_game_installs: Vec<GameInstall> = Vec::new();

    for game_install in game_installs {
        if let Some(other) = unique_game_installs
            .iter()
            .find(|other| are_paths_equivalent(&game_install.install_path, &other.install_path))
        {
            log::warn!(
                "Discarding game install for {} installed from {} to {} as a duplicate of the install for {} installed from {} to {}",
                game_install.game_id,
                game_install.source,
                game_install.install_path.display(),
                other.game_id,
                other.source,
                other.install_path.display()
            );
            continue;
        }
        unique_game_installs.push(game_install.clone());
    }
    unique_game_installs
}

/// Search for installed copies of the given game, and return all those found.
fn find_game_installs<R: ReadRegistry, P: AsRef<Path>, S: AsRef<str>>(
    registry: &R,
    game_id: GameId,
    xbox_gaming_root_paths: &[P],
    preferred_ui_languages: &[S],
) -> Vec<GameInstall> {
    log::trace!("Checking if game \"{}\" is installed.", game_id.game_name());

    let mut installs = Vec::new();

    installs.extend(steam::find_game_installs(registry, game_id));
    installs.extend(gog::find_game_installs(registry, game_id));
    installs.extend(generic::find_game_installs(registry, game_id));

    if let Some(epic_install) =
        epic_games_launcher::find_game_installs(registry, game_id, preferred_ui_languages)
    {
        installs.push(epic_install);
    }

    installs.extend(microsoft_store::find_game_installs(
        game_id,
        xbox_gaming_root_paths,
        preferred_ui_languages,
    ));

    installs
}

/// Increment the count of installs for a given game/source in the map.
fn increment_game_source_count(
    game_source_counts: &mut HashMap<GameId, HashMap<InstallSource, usize>>,
    install: &GameInstall,
) {
    game_source_counts
        .entry(install.game_id)
        .or_default()
        .entry(install.source)
        .and_modify(|c| *c += 1)
        .or_insert(1);
}

/// Find all game installs from all sources, deduplicated.
pub(super) fn find_all_game_installs<
    R: ReadRegistry,
    PH: AsRef<Path>,
    PX: AsRef<Path>,
    S: AsRef<str>,
>(
    registry: &R,
    heroic_config_paths: &[PH],
    xbox_gaming_root_paths: &[PX],
    preferred_ui_languages: &[S],
) -> Vec<GameInstall> {
    let mut installs = Vec::new();

    for steam_install_path in steam::get_steam_install_paths(registry) {
        for library_path in steam::get_steam_library_paths(&steam_install_path) {
            for game_id in ALL_GAME_IDS {
                for manifest_path in steam::get_steam_app_manifest_paths(&library_path, game_id) {
                    if let Some(install) = steam::find_game_install(&manifest_path) {
                        installs.push(install);
                    }
                }
            }
        }
    }

    for heroic_config_path in heroic_config_paths {
        let heroic_game_installs =
            heroic::find_game_installs(heroic_config_path.as_ref(), preferred_ui_languages);
        installs.extend(heroic_game_installs);
    }

    for game_id in ALL_GAME_IDS {
        let game_installs = find_game_installs(
            registry,
            game_id,
            xbox_gaming_root_paths,
            preferred_ui_languages,
        );
        installs.extend(game_installs);
    }

    deduplicate_game_installs(&installs)
}

/// Count the number of installs per game/source.
pub(super) fn count_game_installs(
    configured_installs: &[GameInstall],
    new_installs: &[GameInstall],
) -> HashMap<GameId, HashMap<InstallSource, usize>> {
    let mut game_source_counts = HashMap::new();

    for install in configured_installs {
        increment_game_source_count(&mut game_source_counts, install);
    }
    for install in new_installs {
        increment_game_source_count(&mut game_source_counts, install);
    }

    game_source_counts
}

/// Derive a name for the given game install, using the given base name as a starting point.
/// Add a suffix for the source if there is more than one source in the found game installs.
/// Then check against the existing names and add an incremental index suffix if the name already exists.
fn derive_name(
    game_install: &GameInstall,
    base_name: &str,
    game_source_counts: &HashMap<GameId, HashMap<InstallSource, usize>>,
    existing_names: &[String],
) -> String {
    let mut name = base_name.to_owned();

    if let Some(source_counts) = game_source_counts.get(&game_install.game_id)
        && source_counts.contains_key(&game_install.source)
        && source_counts.len() > 1
    {
        name.push_str(game_install.source.name_suffix());
    }

    let mut candidate = name.clone();
    let mut suffix_index = 1_i32;
    let lower_existing: HashSet<_> = existing_names.iter().map(UniCase::new).collect();

    while lower_existing.contains(&UniCase::new(&candidate)) {
        candidate = format!("{name} ({suffix_index})");
        suffix_index += 1_i32;
    }

    candidate
}

/// Update the settings object's paths with those from the install, if not already set.
fn update_settings_paths(settings: &mut GameSettings, install: &GameInstall) {
    if settings.game_path().is_empty() {
        log::info!(
            "Setting the install path for the game with LOOT folder name {} to \"{}\"",
            settings.loot_folder_name(),
            install.install_path.display()
        );
        settings.set_game_path(install.install_path.clone());
    }

    if settings.game_local_path().is_none_or(Path::is_empty)
        && let Some(local_path) = &install.local_path
    {
        log::info!(
            "Setting the local path for the game with LOOT folder name {} to \"{}\"",
            settings.loot_folder_name(),
            local_path.display()
        );
        settings.set_game_local_path(Some(local_path.to_owned()));
    }
}

/// Returns true if the install path and settings path are equivalent.
pub(super) fn are_install_paths_equivalent(settings: &GameSettings, install: &GameInstall) -> bool {
    are_paths_equivalent(&install.install_path, settings.game_path())
}

/// Returns the installs that matched no settings, updating settings for matches.
pub(super) fn update_matching_settings<F>(
    games_settings: &mut [GameSettings],
    game_installs: &[GameInstall],
    primary_comparator: F,
) -> Vec<GameInstall>
where
    F: Fn(&GameSettings, &GameInstall) -> bool,
{
    let mut new_game_installs = Vec::new();

    for game_install in game_installs {
        let matching_settings = if let Some(m) = games_settings
            .iter_mut()
            .find(|s| primary_comparator(s, game_install))
        {
            Some(m)
        } else {
            games_settings
                .iter_mut()
                .find(|s| s.id() == game_install.game_id && s.game_path().is_empty())
        };

        if let Some(matching_settings) = matching_settings {
            update_settings_paths(matching_settings, game_install);
        } else {
            new_game_installs.push(game_install.clone());
        }
    }

    new_game_installs
}

/// Detects installs for all configured settings.
pub(super) fn detect_configured_installs(games_settings: &[GameSettings]) -> Vec<GameInstall> {
    games_settings
        .iter()
        .filter_map(generic::detect_game_install)
        .collect()
}

/// Appends new `GameSettings` for new installs, avoiding name/folder conflicts.
pub(super) fn append_new_games_settings(
    games_settings: &mut Vec<GameSettings>,
    game_source_counts: &HashMap<GameId, HashMap<InstallSource, usize>>,
    new_game_installs: &[GameInstall],
) {
    let (mut game_names, mut folder_names): (Vec<_>, Vec<_>) = games_settings
        .iter()
        .map(|s| (s.name().to_owned(), s.loot_folder_name().to_owned()))
        .unzip();

    for game_install in new_game_installs {
        let game_name = derive_name(
            game_install,
            game_install.game_id.game_name(),
            game_source_counts,
            &game_names,
        );
        let folder_name = derive_name(
            game_install,
            game_install.game_id.default_loot_folder_name(),
            game_source_counts,
            &folder_names,
        );

        let mut new_game_settings = GameSettings::new(game_install.game_id, folder_name.clone());
        new_game_settings.set_name(game_name.clone());
        new_game_settings.set_master_filename(game_install.game_id.master_filename().to_owned());
        new_game_settings.set_masterlist_source(game_install.game_id.default_masterlist_url());
        new_game_settings.set_game_path(game_install.install_path.clone());
        new_game_settings.set_game_local_path(game_install.local_path.clone());

        games_settings.push(new_game_settings);
        game_names.push(game_name);
        folder_names.push(folder_name);
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tempfile::{TempDir, tempdir};

    use super::*;
    use crate::game::detection::registry::{RegistryPath, RegistryRootKey, TestRegistry};
    use crate::game::detection::tests::{assert_game_install, create_valid_game_install};
    use crate::tests::assert_eq_empty_slice;

    fn game_install(game_id: GameId, source: InstallSource) -> GameInstall {
        GameInstall {
            game_id,
            source,
            install_path: PathBuf::new(),
            local_path: None,
        }
    }

    mod find_game_installs {
        use super::*;

        struct FindGameInstallsFixture {
            _tempdir: TempDir,
            xbox_gaming_root_path: PathBuf,
            generic_install_path: PathBuf,
            steam_install_path: PathBuf,
            gog_install_path: PathBuf,
            #[cfg_attr(not(windows), expect(unused))]
            epic_install_path: PathBuf,
            ms_install_path: PathBuf,
            registry: TestRegistry,
        }

        impl FindGameInstallsFixture {
            fn new() -> Self {
                let tempdir = tempdir().unwrap();
                let root_path = tempdir.path();
                let epic_manifests_path = root_path.join("Manifests");
                let xbox_gaming_root_path = root_path.join("xbox");
                let generic_install_path = root_path.join("generic");
                let steam_install_path = root_path.join("steam");
                let gog_install_path = root_path.join("gog");
                let epic_install_path = root_path.join("epic");
                let ms_install_path = xbox_gaming_root_path
                    .join("The Elder Scrolls V- Skyrim Special Edition (PC)")
                    .join("Content");

                for install_path in [
                    &generic_install_path,
                    &steam_install_path,
                    &gog_install_path,
                    &epic_install_path,
                    &ms_install_path,
                ] {
                    create_valid_game_install(GameId::TES5SE, install_path);
                }

                std::fs::create_dir_all(&epic_manifests_path).unwrap();
                let manifest = serde_json::json!({
                    "AppName": "ac82db5035584c7f8a2c548d98c86b2c",
                    "InstallLocation": epic_install_path.to_string_lossy(),
                });
                std::fs::write(
                    epic_manifests_path.join("manifest.item"),
                    manifest.to_string(),
                )
                .unwrap();

                let mut registry = TestRegistry::default();
                registry.set_string_value(
                    registry_path(
                        "Software\\Bethesda Softworks\\Skyrim Special Edition",
                        "Installed Path",
                    ),
                    generic_install_path.to_string_lossy().into_owned(),
                );
                registry.set_string_value(
                    registry_path(
                        "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steam App 489830",
                        "InstallLocation",
                    ),
                    steam_install_path.to_string_lossy().into_owned(),
                );
                registry.set_string_value(
                    registry_path("Software\\GOG.com\\Games\\1801825368", "path"),
                    gog_install_path.to_string_lossy().into_owned(),
                );
                registry.set_string_value(
                    registry_path("Software\\Epic Games\\EpicGamesLauncher", "AppDataPath"),
                    root_path.to_string_lossy().into_owned(),
                );

                Self {
                    _tempdir: tempdir,
                    xbox_gaming_root_path,
                    generic_install_path,
                    steam_install_path,
                    gog_install_path,
                    epic_install_path,
                    ms_install_path,
                    registry,
                }
            }

            fn find_installs(&self) -> Vec<GameInstall> {
                find_game_installs::<_, _, &str>(
                    &self.registry,
                    GameId::TES5SE,
                    &[&self.xbox_gaming_root_path],
                    &[],
                )
            }
        }

        fn registry_path(sub_key: &str, value_name: &'static str) -> RegistryPath {
            RegistryPath::new(
                RegistryRootKey::LocalMachine,
                sub_key.to_owned(),
                value_name,
            )
        }

        #[test]
        fn should_return_empty_when_no_games_are_installed() {
            assert_eq_empty_slice!(
                GameInstall,
                find_game_installs::<_, &Path, &str>(
                    &TestRegistry::default(),
                    GameId::TES5SE,
                    &[],
                    &[]
                )
            );
        }

        #[cfg(windows)]
        #[test]
        fn should_find_installs_from_all_supported_sources() {
            let fixture = FindGameInstallsFixture::new();
            let installs = fixture.find_installs();

            assert_eq!(5, installs.len());
            for (install, (source, path)) in installs.iter().zip([
                (InstallSource::Steam, &fixture.steam_install_path),
                (InstallSource::Gog, &fixture.gog_install_path),
                (InstallSource::Unknown, &fixture.generic_install_path),
                (InstallSource::Epic, &fixture.epic_install_path),
                (InstallSource::Microsoft, &fixture.ms_install_path),
            ]) {
                assert_game_install(install, GameId::TES5SE, source, path, None);
            }
        }

        #[cfg(not(windows))]
        #[test]
        fn should_find_installs_from_all_supported_sources() {
            let fixture = FindGameInstallsFixture::new();
            let installs = fixture.find_installs();

            assert_eq!(4, installs.len());
            for (install, (source, path)) in installs.iter().zip([
                (InstallSource::Steam, &fixture.steam_install_path),
                (InstallSource::Gog, &fixture.gog_install_path),
                (InstallSource::Unknown, &fixture.generic_install_path),
                // (InstallSource::Epic, &fixture.epic_install_path),
                (InstallSource::Microsoft, &fixture.ms_install_path),
            ]) {
                assert_game_install(install, GameId::TES5SE, source, path, None);
            }
        }

        #[cfg(windows)]
        #[test]
        fn should_deduplicate_found_installs() {
            let mut fixture = FindGameInstallsFixture::new();
            fixture.registry.set_string_value(
                registry_path(
                    "Software\\Bethesda Softworks\\Skyrim Special Edition",
                    "Installed Path",
                ),
                fixture.steam_install_path.to_string_lossy().into_owned(),
            );

            let installs = deduplicate_game_installs(&fixture.find_installs());

            assert_eq!(4, installs.len());
            for (install, (source, path)) in installs.iter().zip([
                (InstallSource::Steam, &fixture.steam_install_path),
                (InstallSource::Gog, &fixture.gog_install_path),
                (InstallSource::Epic, &fixture.epic_install_path),
                (InstallSource::Microsoft, &fixture.ms_install_path),
            ]) {
                assert_game_install(install, GameId::TES5SE, source, path, None);
            }
        }
    }

    #[test]
    fn count_game_installs_should_count_configured_and_new_installs_by_game_and_source() {
        let configured_installs = [
            game_install(GameId::TES3, InstallSource::Epic),
            game_install(GameId::TES4, InstallSource::Gog),
            game_install(GameId::TES4, InstallSource::Steam),
        ];
        let new_installs = [
            game_install(GameId::TES3, InstallSource::Epic),
            game_install(GameId::TES5, InstallSource::Microsoft),
        ];

        let counts = count_game_installs(&configured_installs, &new_installs);

        assert_eq!(3, counts.len());
        assert_eq!(1, counts[&GameId::TES3].len());
        assert_eq!(2, counts[&GameId::TES3][&InstallSource::Epic]);
        assert_eq!(2, counts[&GameId::TES4].len());
        assert_eq!(1, counts[&GameId::TES4][&InstallSource::Gog]);
        assert_eq!(1, counts[&GameId::TES4][&InstallSource::Steam]);
        assert_eq!(1, counts[&GameId::TES5].len());
        assert_eq!(1, counts[&GameId::TES5][&InstallSource::Microsoft]);
    }

    mod derive_name {
        use super::*;

        #[test]
        fn should_use_base_name_if_it_does_not_already_exist() {
            let base_name = "Morrowind";
            let mut game_source_counts = HashMap::new();
            game_source_counts.insert(GameId::TES3, HashMap::from([(InstallSource::Gog, 1)]));
            game_source_counts.insert(GameId::TES4, HashMap::from([(InstallSource::Steam, 1)]));

            assert_eq!(
                base_name,
                derive_name(
                    &game_install(GameId::TES3, InstallSource::Unknown),
                    base_name,
                    &game_source_counts,
                    &[],
                )
            );
        }

        #[test]
        fn should_append_source_if_another_source_for_the_same_game_exists() {
            let base_name = "Morrowind";
            let mut game_source_counts = HashMap::new();
            game_source_counts.insert(
                GameId::TES3,
                HashMap::from([(InstallSource::Gog, 1), (InstallSource::Steam, 1)]),
            );
            game_source_counts.insert(GameId::TES4, HashMap::from([(InstallSource::Steam, 1)]));

            assert_eq!(
                "Morrowind (GOG)",
                derive_name(
                    &game_install(GameId::TES3, InstallSource::Gog),
                    base_name,
                    &game_source_counts,
                    &[],
                )
            );
        }

        #[test]
        fn should_append_index_if_name_already_exists() {
            let base_name = "Morrowind";
            let game_source_counts = HashMap::from([
                (GameId::TES3, HashMap::from([(InstallSource::Gog, 1)])),
                (GameId::TES4, HashMap::from([(InstallSource::Steam, 1)])),
            ]);

            assert_eq!(
                "Morrowind (1)",
                derive_name(
                    &game_install(GameId::TES3, InstallSource::Unknown),
                    base_name,
                    &game_source_counts,
                    &[base_name.to_owned()],
                )
            );
        }

        #[test]
        fn should_append_index_to_source_suffix_if_name_already_exists() {
            let base_name = "Morrowind";
            let game_source_counts = HashMap::from([(
                GameId::TES3,
                HashMap::from([(InstallSource::Gog, 1), (InstallSource::Steam, 1)]),
            )]);

            assert_eq!(
                "Morrowind (GOG) (1)",
                derive_name(
                    &game_install(GameId::TES3, InstallSource::Gog),
                    base_name,
                    &game_source_counts,
                    &["Morrowind (GOG)".to_owned()],
                )
            );
        }

        #[test]
        fn should_increment_index_if_name_with_index_already_exists() {
            let base_name = "Morrowind";
            let game_source_counts = HashMap::from([
                (GameId::TES3, HashMap::from([(InstallSource::Gog, 1)])),
                (GameId::TES4, HashMap::from([(InstallSource::Steam, 1)])),
            ]);

            assert_eq!(
                "Morrowind (2)",
                derive_name(
                    &game_install(GameId::TES3, InstallSource::Gog),
                    base_name,
                    &game_source_counts,
                    &["Morrowind".to_owned(), "Morrowind (1)".to_owned()],
                )
            );
        }
    }

    mod update_settings_paths {
        use super::*;

        #[test]
        fn should_update_install_path_if_it_is_currently_empty() {
            let mut settings = GameSettings::default();
            let mut install = game_install(GameId::TES5, InstallSource::Unknown);
            install.install_path = "test".into();

            assert!(settings.game_path().is_empty());

            update_settings_paths(&mut settings, &install);

            assert_eq!(install.install_path, settings.game_path());
        }

        #[test]
        fn should_preserve_non_empty_install_path() {
            let initial_path = PathBuf::from("initial");
            let mut settings = GameSettings::default();
            settings.set_game_path(initial_path.clone());

            let mut install = game_install(GameId::TES5, InstallSource::Unknown);
            install.install_path = "test".into();

            update_settings_paths(&mut settings, &install);

            assert_eq!(initial_path, settings.game_path());
        }

        #[test]
        fn should_update_local_path_if_it_is_currently_empty() {
            let mut settings = GameSettings::default();
            let mut install = game_install(GameId::TES5, InstallSource::Unknown);
            install.local_path = Some("test".into());

            assert!(settings.game_local_path().is_none());

            update_settings_paths(&mut settings, &install);

            assert_eq!(install.local_path.as_deref(), settings.game_local_path());
        }

        #[test]
        fn should_preserve_non_empty_local_path() {
            let initial_path = PathBuf::from("initial");
            let mut settings = GameSettings::default();
            settings.set_game_local_path(Some(initial_path.clone()));

            let mut install = game_install(GameId::TES5, InstallSource::Unknown);
            install.local_path = Some("test".into());

            update_settings_paths(&mut settings, &install);

            assert_eq!(Some(initial_path.as_path()), settings.game_local_path());
        }
    }

    mod update_matching_settings {

        use super::*;

        #[test]
        fn should_update_settings_matched_by_primary_comparator() {
            let install_path = Path::new("install");
            let local_path = Path::new("local");

            let mut games_settings = vec![
                GameSettings::default(),
                GameSettings::new(GameId::TES5, String::new()),
            ];
            games_settings[1].set_game_path(install_path.to_path_buf());

            let game_installs = [GameInstall {
                game_id: GameId::TES5,
                source: InstallSource::Unknown,
                install_path: install_path.to_path_buf(),
                local_path: Some(local_path.to_path_buf()),
            }];

            let new_installs = update_matching_settings(
                &mut games_settings,
                &game_installs,
                |settings, install| settings.game_path() == install.install_path,
            );

            assert_eq_empty_slice!(GameInstall, new_installs);
            assert!(games_settings[0].game_path().is_empty());
            assert!(games_settings[0].game_local_path().is_none());
            assert_eq!(install_path, games_settings[1].game_path());
            assert_eq!(Some(local_path), games_settings[1].game_local_path());
        }

        #[test]
        fn should_match_empty_install_path_by_game_id_if_primary_comparator_finds_no_match() {
            let install_path = Path::new("install");
            let local_path = Path::new("local");

            let mut games_settings = vec![
                GameSettings::default(),
                GameSettings::new(GameId::FO4, String::new()),
            ];

            let game_installs = [GameInstall {
                game_id: GameId::FO4,
                source: InstallSource::Unknown,
                install_path: install_path.to_path_buf(),
                local_path: Some(local_path.to_path_buf()),
            }];

            let new_installs =
                update_matching_settings(&mut games_settings, &game_installs, |_, _| false);

            assert_eq_empty_slice!(GameInstall, new_installs);
            assert!(games_settings[0].game_path().is_empty());
            assert!(games_settings[0].game_local_path().is_none());
            assert_eq!(install_path, games_settings[1].game_path());
            assert_eq!(Some(local_path), games_settings[1].game_local_path());
        }

        #[test]
        fn should_match_by_game_id_after_primary_comparator() {
            let install_path1 = Path::new("install1");
            let install_path2 = Path::new("install2");
            let local_path1 = Path::new("local1");
            let local_path2 = Path::new("local2");

            let mut games_settings = vec![
                GameSettings::new(GameId::Nehrim, String::new()),
                GameSettings::new(GameId::TES4, String::new()),
                GameSettings::new(GameId::TES5, String::new()),
            ];

            let game_installs = [
                GameInstall {
                    game_id: GameId::Nehrim,
                    source: InstallSource::Unknown,
                    install_path: install_path1.to_path_buf(),
                    local_path: Some(local_path1.to_path_buf()),
                },
                GameInstall {
                    game_id: GameId::TES4,
                    source: InstallSource::Unknown,
                    install_path: install_path2.to_path_buf(),
                    local_path: Some(local_path2.to_path_buf()),
                },
            ];

            let new_installs =
                update_matching_settings(&mut games_settings, &game_installs, |_, _| false);

            assert_eq_empty_slice!(GameInstall, new_installs);
            assert_eq!(install_path1, games_settings[0].game_path());
            assert_eq!(Some(local_path1), games_settings[0].game_local_path());
            assert_eq!(install_path2, games_settings[1].game_path());
            assert_eq!(Some(local_path2), games_settings[1].game_local_path());
            assert!(games_settings[2].game_path().is_empty());
            assert!(games_settings[2].game_local_path().is_none());
        }

        #[test]
        fn should_include_installs_that_match_no_settings_in_the_return_value() {
            let game_install = GameInstall {
                game_id: GameId::TES3,
                source: InstallSource::Unknown,
                install_path: "install".into(),
                local_path: Some("local".into()),
            };
            let mut games_settings = vec![GameSettings::new(GameId::TES4, String::new())];

            let new_installs = update_matching_settings(
                &mut games_settings,
                std::slice::from_ref(&game_install),
                |_, _| false,
            );

            assert_eq!(vec![game_install], new_installs);
            assert!(games_settings[0].game_path().is_empty());
            assert!(games_settings[0].game_local_path().is_none());
        }
    }

    mod append_new_games_settings {
        use super::*;

        #[test]
        fn should_append_using_game_defaults() {
            let install_path = Path::new("install");
            let local_path = Path::new("local");

            let game_source_counts = HashMap::from([(
                GameId::Enderal,
                HashMap::from([(InstallSource::Unknown, 1)]),
            )]);

            let new_installs = [
                GameInstall {
                    game_id: GameId::Enderal,
                    source: InstallSource::Unknown,
                    install_path: install_path.to_path_buf(),
                    local_path: Some(local_path.to_path_buf()),
                },
                game_install(GameId::Nehrim, InstallSource::Unknown),
            ];

            let mut games_settings = Vec::new();

            append_new_games_settings(&mut games_settings, &game_source_counts, &new_installs);

            assert_eq!(2, games_settings.len());
            assert_eq!(GameId::Enderal, games_settings[0].id());
            assert_eq!("Enderal", games_settings[0].loot_folder_name());
            assert_eq!("Enderal: Forgotten Stories", games_settings[0].name());
            assert_eq!("Skyrim.esm", games_settings[0].master_filename());
            assert_eq!(
                "https://raw.githubusercontent.com/loot/enderal/v0.29/masterlist.yaml",
                games_settings[0].masterlist_source()
            );
            assert_eq!(install_path, games_settings[0].game_path());
            assert_eq!(Some(local_path), games_settings[0].game_local_path());

            assert_eq!(GameId::Nehrim, games_settings[1].id());
            assert_eq!("Nehrim", games_settings[1].loot_folder_name());
            assert_eq!("Nehrim - At Fate's Edge", games_settings[1].name());
            assert_eq!("Nehrim.esm", games_settings[1].master_filename());
            assert_eq!(
                "https://raw.githubusercontent.com/loot/oblivion/v0.29/masterlist.yaml",
                games_settings[1].masterlist_source()
            );
        }

        #[test]
        fn should_derives_name_and_folder_name_from_previous_settings() {
            let mut existing_settings = GameSettings::new(GameId::TES3, "Morrowind".to_owned());
            existing_settings.set_name("TES III: Morrowind".to_owned());

            let mut games_settings = vec![existing_settings];

            let game_source_counts =
                HashMap::from([(GameId::TES3, HashMap::from([(InstallSource::Gog, 3)]))]);

            let new_installs = [
                game_install(GameId::TES3, InstallSource::Gog),
                game_install(GameId::TES3, InstallSource::Gog),
            ];

            append_new_games_settings(&mut games_settings, &game_source_counts, &new_installs);

            assert_eq!(3, games_settings.len());
            assert_eq!("Morrowind", games_settings[0].loot_folder_name());
            assert_eq!("TES III: Morrowind", games_settings[0].name());
            assert_eq!("Morrowind (1)", games_settings[1].loot_folder_name());
            assert_eq!("TES III: Morrowind (1)", games_settings[1].name());
            assert_eq!("Morrowind (2)", games_settings[2].loot_folder_name());
            assert_eq!("TES III: Morrowind (2)", games_settings[2].name());
        }
    }
}
