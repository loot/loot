use std::fs;
use std::io::Write;

use libloot::metadata::File as MetadataFile;
use tempfile::TempDir;

use crate::tests::assert_eq_empty_slice;

use super::*;

mod init_loot_game_folder {
    use super::*;
    use array_parameterized_test::parameterized_test;
    use tempfile::tempdir;

    fn settings(game_id: GameId) -> GameSettings {
        GameSettings::new(game_id, "folder".to_owned())
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn should_reject_an_empty_loot_data_path(game_id: GameId) {
        let temp_dir = tempdir().unwrap();

        assert_eq!(
            "LOOT data path cannot be empty",
            init_loot_game_folder(Path::new(""), &settings(game_id))
                .unwrap_err()
                .to_string()
        );

        let loot_game_path = temp_dir.path().join("games").join("folder");

        assert!(!loot_game_path.exists());
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn should_create_the_game_folder(game_id: GameId) {
        let temp_dir = tempdir().unwrap();

        init_loot_game_folder(temp_dir.path(), &settings(game_id)).unwrap();

        let loot_game_path = temp_dir.path().join("games").join("folder");

        assert!(loot_game_path.is_dir());
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn should_reject_a_file_at_the_game_folder_path(game_id: GameId) {
        let temp_dir = tempdir().unwrap();
        let loot_game_path = temp_dir.path().join("games").join("folder");

        std::fs::create_dir_all(loot_game_path.parent().unwrap()).unwrap();
        std::fs::write(&loot_game_path, []).unwrap();

        assert_eq!(
            format!(
                "Could not create LOOT folder for game, the path {} exists but is not a directory",
                loot_game_path.display()
            ),
            init_loot_game_folder(temp_dir.path(), &settings(game_id))
                .unwrap_err()
                .to_string()
        );
        assert!(loot_game_path.is_file());
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn should_move_an_existing_legacy_game_folder(game_id: GameId) {
        let temp_dir = tempdir().unwrap();
        let legacy_game_path = temp_dir.path().join("folder");

        std::fs::create_dir_all(&legacy_game_path).unwrap();
        std::fs::write(legacy_game_path.join("file.txt"), []).unwrap();

        init_loot_game_folder(temp_dir.path(), &settings(game_id)).unwrap();

        let loot_game_path = temp_dir.path().join("games").join("folder");

        assert!(!legacy_game_path.exists());
        assert!(loot_game_path.is_dir());
        assert!(loot_game_path.join("file.txt").is_file());
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn should_not_move_a_file_at_the_legacy_folder_path(game_id: GameId) {
        let temp_dir = tempdir().unwrap();
        let legacy_game_path = temp_dir.path().join("folder");

        std::fs::write(&legacy_game_path, []).unwrap();

        init_loot_game_folder(temp_dir.path(), &settings(game_id)).unwrap();

        let loot_game_path = temp_dir.path().join("games").join("folder");

        assert!(legacy_game_path.is_file());
        assert!(loot_game_path.is_dir());
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn should_create_the_games_folder_when_migrating(game_id: GameId) {
        let temp_dir = tempdir().unwrap();
        let legacy_game_path = temp_dir.path().join("folder");

        std::fs::create_dir_all(&legacy_game_path).unwrap();
        std::fs::write(legacy_game_path.join("file.txt"), []).unwrap();

        let games_path = temp_dir.path().join("games");

        assert!(!games_path.exists());

        init_loot_game_folder(temp_dir.path(), &settings(game_id)).unwrap();

        let loot_game_path = games_path.join("folder");

        assert!(!legacy_game_path.exists());
        assert!(loot_game_path.is_dir());
        assert!(loot_game_path.join("file.txt").is_file());
    }

    #[test]
    fn should_migrate_the_skyrim_se_legacy_folder() {
        let temp_dir = tempdir().unwrap();
        let legacy_game_path = temp_dir.path().join("SkyrimSE");

        std::fs::create_dir_all(&legacy_game_path).unwrap();
        std::fs::write(legacy_game_path.join("file.txt"), []).unwrap();

        let games_path = temp_dir.path().join("games");

        assert!(!games_path.exists());

        init_loot_game_folder(temp_dir.path(), &settings(GameId::TES5SE)).unwrap();

        let loot_game_path = games_path.join("folder");

        assert!(!legacy_game_path.exists());
        assert!(loot_game_path.is_dir());
        assert!(loot_game_path.join("file.txt").is_file());
    }
}

mod game {
    use array_parameterized_test::{parameterized_test, test_parameter};
    use encoding_rs::WINDOWS_1252;

    use crate::tests::{BLANK_ESM, BLANK_ESP, BLANK_MASTER_DEPENDENT_ESM, assert_eq_empty_slice};

    use super::*;

    // This omits OpenMW and Oblivion Remastered because they need some test expectations changed.
    #[test_parameter]
    const PARAMETERIZED_GAME_IDS: [GameId; 13] = [
        GameId::TES3,
        GameId::TES4,
        GameId::Nehrim,
        GameId::TES5,
        GameId::Enderal,
        GameId::TES5SE,
        GameId::EnderalSE,
        GameId::TES5VR,
        GameId::FO3,
        GameId::FONV,
        GameId::FO4,
        GameId::FO4VR,
        GameId::Starfield,
    ];

    const BLANK_DIFFERENT_ESM: &str = "Blank - Different.esm";
    const BLANK_DIFFERENT_ESP: &str = "Blank - Different.esp";
    const BLANK_DIFFERENT_MASTER_DEPENDENT_ESM: &str = "Blank - Different Master Dependent.esm";
    const BLANK_DIFFERENT_MASTER_DEPENDENT_ESP: &str = "Blank - Different Master Dependent.esp";
    const NON_ASCII_ESP: &str = "nonÁscii.esp";

    struct GameFixture {
        _temp: TempDir,
        game: Game,
    }

    fn create_game(game_id: GameId) -> GameFixture {
        let temp = tempfile::tempdir().unwrap();

        create_game_at(temp, game_id)
    }

    fn create_game_at(temp: TempDir, game_id: GameId) -> GameFixture {
        let fixture = crate::tests::GameFixture::new(game_id, temp.path());

        let game = Game::new(fixture.settings, fixture.loot_data_path).unwrap();

        GameFixture { _temp: temp, game }
    }

    fn is_asterisk_load_order_game(game_id: GameId) -> bool {
        matches!(
            game_id,
            GameId::TES5SE
                | GameId::EnderalSE
                | GameId::TES5VR
                | GameId::FO4
                | GameId::FO4VR
                | GameId::Starfield
        )
    }

    impl GameFixture {
        fn copy_plugin(&self, filename: &str) -> PathBuf {
            self.copy_plugin_as(filename, filename)
        }

        fn copy_plugin_as(&self, source_filename: &str, destination_filename: &str) -> PathBuf {
            crate::tests::copy_plugin_as(&self.game.settings, source_filename, destination_filename)
        }

        fn write_load_order(&self, entries: &[(&str, bool)]) {
            #[expect(clippy::wildcard_enum_match_arm)]
            match self.game.settings.id() {
                GameId::TES3 => {
                    let mut file =
                        fs::File::create(self.game.settings.game_path().join("Morrowind.ini"))
                            .unwrap();

                    writeln!(file, "[Game Files]").unwrap();

                    for (index, (name, _)) in entries.iter().filter(|entry| entry.1).enumerate() {
                        write_windows_1252_line(&mut file, &format!("GameFile{index}={name}"));
                    }
                }
                GameId::TES5 | GameId::Enderal => {
                    let path = self
                        .game
                        .settings
                        .game_local_path()
                        .unwrap()
                        .join("loadorder.txt");
                    let mut file = fs::File::create(path).unwrap();
                    for (name, _) in entries {
                        write_windows_1252_line(&mut file, name);
                    }
                }
                game_id => {
                    let path = if game_id == GameId::OblivionRemastered {
                        self.game.settings.data_path().join("Plugins.txt")
                    } else {
                        self.game
                            .settings
                            .game_local_path()
                            .unwrap()
                            .join("Plugins.txt")
                    };
                    let mut file = fs::File::create(path).unwrap();
                    for (name, active) in entries {
                        if *active && is_asterisk_load_order_game(game_id) {
                            write!(file, "*").unwrap();
                        }

                        if *active || is_asterisk_load_order_game(game_id) {
                            write_windows_1252_line(&mut file, name);
                        }
                    }
                }
            }

            if matches!(
                self.game.settings.id(),
                GameId::TES3 | GameId::TES4 | GameId::Nehrim | GameId::FO3 | GameId::FONV
            ) {
                let mut timestamp = SystemTime::now();

                for (name, _) in entries {
                    let mut path = self.game.settings.data_path().join(name);
                    if !path.exists() {
                        path.set_file_name(format!("{name}.ghost"));
                    }

                    fs::OpenOptions::new()
                        .write(true)
                        .open(path)
                        .unwrap()
                        .set_times(FileTimes::new().set_modified(timestamp))
                        .unwrap();

                    timestamp += Duration::from_secs(60);
                }
            }
        }
    }

    fn write_windows_1252_line(file: &mut impl Write, text: &str) {
        let (encoded, _, unmappable) = WINDOWS_1252.encode(text);

        assert!(
            !unmappable,
            "text contains characters that cannot be mapped to Windows-1252: {text}"
        );

        file.write_all(&encoded).unwrap();
        file.write_all(b"\n").unwrap();
    }

    fn blank_esm_crc(game_id: GameId) -> u32 {
        #[expect(clippy::wildcard_enum_match_arm)]
        match game_id {
            GameId::TES3 => 0x790D_C6FB,
            GameId::TES4 | GameId::Nehrim => 0x374E_2A6F,
            _ => 0x6A12_73DC,
        }
    }

    mod new {
        use super::*;

        #[test]
        fn should_keep_values_and_derive_paths() {
            let temp = tempfile::tempdir().unwrap();
            let game_path = temp.path().join("install");
            let local_path = temp.path().join("local");
            let loot_data_path = temp.path().join("loot");

            fs::create_dir_all(GameId::TES5SE.data_path(&game_path)).unwrap();
            fs::create_dir_all(&local_path).unwrap();

            let mut settings =
                GameSettings::new(GameId::TES5SE, "non\u{00c1}sciiFolder".to_owned());
            settings.set_name("Custom Name".to_owned());
            settings.set_master_filename("Custom.esm".to_owned());
            settings.set_minimum_header_version(1.25);
            settings.set_masterlist_source("https://example.invalid/masterlist.yaml".to_owned());
            settings.set_game_path(game_path.clone());
            settings.set_game_local_path(Some(local_path.clone()));

            let game = Game::new(settings, loot_data_path.clone()).unwrap();

            assert_eq!(GameId::TES5SE, game.settings.id());
            assert_eq!("Custom Name", game.settings.name());
            assert_eq!("Custom.esm", game.settings.master_filename());
            assert_eq!(1.25, game.settings.minimum_header_version());
            assert_eq!(
                "https://example.invalid/masterlist.yaml",
                game.settings.masterlist_source()
            );
            assert_eq!(game_path, game.settings.game_path());
            assert_eq!(Some(local_path.as_path()), game.settings.game_local_path());

            let game_folder = game
                .loot_data_path
                .join("games")
                .join(game.settings.loot_folder_name());

            assert_eq!(
                game_folder.join(MASTERLIST_FILENAME),
                game.masterlist_path()
            );
            assert_eq!(game_folder.join("userlist.yaml"), game.userlist_path());
            assert_eq!(
                game_folder.join("group_node_positions.bin"),
                game.group_node_positions_path()
            );
            assert_eq!(
                game_folder.join("old_messages.json"),
                game.old_messages_path()
            );
        }

        #[test]
        fn should_fail_if_game_path_is_empty() {
            let temp = tempfile::tempdir().unwrap();
            let local_path = temp.path().join("local");

            fs::create_dir_all(&local_path).unwrap();

            let mut settings = GameSettings::new(GameId::TES5SE, "TestGame".to_owned());
            settings.set_game_local_path(Some(local_path));

            assert_eq!(
                "the path \"\" does not resolve to a directory",
                Game::new(settings, temp.path().join("loot"))
                    .unwrap_err()
                    .to_string()
            );
        }

        #[cfg(not(windows))]
        #[test]
        fn should_only_be_allowed_without_game_local_path_for_morrowind() {
            let temp = tempfile::tempdir().unwrap();
            let game_path = temp.path().join("install");

            fs::create_dir_all(&game_path).unwrap();

            let mut morrowind = GameSettings::new(GameId::TES3, "Morrowind".to_owned());
            morrowind.set_game_path(game_path.clone());

            Game::new(morrowind, temp.path().join("loot")).unwrap();

            let mut skyrim = GameSettings::new(GameId::TES5SE, "Skyrim".to_owned());
            skyrim.set_game_path(game_path);

            assert_eq!(
                "failed to initialise the load order game settings",
                Game::new(skyrim, temp.path().join("loot"))
                    .unwrap_err()
                    .to_string()
            );
        }

        #[cfg(windows)]
        #[test]
        fn should_use_local_app_data_on_windows_when_game_local_path_is_none() {
            use crate::os::get_local_app_data;

            let temp = tempfile::tempdir().unwrap();
            let game_path = temp.path().join("install");

            fs::create_dir_all(GameId::TES5SE.data_path(&game_path)).unwrap();

            let mut settings = GameSettings::new(GameId::TES5SE, "Skyrim".to_owned());
            settings.set_game_path(game_path);

            let game = Game::new(settings, temp.path().join("loot")).unwrap();

            // Default LOOT folder name matches each game's own local app data
            // folder name.
            let expected = get_local_app_data()
                .unwrap()
                .join(game.settings.id().default_loot_folder_name());

            assert_eq!(expected, game.active_plugins_file_path().parent().unwrap());
        }
    }

    #[test]
    fn is_creation_club_plugin_should_return_true_for_plugins_listed_in_ccc_file() {
        let fixture = create_game(GameId::TES5SE);
        let ccc_path = fixture.game.settings().game_path().join("Skyrim.ccc");
        let cc_plugin = "ccPlugin.esp";
        fs::write(&ccc_path, cc_plugin).unwrap();

        fixture.game.load_creation_club_plugins().unwrap();

        assert!(!fixture.game.is_creation_club_plugin(BLANK_ESM.to_owned()));
        assert!(fixture.game.is_creation_club_plugin(cc_plugin.to_owned()));
    }

    #[parameterized_test(PARAMETERIZED_GAME_IDS)]
    fn redate_plugins_should_only_redate_supported_games_and_resolve_ghosted_files(
        game_id: GameId,
    ) {
        const GHOSTED_ESP: &str = "Blank.esp.ghost";

        let mut fixture = create_game(game_id);
        let filenames = [
            BLANK_ESM,
            BLANK_DIFFERENT_ESM,
            BLANK_ESP,
            BLANK_DIFFERENT_ESP,
        ];
        for filename in filenames {
            if filename == BLANK_ESP {
                fixture.copy_plugin_as(filename, GHOSTED_ESP);
            } else {
                fixture.copy_plugin(filename);
            }
        }

        fixture.write_load_order(&[
            (BLANK_ESM, false),
            (BLANK_DIFFERENT_ESM, false),
            (BLANK_ESP, false),
            (BLANK_DIFFERENT_ESP, false),
        ]);
        fixture.game.load_all_installed_plugins(true).unwrap();

        let timestamp = SystemTime::now();
        for (index, filename) in filenames.iter().enumerate() {
            let path = fixture
                .game
                .settings
                .data_path()
                .join(if *filename == BLANK_ESP {
                    GHOSTED_ESP
                } else {
                    filename
                });

            #[expect(clippy::as_conversions)]
            let modified = timestamp - Duration::from_secs(index as u64 * 60);

            fs::OpenOptions::new()
                .write(true)
                .open(path)
                .unwrap()
                .set_times(FileTimes::new().set_modified(modified))
                .unwrap();
        }

        fixture.game.redate_plugins().unwrap();

        for (index, filename) in filenames.iter().enumerate() {
            let path = fixture
                .game
                .settings
                .data_path()
                .join(if *filename == BLANK_ESP {
                    GHOSTED_ESP
                } else {
                    filename
                });

            #[expect(clippy::as_conversions)]
            let offset = Duration::from_secs(index as u64 * 60);

            let expected = if game_id.should_allow_redating() {
                timestamp + offset
            } else {
                timestamp - offset
            };

            assert_eq!(expected, fs::metadata(path).unwrap().modified().unwrap());
        }
    }

    mod load_all_installed_plugins {
        use crate::tests::testing_plugins_path;

        use super::*;

        #[parameterized_test(PARAMETERIZED_GAME_IDS)]
        fn should_load_plugin_headers_if_passed_true(game_id: GameId) {
            let fixture = create_game(game_id);
            fixture.copy_plugin(BLANK_ESM);
            fixture.copy_plugin(BLANK_ESP);

            fixture.game.load_all_installed_plugins(true).unwrap();

            assert_eq!(2, fixture.game.plugins().len());

            let plugin = fixture.game.plugin(BLANK_ESM).unwrap();

            assert_eq!(Some("5.0"), plugin.version());
            assert_eq!(None, plugin.crc());
        }

        #[parameterized_test(PARAMETERIZED_GAME_IDS)]
        fn should_fully_load_plugins_if_passed_false(game_id: GameId) {
            let fixture = create_game(game_id);
            fixture.copy_plugin(BLANK_ESM);
            fixture.copy_plugin(BLANK_ESP);

            fixture.game.load_all_installed_plugins(false).unwrap();

            assert_eq!(2, fixture.game.plugins().len());

            let plugin = fixture.game.plugin(BLANK_ESM).unwrap();

            assert_eq!(Some("5.0"), plugin.version());
            assert_eq!(Some(blank_esm_crc(game_id)), plugin.crc());
        }

        #[parameterized_test(ALL_GAME_IDS)]
        fn should_not_add_invalid_plugin_warnings_for_ghosted_plugins(game_id: GameId) {
            let fixture = create_game(game_id);
            fixture.copy_plugin_as(BLANK_ESM, "Blank.esm.ghost");

            fixture.game.load_all_installed_plugins(false).unwrap();

            let messages = fixture.game.messages("en", false).unwrap();
            assert_eq!(1, messages.len());
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[0].source);
        }

        // Most games do not support external paths, Fallout 4 does.
        #[test]
        fn should_load_plugins_at_external_paths() {
            let temp = tempfile::tempdir().unwrap();
            let game_path = temp.path().join("games").join("game");
            let dlc_plugin_name = "DLCCoast.esm";

            fs::create_dir_all(&game_path).unwrap();
            fs::write(game_path.join("appxmanifest.xml"), "").unwrap();

            let external_data_path = game_path
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .join("Fallout 4- Far Harbor (PC)")
                .join("Content")
                .join("Data");

            fs::create_dir_all(&external_data_path).unwrap();
            fs::copy(
                testing_plugins_path(GameId::FO4).join(BLANK_ESM),
                external_data_path.join(dlc_plugin_name),
            )
            .unwrap();

            let fixture = create_game_at(temp, GameId::FO4);

            fixture.game.load_all_installed_plugins(false).unwrap();

            assert!(fixture.game.plugin(dlc_plugin_name).is_some());
        }

        // Only OpenMW and Oblivion Remastered support symlinked plugins on
        // Windows, and they're not covered by these tests.
        #[cfg(windows)]
        #[parameterized_test(PARAMETERIZED_GAME_IDS)]
        fn should_ignore_symlinks_for_parameterized_games(game_id: GameId) {
            let fixture = create_game(game_id);
            let source_path = fixture.copy_plugin(BLANK_ESM);
            let symlink_path = fixture.game.settings.data_path().join("Blank.symlink.esm");

            std::os::windows::fs::symlink_file(source_path, symlink_path).unwrap();

            fixture.game.load_all_installed_plugins(true).unwrap();

            assert_eq!(None, fixture.game.plugin("Blank.symlink.esm"),);
        }

        #[cfg(unix)]
        #[parameterized_test(PARAMETERIZED_GAME_IDS)]
        fn should_follow_plugin_file_symlinks(game_id: GameId) {
            let fixture = create_game(game_id);
            let source_path = fixture.copy_plugin(BLANK_ESM);
            let symlink_path = fixture.game.settings.data_path().join("Blank.symlink.esm");

            std::os::unix::fs::symlink(source_path, symlink_path).unwrap();

            fixture.game.load_all_installed_plugins(true).unwrap();

            assert_ne!(None, fixture.game.plugin("Blank.symlink.esm"));
        }

        #[parameterized_test(PARAMETERIZED_GAME_IDS)]
        fn should_replace_previous_removed_plugin_warnings(game_id: GameId) {
            let fixture = create_game(game_id);

            let path = fixture.copy_plugin_as(BLANK_ESM, "invalid.esm");
            fs::OpenOptions::new()
                .append(true)
                .open(&path)
                .unwrap()
                .write_all(b"Not a valid plugin")
                .unwrap();

            fixture.game.load_all_installed_plugins(false).unwrap();

            let messages = fixture.game.messages("en", false).unwrap();

            assert_eq!(2, messages.len());
            assert_eq!(
                SourcedMessage::from_plain_text(
                    MessageType::Warn,
                    MessageSource::RemovedPluginsCheck,
                    "LOOT has detected that \"invalid.esm\" is invalid and is now ignoring it."
                ),
                messages[0]
            );
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[1].source);

            let renamed_path = fixture.game.settings.data_path().join("invalid.esp");
            fs::rename(path, renamed_path).unwrap();

            fixture.game.load_all_installed_plugins(false).unwrap();

            let messages = fixture.game.messages("en", false).unwrap();

            assert_eq!(2, messages.len());
            assert_eq!(
                SourcedMessage::from_plain_text(
                    MessageType::Warn,
                    MessageSource::RemovedPluginsCheck,
                    "LOOT has detected that \"invalid.esp\" is invalid and is now ignoring it."
                ),
                messages[0]
            );
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[1].source);
        }
    }

    mod are_plugins_fully_loaded {
        use super::*;

        #[test]
        fn should_be_false_by_default() {
            let fixture = create_game(GameId::TES5SE);

            assert!(!fixture.game.are_plugins_fully_loaded());
        }

        #[test]
        fn should_be_false_after_loading_headers_only() {
            let fixture = create_game(GameId::TES5SE);

            fixture.game.load_all_installed_plugins(true).unwrap();

            assert!(!fixture.game.are_plugins_fully_loaded());
        }

        #[test]
        fn should_be_true_after_fully_loading_plugins() {
            let fixture = create_game(GameId::TES5SE);

            fixture.game.load_all_installed_plugins(false).unwrap();

            assert!(fixture.game.are_plugins_fully_loaded());
        }
    }

    #[test]
    fn should_support_load_creation_club_plugins_installed_plugins_and_metadata_concurrently() {
        let fixture = create_game(GameId::TES5SE);
        fixture.copy_plugin(BLANK_ESP);
        let masterlist_path = fixture.game.masterlist_path();
        fs::create_dir_all(masterlist_path.parent().unwrap()).unwrap();
        fs::write(masterlist_path, "groups: [{name: A}]\n").unwrap();

        let barrier = std::sync::Barrier::new(3);
        let game = &fixture.game;
        let barrier = &barrier;
        std::thread::scope(|scope| {
            scope.spawn(move || {
                barrier.wait();
                game.load_creation_club_plugins().unwrap();
            });

            scope.spawn(move || {
                barrier.wait();
                game.load_all_installed_plugins(true).unwrap();
            });

            scope.spawn(move || {
                barrier.wait();
                game.load_metadata(Path::new("")).unwrap();
            });
        });

        assert!(fixture.game.plugin(BLANK_ESP).is_some());
        assert_eq!(
            vec![Group::new("default".to_owned()), Group::new("A".to_owned())],
            fixture.game.masterlist_groups()
        );
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn supports_light_plugins_should_account_for_game_and_skse_vr_plugin(game_id: GameId) {
        let fixture = create_game(game_id);
        let data_path = fixture.game.settings.data_path();

        let supported = matches!(
            game_id,
            GameId::TES5SE | GameId::EnderalSE | GameId::FO4 | GameId::Starfield
        );

        assert_eq!(supported, fixture.game.supports_light_plugins());

        if game_id == GameId::TES5VR {
            let skse_plugin = data_path
                .join("SKSE")
                .join("Plugins")
                .join("skyrimvresl.dll");

            fs::create_dir_all(skse_plugin.parent().unwrap()).unwrap();
            fs::write(skse_plugin, "").unwrap();

            assert!(fixture.game.supports_light_plugins());
        }
    }

    mod active_load_order_index {
        use super::*;

        #[test]
        fn should_return_none_for_inactive_plugins() {
            let fixture = create_game(GameId::TES5SE);
            fixture.copy_plugin(BLANK_ESP);

            fixture.game.load_all_installed_plugins(true).unwrap();

            assert_eq!(
                None,
                fixture.game.active_load_order_index(
                    &fixture.game.plugin(BLANK_ESP).unwrap(),
                    &fixture.game.load_order()
                )
            );
        }

        #[test]
        fn should_ignore_inactive_plugins() {
            let fixture = create_game(GameId::TES5SE);
            for filename in [
                BLANK_ESM,
                BLANK_DIFFERENT_ESM,
                BLANK_MASTER_DEPENDENT_ESM,
                BLANK_DIFFERENT_MASTER_DEPENDENT_ESP,
            ] {
                fixture.copy_plugin(filename);
            }
            fixture.write_load_order(&[
                (BLANK_DIFFERENT_ESM, true),
                (BLANK_ESM, true),
                (BLANK_MASTER_DEPENDENT_ESM, false),
                (BLANK_DIFFERENT_MASTER_DEPENDENT_ESP, true),
            ]);
            fixture.game.load_all_installed_plugins(true).unwrap();

            assert_eq!(
                Some(1),
                fixture.game.active_load_order_index(
                    &fixture.game.plugin(BLANK_ESM).unwrap(),
                    &fixture.game.load_order()
                )
            );
            assert_eq!(
                Some(2),
                fixture.game.active_load_order_index(
                    &fixture
                        .game
                        .plugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP)
                        .unwrap(),
                    &fixture.game.load_order()
                )
            );
        }

        #[test]
        fn should_compare_non_ascii_names_case_insensitively() {
            let fixture = create_game(GameId::TES5SE);
            fixture.copy_plugin_as(BLANK_ESP, NON_ASCII_ESP);
            fixture.write_load_order(&[(NON_ASCII_ESP, true)]);
            fixture.game.load_all_installed_plugins(true).unwrap();

            assert_eq!(
                Some(0),
                fixture.game.active_load_order_index(
                    &fixture.game.plugin(NON_ASCII_ESP).unwrap(),
                    &["nonáscii.esp"]
                )
            );
        }
    }

    mod set_load_order {
        use super::*;

        #[test]
        fn should_backup_an_empty_order_if_no_plugins_are_loaded() {
            let mut fixture = create_game(GameId::TES5SE);
            let initial_order = [
                (BLANK_ESM, true),
                (BLANK_DIFFERENT_ESM, false),
                (BLANK_ESP, true),
                (BLANK_DIFFERENT_ESP, false),
            ];
            for (filename, _) in initial_order {
                fixture.copy_plugin(filename);
            }
            fixture.write_load_order(&initial_order);

            fixture
                .game
                .set_load_order(&[
                    BLANK_DIFFERENT_ESM,
                    BLANK_ESM,
                    BLANK_DIFFERENT_ESP,
                    BLANK_ESP,
                ])
                .unwrap();

            let backups = fixture.game.find_load_order_backups().unwrap();
            assert_eq!(1, backups.len());
            assert_eq_empty_slice!(String, backups[0].load_order);
        }

        #[test]
        fn should_backup_loaded_plugin_order() {
            let mut fixture = create_game(GameId::TES5SE);
            let initial_order = [
                (BLANK_ESM, true),
                (BLANK_DIFFERENT_ESM, false),
                (BLANK_ESP, true),
                (BLANK_DIFFERENT_ESP, false),
            ];
            for (filename, _) in initial_order {
                fixture.copy_plugin(filename);
            }
            fixture.write_load_order(&initial_order);
            fixture.game.load_all_installed_plugins(true).unwrap();

            let current_order = fixture.game.load_order();

            fixture
                .game
                .set_load_order(&[
                    BLANK_DIFFERENT_ESM,
                    BLANK_ESM,
                    BLANK_DIFFERENT_ESP,
                    BLANK_ESP,
                ])
                .unwrap();

            let backups = fixture.game.find_load_order_backups().unwrap();

            assert_eq!(1, backups.len());
            assert_eq!(current_order, backups[0].load_order);
        }

        #[test]
        fn set_load_order_should_keep_only_the_ten_newest_backups() {
            let mut fixture = create_game(GameId::TES5SE);

            for _ in 0..10 {
                fixture.game.set_load_order(&[]).unwrap();
                std::thread::sleep(Duration::from_millis(2));
            }

            let mut backups: Vec<_> = fixture
                .game
                .find_load_order_backups()
                .unwrap()
                .into_iter()
                .map(|b| b.unix_timestamp_ms)
                .collect();
            backups.sort_unstable();

            fixture.game.set_load_order(&[]).unwrap();

            let mut new_backups: Vec<_> = fixture
                .game
                .find_load_order_backups()
                .unwrap()
                .into_iter()
                .map(|b| b.unix_timestamp_ms)
                .collect();
            new_backups.sort_unstable();

            assert_eq!(backups[1..], new_backups[..9]);
        }
    }

    #[test]
    fn messages_should_include_the_default_unsorted_warning() {
        let fixture = create_game(GameId::TES5SE);
        let messages = fixture.game.messages("en", false).unwrap();

        assert_eq!(1, messages.len());
        assert_eq!(MessageType::Warn, messages[0].message_type);
        assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[0].source);
        assert_eq!(
            "You have not sorted your load order this session\\.",
            messages[0].text
        );
    }

    #[test]
    fn is_load_order_ambiguous_should_return_true_when_ambiguous() {
        let fixture = create_game(GameId::TES5SE);
        fixture.copy_plugin(BLANK_ESM);
        fixture.write_load_order(&[(BLANK_ESM, true)]);

        let inner = &fixture.game.inner;
        fixture
            .game
            .load_current_load_order_state(&mut inner.write().unwrap());

        assert!(!fixture.game.is_load_order_ambiguous().unwrap());

        fs::write(fixture.game.active_plugins_file_path(), "").unwrap();

        assert!(fixture.game.is_load_order_ambiguous().unwrap());
    }

    mod sort_plugins {
        use crate::tests::testing_plugins_path;

        use super::*;

        #[test]
        fn should_include_external_plugins() {
            let temp = tempfile::tempdir().unwrap();
            let game_path = temp.path().join("games").join("game");

            fs::create_dir_all(&game_path).unwrap();
            fs::write(game_path.join("appxmanifest.xml"), "").unwrap();

            let external_data_path = game_path
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .join("Fallout 4- Far Harbor (PC)")
                .join("Content")
                .join("Data");

            fs::create_dir_all(&external_data_path).unwrap();
            fs::copy(
                testing_plugins_path(GameId::FO4).join(BLANK_ESM),
                external_data_path.join("DLCCoast.esm"),
            )
            .unwrap();

            let mut fixture = create_game_at(temp, GameId::FO4);

            let expected_order = [
                "DLCCoast.esm",
                BLANK_ESM,
                BLANK_DIFFERENT_ESM,
                BLANK_MASTER_DEPENDENT_ESM,
                BLANK_DIFFERENT_MASTER_DEPENDENT_ESM,
                BLANK_ESP,
                BLANK_DIFFERENT_ESP,
                "Blank - Master Dependent.esp",
                BLANK_DIFFERENT_MASTER_DEPENDENT_ESP,
                "Blank - Plugin Dependent.esp",
                "Blank - Different Plugin Dependent.esp",
                NON_ASCII_ESP,
            ];
            for filename in expected_order.iter().skip(1) {
                if *filename == NON_ASCII_ESP {
                    fixture.copy_plugin_as(BLANK_ESP, filename);
                } else {
                    fixture.copy_plugin(filename);
                }
            }

            fixture.write_load_order(&[
                (BLANK_ESM, true),
                (BLANK_DIFFERENT_ESM, false),
                (BLANK_MASTER_DEPENDENT_ESM, false),
                (BLANK_DIFFERENT_MASTER_DEPENDENT_ESM, false),
                (BLANK_ESP, false),
                (BLANK_DIFFERENT_ESP, false),
                ("Blank - Master Dependent.esp", false),
                (BLANK_DIFFERENT_MASTER_DEPENDENT_ESP, true),
                ("Blank - Plugin Dependent.esp", false),
                ("Blank - Different Plugin Dependent.esp", false),
                (NON_ASCII_ESP, true),
            ]);
            fixture.game.load_all_installed_plugins(true).unwrap();

            assert_eq!(
                expected_order,
                fixture.game.sort_plugins().unwrap().as_slice()
            );
        }

        #[test]
        fn should_replace_cyclic_interaction_messages() {
            let mut fixture = create_game(GameId::TES5SE);

            for filename in [
                BLANK_ESM,
                BLANK_MASTER_DEPENDENT_ESM,
                BLANK_DIFFERENT_ESM,
                BLANK_DIFFERENT_MASTER_DEPENDENT_ESM,
            ] {
                fixture.copy_plugin(filename);
            }

            fixture.game.load_all_installed_plugins(true).unwrap();

            let mut metadata = PluginMetadata::new(BLANK_ESM).unwrap();
            metadata.set_load_after_files(vec![MetadataFile::new(
                BLANK_MASTER_DEPENDENT_ESM.to_owned(),
            )]);

            fixture.game.add_user_metadata(metadata);

            assert_eq!(
                "found a cycle: Blank - Master Dependent.esm --[User Load After]-> Blank.esm --[Master]-> Blank - Master Dependent.esm",
                fixture.game.sort_plugins().unwrap_err().to_string()
            );

            let messages = fixture.game.messages("en", false).unwrap();

            assert_eq!(
                SourcedMessage::from_formatted_text(
                    MessageType::Error,
                    MessageSource::CyclicInteraction,
                    "Cyclic interaction detected between \"Blank \\- Master Dependent\\.esm\" and \"Blank\\.esm\": \n\nBlank - Master Dependent.esm\\\n&emsp;[User Load After]\\\nBlank.esm\\\n&emsp;[Master]\\\nBlank - Master Dependent.esm".to_owned()
                ),
                messages[0]
            );

            fixture.game.clear_user_metadata(BLANK_ESM);

            let mut metadata = PluginMetadata::new(BLANK_DIFFERENT_ESM).unwrap();
            metadata.set_load_after_files(vec![MetadataFile::new(
                BLANK_DIFFERENT_MASTER_DEPENDENT_ESM.to_owned(),
            )]);

            fixture.game.add_user_metadata(metadata);

            assert_eq!(
                "found a cycle: Blank - Different Master Dependent.esm --[User Load After]-> Blank - Different.esm --[Master]-> Blank - Different Master Dependent.esm",
                fixture.game.sort_plugins().unwrap_err().to_string()
            );

            let messages = fixture.game.messages("en", false).unwrap();

            assert_eq!(
                SourcedMessage::from_formatted_text(
                    MessageType::Error,
                    MessageSource::CyclicInteraction,
                    "Cyclic interaction detected between \"Blank \\- Different Master Dependent\\.esm\" and \"Blank \\- Different\\.esm\": \n\nBlank - Different Master Dependent.esm\\\n&emsp;[User Load After]\\\nBlank - Different.esm\\\n&emsp;[Master]\\\nBlank - Different Master Dependent.esm".to_owned()
                ),
                messages[0]
            );
        }

        #[test]
        fn should_replace_undefined_group_messages() {
            let mut fixture = create_game(GameId::TES5SE);

            fixture.game.set_user_groups(vec![
                Group::new("B".to_owned()).with_after_groups(vec!["A".to_owned()]),
            ]);

            assert_eq!(
                "the group \"A\" does not exist",
                fixture.game.sort_plugins().unwrap_err().to_string()
            );

            let messages = fixture.game.messages("en", false).unwrap();

            assert_eq!(2, messages.len());
            assert_eq!(
                SourcedMessage::from_plain_text(
                    MessageType::Error,
                    MessageSource::MissingGroup,
                    "The group \"A\" does not exist."
                ),
                messages[0]
            );
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[1].source);

            fixture.game.set_user_groups(vec![
                Group::new("D".to_owned()).with_after_groups(vec!["C".to_owned()]),
            ]);

            assert_eq!(
                "the group \"C\" does not exist",
                fixture.game.sort_plugins().unwrap_err().to_string()
            );

            let messages = fixture.game.messages("en", false).unwrap();

            assert_eq!(2, messages.len());
            assert_eq!(
                SourcedMessage::from_plain_text(
                    MessageType::Error,
                    MessageSource::MissingGroup,
                    "The group \"C\" does not exist."
                ),
                messages[0]
            );
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[1].source);
        }

        #[test]
        fn should_replace_missing_master_messages() {
            let mut fixture = create_game(GameId::TES3);
            fixture.copy_plugin(BLANK_MASTER_DEPENDENT_ESM);

            fixture.game.load_all_installed_plugins(true).unwrap();

            assert_eq!(
                "the plugin \"Blank.esm\" has not been loaded",
                fixture.game.sort_plugins().unwrap_err().to_string()
            );

            let messages = fixture.game.messages("en", false).unwrap();

            assert_eq!(2, messages.len());
            assert_eq!(
                SourcedMessage::from_plain_text(
                    MessageType::Error,
                    MessageSource::MissingMaster,
                    "Sorting failed because there is at least one installed plugin that depends on \"Blank.esm\", which is not installed.",
                ),
                messages[0]
            );
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[1].source);

            fixture.copy_plugin(BLANK_ESM);
            fixture.copy_plugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESM);

            fixture.game.load_all_installed_plugins(true).unwrap();

            assert_eq!(
                "the plugin \"Blank - Different.esm\" has not been loaded",
                fixture.game.sort_plugins().unwrap_err().to_string()
            );

            let messages = fixture.game.messages("en", false).unwrap();

            assert_eq!(2, messages.len());
            assert_eq!(
                SourcedMessage::from_plain_text(
                    MessageType::Error,
                    MessageSource::MissingMaster,
                    "Sorting failed because there is at least one installed plugin that depends on \"Blank - Different.esm\", which is not installed.",
                ),
                messages[0]
            );
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[1].source);
        }
    }

    #[test]
    fn sort_count_should_control_the_default_unsorted_warning() {
        let mut fixture = create_game(GameId::TES5SE);
        let messages = fixture.game.messages("en", false).unwrap();

        assert_eq!(1, messages.len());
        assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[0].source);

        fixture.game.increment_sort_count();

        assert_eq_empty_slice!(SourcedMessage, fixture.game.messages("en", false).unwrap());

        for _ in 0..5 {
            fixture.game.decrement_sort_count();

            assert_eq!(messages, fixture.game.messages("en", false).unwrap());
        }

        fixture.game.increment_sort_count();

        assert_eq_empty_slice!(SourcedMessage, fixture.game.messages("en", false).unwrap());
    }

    #[cfg(not(windows))]
    #[test]
    fn messages_should_include_case_sensitive_path_warnings_when_requested() {
        let fixture = create_game(GameId::TES5SE);

        let messages = fixture.game.messages("en", true).unwrap();

        assert_eq!(3, messages.len());
        assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[0].source);
        assert_eq!(MessageSource::CaseSensitivePathCheck, messages[1].source);
        assert_eq!(MessageSource::CaseSensitivePathCheck, messages[2].source);

        let messages = fixture.game.messages("en", false).unwrap();

        assert_eq!(1, messages.len());
        assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[0].source);
    }

    #[test]
    fn appended_messages_should_keep_their_order_before_the_default_warning() {
        let fixture = create_game(GameId::TES5SE);
        let messages = [
            SourcedMessage::from_plain_text(MessageType::Say, MessageSource::MessageMetadata, "1"),
            SourcedMessage::from_plain_text(
                MessageType::Error,
                MessageSource::MessageMetadata,
                "2",
            ),
        ];
        fixture.game.append_messages(messages.to_vec());

        let game_messages = fixture.game.messages("en", false).unwrap();

        assert_eq!(3, game_messages.len());
        assert_eq!(messages[0], game_messages[0]);
        assert_eq!(messages[1], game_messages[1]);
        assert_eq!(
            MessageSource::UnsortedLoadOrderCheck,
            game_messages[2].source
        );
    }

    mod load_metadata {
        use super::*;

        #[test]
        fn should_load_masterlist_and_user_metadata() {
            let fixture = create_game(GameId::TES5SE);
            fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
            fs::write(fixture.game.masterlist_path(), "groups:\n  - name: A\n").unwrap();
            fs::write(
                fixture.game.userlist_path(),
                "plugins:\n  - name: Blank.esp\n    group: A\n",
            )
            .unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            assert_eq!(
                vec![Group::new("default".to_owned()), Group::new("A".to_owned())],
                fixture.game.masterlist_groups()
            );
            assert_eq!(
                None,
                fixture.game.masterlist_metadata(BLANK_ESP, false).unwrap()
            );
            assert_eq!(
                vec![Group::new("default".to_owned())],
                fixture.game.user_groups()
            );
            assert_eq!(
                Some("A"),
                fixture
                    .game
                    .user_metadata(BLANK_ESP, false)
                    .unwrap()
                    .unwrap()
                    .group()
            );
        }

        #[test]
        fn should_parse_a_present_prelude() {
            let fixture = create_game(GameId::TES5SE);
            fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
            fs::write(
                fixture.game.masterlist_path(),
                "prelude: {}\ngroups:\n  - name: *groupName\n",
            )
            .unwrap();

            let prelude_path = fixture.game.loot_data_path.join("prelude.yaml");

            fs::write(&prelude_path, "prelude:\n- &groupName A\n").unwrap();

            fixture.game.load_metadata(&prelude_path).unwrap();

            assert_eq!(
                vec![Group::new("default".to_owned()), Group::new("A".to_owned())],
                fixture.game.masterlist_groups()
            );
        }

        #[test]
        fn should_replace_existing_parsing_errors() {
            let fixture = create_game(GameId::TES5SE);
            fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
            fs::write(fixture.game.masterlist_path(), "Not a valid metadata file").unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            let messages = fixture.game.messages("en", false).unwrap();

            assert_eq!(2, messages.len());
            assert_eq!(MessageSource::ParsingMetadataFailed, messages[0].source);
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[1].source);

            fs::rename(fixture.game.masterlist_path(), fixture.game.userlist_path()).unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            let messages = fixture.game.messages("en", false).unwrap();

            assert_eq!(2, messages.len());
            assert_eq!(MessageSource::ParsingMetadataFailed, messages[0].source);
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[1].source);
        }
    }

    mod recover_groups {
        use super::*;

        fn recovered_group_message(name: &str) -> SourcedMessage {
            SourcedMessage::from_formatted_text(
                MessageType::Warn,
                MessageSource::RecoveredGroup,
                format!(
                    "The group \"{name}\" has been removed from the masterlist but was referenced by user metadata. It has been renamed to \"{name} (Recovered)\" and reintroduced as a user group."
                ),
            )
        }

        #[expect(clippy::too_many_lines)]
        #[test]
        fn should_recover_removed_masterlist_groups_as_user_metadata() {
            let fixture = create_game(GameId::TES5SE);
            fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
            fixture.copy_plugin(BLANK_ESP);

            fixture.game.load_all_installed_plugins(true).unwrap();

            #[rustfmt::skip]
            fs::write(
                fixture.game.masterlist_path(),
                concat!(
                    "groups:\n",
                    "- name: A\n", // Unreferenced
                    "- name: B\n", // Referenced by plugin
                    "- name: C\n", // Extended in user metadata, and referenced
                                   // in masterlist and user 'after' metadata
                    "- name: D\n", // Unreferenced, but references groups also
                                   // referenced by user 'after' metadata
                    "  after: [B, C, default]\n",
                    "- name: E\n", // Extended in user metadata
                    "  after: [default]\n",
                    "- name: F\n", // Referenced by user 'after' metadata
                    "- name: H\n", // Referenced by masterlist 'after' metadata
                    "- name: I\n", // Referenced by masterlist 'after' metadata
                    "- name: J\n", // Referenced by user 'after' metadata
                    "  after: [H, I]\n",
                ),
            )
            .unwrap();

            fs::write(
                fixture.game.userlist_path(),
                concat!(
                    "groups:\n",
                    "- name: C\n",
                    "- name: E\n",
                    "  after: [C]\n",
                    "- name: G\n",
                    "  after: [F]\n",
                    "- name: K\n",
                    "  after: [J]\n",
                    "plugins:\n",
                    "- name: Blank.esp\n",
                    "  group: B\n",
                ),
            )
            .unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            let old_groups = fixture.game.masterlist_groups();

            fs::write(fixture.game.masterlist_path(), "groups: []\n").unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            let new_groups = fixture.game.masterlist_groups();

            fixture
                .game
                .recover_groups(&old_groups, &new_groups)
                .unwrap();

            let expected_masterlist_groups = vec![Group::new("default".to_owned())];
            let expected_user_groups = vec![
                Group::new("default".to_owned()),
                Group::new("C".to_owned()),
                Group::new("E".to_owned())
                    .with_after_groups(vec!["default".to_owned(), "C".to_owned()]),
                Group::new("G".to_owned()).with_after_groups(vec!["F (Recovered)".to_owned()]),
                Group::new("K".to_owned()).with_after_groups(vec!["J (Recovered)".to_owned()]),
                Group::new("B (Recovered)".to_owned()),
                Group::new("D (Recovered)".to_owned()).with_after_groups(vec![
                    "B (Recovered)".to_owned(),
                    "C".to_owned(),
                    "default".to_owned(),
                ]),
                Group::new("F (Recovered)".to_owned()),
                Group::new("H (Recovered)".to_owned()),
                Group::new("I (Recovered)".to_owned()),
                Group::new("J (Recovered)".to_owned()).with_after_groups(vec![
                    "H (Recovered)".to_owned(),
                    "I (Recovered)".to_owned(),
                ]),
            ];

            assert_eq!(expected_masterlist_groups, fixture.game.masterlist_groups());
            assert_eq!(expected_user_groups, fixture.game.user_groups());
            assert_eq!(
                None,
                fixture.game.masterlist_metadata(BLANK_ESP, false).unwrap()
            );
            assert_eq!(
                Some("B (Recovered)"),
                fixture
                    .game
                    .user_metadata(BLANK_ESP, false)
                    .unwrap()
                    .unwrap()
                    .group()
            );

            assert_eq!(
                vec![
                    recovered_group_message("B"),
                    recovered_group_message("D"),
                    recovered_group_message("F"),
                    recovered_group_message("H"),
                    recovered_group_message("I"),
                    recovered_group_message("J"),
                    SourcedMessage::from_plain_text(
                        MessageType::Warn,
                        MessageSource::UnsortedLoadOrderCheck,
                        "You have not sorted your load order this session."
                    ),
                ],
                fixture.game.messages("en", false).unwrap()
            );
        }

        #[test]
        fn should_remove_recovered_group_messages_that_name_groups_that_do_not_exist() {
            let mut fixture = create_game(GameId::TES5SE);
            fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
            fixture.copy_plugin(BLANK_ESP);

            fixture.game.load_all_installed_plugins(true).unwrap();

            fs::write(
                fixture.game.masterlist_path(),
                "groups: [{name: A},{name: B}]",
            )
            .unwrap();

            fs::write(
                fixture.game.userlist_path(),
                "groups: [{name: C, after: [A]},{name: D, after: [B]}]",
            )
            .unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            let old_groups = fixture.game.masterlist_groups();

            fs::write(fixture.game.masterlist_path(), "groups: []\n").unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            let new_groups = fixture.game.masterlist_groups();

            fixture
                .game
                .recover_groups(&old_groups, &new_groups)
                .unwrap();

            let expected_user_groups = vec![
                Group::new("default".to_owned()),
                Group::new("C".to_owned()).with_after_groups(vec!["A (Recovered)".to_owned()]),
                Group::new("D".to_owned()).with_after_groups(vec!["B (Recovered)".to_owned()]),
                Group::new("A (Recovered)".to_owned()),
                Group::new("B (Recovered)".to_owned()),
            ];
            assert_eq!(expected_user_groups, fixture.game.user_groups());

            assert_eq!(
                vec![
                    recovered_group_message("A"),
                    recovered_group_message("B"),
                    SourcedMessage::from_plain_text(
                        MessageType::Warn,
                        MessageSource::UnsortedLoadOrderCheck,
                        "You have not sorted your load order this session."
                    ),
                ],
                fixture.game.messages("en", false).unwrap()
            );

            fixture.game.set_user_groups(vec![
                Group::new("default".to_owned()),
                Group::new("C".to_owned()).with_after_groups(vec!["A (Recovered)".to_owned()]),
                Group::new("D".to_owned()).with_after_groups(vec!["B".to_owned()]),
                Group::new("A (Recovered)".to_owned()),
                Group::new("B".to_owned()),
            ]);

            fixture
                .game
                .recover_groups(&old_groups, &new_groups)
                .unwrap();

            assert_eq!(
                vec![
                    recovered_group_message("A"),
                    SourcedMessage::from_plain_text(
                        MessageType::Warn,
                        MessageSource::UnsortedLoadOrderCheck,
                        "You have not sorted your load order this session."
                    ),
                ],
                fixture.game.messages("en", false).unwrap()
            );
        }

        #[test]
        fn cannot_migrate_metadata_for_non_loaded_plugins() {
            let fixture = create_game(GameId::TES5SE);
            fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
            fs::write(fixture.game.masterlist_path(), "groups:\n  - name: A\n").unwrap();
            fs::write(
                fixture.game.userlist_path(),
                "plugins:\n  - name: Blank.esp\n    group: A\n",
            )
            .unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            let old_groups = fixture.game.masterlist_groups();

            fs::write(fixture.game.masterlist_path(), "groups: []\n").unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            let new_groups = fixture.game.masterlist_groups();

            fixture
                .game
                .recover_groups(&old_groups, &new_groups)
                .unwrap();

            let expected_groups = vec![Group::new("default".to_owned())];

            assert_eq!(expected_groups, fixture.game.masterlist_groups());
            assert_eq!(expected_groups, fixture.game.user_groups());
            assert_eq!(
                None,
                fixture.game.masterlist_metadata(BLANK_ESP, false).unwrap()
            );
            assert_eq!(
                Some("A"),
                fixture
                    .game
                    .user_metadata(BLANK_ESP, false)
                    .unwrap()
                    .unwrap()
                    .group()
            );
        }
    }

    mod check_for_recovered_groups {
        use super::*;

        #[test]
        fn should_not_add_a_message_if_no_recovered_groups_exist() {
            let fixture = create_game(GameId::TES5SE);

            fixture.game.check_for_recovered_groups();

            let messages = fixture.game.messages("en", false).unwrap();
            assert_eq!(1, messages.len());
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[0].source);
        }

        #[test]
        fn should_add_a_message_if_a_recovered_group_exists() {
            let mut fixture = create_game(GameId::TES5SE);
            fixture
                .game
                .set_user_groups(vec![Group::new("A (Recovered)".to_owned())]);

            fixture.game.check_for_recovered_groups();

            let messages = fixture.game.messages("en", false).unwrap();
            assert_eq!(2, messages.len());
            assert_eq!(SourcedMessage::from_formatted_text(
                        MessageType::Warn,
                        MessageSource::RecoveredGroupDetected,
                        "One or more groups with names that end with \" (Recovered)\" were found in your group assignments. Please check your setup, and either reassign affected plugins to masterlist groups, or rename the user groups to not include the \"(Recovered)\" suffix in their names.".to_owned()
                    ), messages[0]);
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[1].source);
        }

        #[test]
        fn should_replace_an_existing_recovered_group_detected_message() {
            let mut fixture = create_game(GameId::TES5SE);
            fixture
                .game
                .set_user_groups(vec![Group::new("A (Recovered)".to_owned())]);

            fixture.game.check_for_recovered_groups();
            fixture.game.check_for_recovered_groups();

            let messages = fixture.game.messages("en", false).unwrap();
            assert_eq!(2, messages.len());
            assert_eq!(SourcedMessage::from_formatted_text(
                        MessageType::Warn,
                        MessageSource::RecoveredGroupDetected,
                        "One or more groups with names that end with \" (Recovered)\" were found in your group assignments. Please check your setup, and either reassign affected plugins to masterlist groups, or rename the user groups to not include the \"(Recovered)\" suffix in their names.".to_owned()
                    ), messages[0]);
            assert_eq!(MessageSource::UnsortedLoadOrderCheck, messages[1].source);
        }
    }

    #[test]
    fn groups_should_include_masterlist_and_user_groups() {
        let fixture = create_game(GameId::TES5SE);
        fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
        fixture.copy_plugin(BLANK_ESP);

        fixture.game.load_all_installed_plugins(true).unwrap();

        fs::write(
            fixture.game.masterlist_path(),
            "groups: [{name: A},{name: B}]",
        )
        .unwrap();

        fs::write(
            fixture.game.userlist_path(),
            "groups: [{name: C},{name: D}]",
        )
        .unwrap();

        fixture.game.load_metadata(Path::new("")).unwrap();

        let expected = vec![
            Group::new("default".to_owned()),
            Group::new("A".to_owned()),
            Group::new("B".to_owned()),
            Group::new("C".to_owned()),
            Group::new("D".to_owned()),
        ];

        assert_eq!(expected, fixture.game.groups());
    }

    mod non_user_metadata {
        use super::*;

        fn set_plugin_description(plugin_path: &Path, description: &str) {
            let mut content = std::fs::read(plugin_path).unwrap();

            let header_data_len_range = 4..8;
            let header_data_len =
                u32::from_le_bytes(*content[header_data_len_range.clone()].as_array().unwrap());

            #[expect(clippy::expect_used)]
            let snam_offset = content
                .windows(4)
                .position(|w| w == b"SNAM")
                .expect("SNAM field in plugin header record");

            let snam_len_range = snam_offset + 4..snam_offset + 6;

            let description_len =
                u16::from_le_bytes(*content[snam_len_range.clone()].as_array().unwrap());
            let snam_value_range =
                snam_len_range.end..snam_len_range.end + usize::from(description_len);

            let description = std::ffi::CString::new(description).unwrap();
            let len_with_nul = u16::try_from(description.count_bytes() + 1).unwrap();

            content.splice(snam_len_range, len_with_nul.to_le_bytes());
            content.splice(
                snam_value_range,
                description.as_bytes_with_nul().iter().copied(),
            );
            content.splice(
                header_data_len_range,
                (header_data_len + u32::from(len_with_nul) - u32::from(description_len))
                    .to_le_bytes(),
            );

            std::fs::write(plugin_path, content).unwrap();
        }

        #[test]
        fn should_return_masterlist_metadata_if_plugin_has_no_bash_tags() {
            let fixture = create_game(GameId::TES5SE);
            fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
            fixture.copy_plugin(BLANK_ESP);

            fs::write(
                fixture.game.masterlist_path(),
                "plugins:\n  - name: Blank.esp\n    tag: [A, {name: B, condition: 'file(\"Blank.esm\")'}]\n    group: C\n",
            )
            .unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            fixture.game.load_all_installed_plugins(true).unwrap();

            let plugin = fixture.game.plugin(BLANK_ESP).unwrap();

            let metadata = fixture.game.non_user_metadata(&plugin).unwrap().unwrap();

            assert_eq!(
                vec![Tag::new("A".to_owned(), TagSuggestion::Addition)],
                metadata.tags()
            );
            assert_eq!("C", metadata.group().unwrap());
        }

        #[test]
        fn should_merge_masterlist_metadata_with_plugin_bash_tags() {
            let fixture = create_game(GameId::TES5SE);
            fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
            let plugin_path = fixture.copy_plugin(BLANK_ESP);

            set_plugin_description(&plugin_path, "{{BASH:Relev}}");

            fs::write(
                fixture.game.masterlist_path(),
                "plugins:\n  - name: Blank.esp\n    tag: [A, {name: B, condition: 'file(\"Blank.esm\")'}]\n    group: C\n",
            )
            .unwrap();

            fixture.game.load_metadata(Path::new("")).unwrap();

            fixture.game.load_all_installed_plugins(true).unwrap();

            let plugin = fixture.game.plugin(BLANK_ESP).unwrap();

            let metadata = fixture.game.non_user_metadata(&plugin).unwrap().unwrap();

            assert_eq!(
                vec![
                    Tag::new("A".to_owned(), TagSuggestion::Addition),
                    Tag::new("Relev".to_owned(), TagSuggestion::Addition)
                ],
                metadata.tags()
            );
            assert_eq!("C", metadata.group().unwrap());
        }

        #[test]
        fn should_return_plugin_bash_tags_if_plugin_has_no_masterlist_metadata() {
            let fixture = create_game(GameId::TES5SE);
            fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
            let plugin_path = fixture.copy_plugin(BLANK_ESP);

            set_plugin_description(&plugin_path, "{{BASH:Relev}}");

            fixture.game.load_all_installed_plugins(true).unwrap();

            let plugin = fixture.game.plugin(BLANK_ESP).unwrap();

            let metadata = fixture.game.non_user_metadata(&plugin).unwrap().unwrap();

            assert_eq!(
                vec![Tag::new("Relev".to_owned(), TagSuggestion::Addition)],
                metadata.tags()
            );
            assert_eq!(None, metadata.group());
        }
    }

    #[test]
    fn file_exists_should_return_true_for_non_loaded_plugins_that_exist() {
        let fixture = create_game(GameId::TES5SE);
        fixture.copy_plugin(BLANK_ESM);

        assert!(fixture.game.file_exists(BLANK_ESM));
        assert!(!fixture.game.file_exists("Missing.esp"));
    }

    #[test]
    fn is_plugin_active_should_return_true_for_plugins_that_are_active_in_loaded_state() {
        let fixture = create_game(GameId::TES5SE);

        fixture.write_load_order(&[(BLANK_ESM, true), (BLANK_ESP, true)]);
        fixture.copy_plugin(BLANK_ESM);

        assert!(!fixture.game.is_plugin_active(BLANK_ESM));
        assert!(!fixture.game.is_plugin_active(BLANK_ESP));
        assert!(!fixture.game.is_plugin_active(BLANK_DIFFERENT_ESM));

        let mut inner = fixture.game.inner.write().unwrap();
        fixture.game.load_current_load_order_state(&mut inner);
        drop(inner);

        assert!(fixture.game.is_plugin_active(BLANK_ESM));
        assert!(!fixture.game.is_plugin_active(BLANK_ESP));
        assert!(!fixture.game.is_plugin_active(BLANK_DIFFERENT_ESM));
    }

    #[test]
    fn is_group_defined_should_return_true_if_group_is_in_loaded_metadata() {
        let fixture = create_game(GameId::TES5SE);

        fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
        fs::write(fixture.game.masterlist_path(), "groups:\n  - name: A\n").unwrap();
        fs::write(fixture.game.userlist_path(), "groups:\n  - name: B\n").unwrap();

        fixture.game.load_metadata(Path::new("")).unwrap();

        assert!(fixture.game.is_group_defined("A"));
        assert!(fixture.game.is_group_defined("B"));
        assert!(!fixture.game.is_group_defined("C"));
    }

    #[test]
    fn check_install_validity_should_add_messages_to_invalid_plugins() {
        let fixture = create_game(GameId::TES5SE);
        fixture.copy_plugin(BLANK_ESM);

        fixture.game.load_all_installed_plugins(true).unwrap();

        let plugin = fixture.game.plugin(BLANK_ESM).unwrap();

        let validity_messages = fixture
            .game
            .check_install_validity(&plugin, &PluginMetadata::new(plugin.name()).unwrap(), "en")
            .unwrap();

        assert_eq!(1, validity_messages.len());
        assert_eq!(
            MessageSource::InvalidHeaderVersion,
            validity_messages[0].source
        );
    }

    #[test]
    fn evaluate_constraint_should_return_the_result_of_the_given_condition() {
        let fixture = create_game(GameId::TES5SE);
        fixture.copy_plugin(BLANK_ESM);

        assert!(
            fixture
                .game
                .evaluate_constraint("file(\"Blank.esm\")")
                .unwrap()
        );
        assert!(
            !fixture
                .game
                .evaluate_constraint("file(\"Missing.esp\")")
                .unwrap()
        );
    }

    #[test]
    fn metadata_accessors_should_read_and_write_database_user_metadata() {
        let mut fixture = create_game(GameId::TES5SE);

        fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
        fs::write(fixture.game.userlist_path(), "bash_tags: [Relev]\n").unwrap();

        fixture.game.load_metadata(Path::new("")).unwrap();

        let mut user_metadata = PluginMetadata::new(BLANK_ESM).unwrap();

        let tags = vec![Tag::new("Delev".to_owned(), TagSuggestion::Addition)];
        user_metadata.set_tags(tags.clone());

        fixture.game.add_user_metadata(user_metadata);

        assert_eq!(vec!["Relev".to_owned()], fixture.game.known_bash_tags());

        assert_eq!(
            tags,
            fixture
                .game
                .user_metadata(BLANK_ESM, false)
                .unwrap()
                .unwrap()
                .tags()
        );

        fixture.game.save_user_metadata().unwrap();

        assert_eq!(
            "bash_tags:\n  - Relev\n\nplugins:\n  - name: 'Blank.esm'\n    tag: [ Delev ]\n",
            fs::read_to_string(fixture.game.userlist_path()).unwrap()
        );

        fixture.game.clear_user_metadata(BLANK_ESM);

        assert_eq!(None, fixture.game.user_metadata(BLANK_ESM, false).unwrap());

        fixture
            .game
            .set_user_groups(vec![Group::new("A".to_owned())]);

        assert_eq!(
            vec![Group::new("default".to_owned()), Group::new("A".to_owned())],
            fixture.game.user_groups()
        );

        fixture.game.clear_all_user_metadata();

        assert_eq_empty_slice!(Group, fixture.game.user_groups());
    }

    #[test]
    fn load_order_text_table_should_format_active_light_and_inactive_plugins() {
        const BLANK_ESL: &str = "Blank.esl";

        let fixture = create_game(GameId::TES5SE);

        fixture.copy_plugin(BLANK_ESL);
        fixture.copy_plugin(BLANK_ESM);
        fixture.copy_plugin(BLANK_DIFFERENT_ESM);
        fixture.write_load_order(&[
            (BLANK_ESL, true),
            (BLANK_ESM, true),
            (BLANK_DIFFERENT_ESM, false),
        ]);

        fixture.game.load_all_installed_plugins(true).unwrap();

        assert_eq!(
            "254 FE   0 Blank.esl\r\n  0  0     Blank.esm\r\n           Blank - Different.esm\r\n",
            fixture
                .game
                .load_order_as_text_table(&[BLANK_ESL, BLANK_ESM, BLANK_DIFFERENT_ESM])
        );
    }

    #[test]
    fn named_load_order_backup_should_store_the_current_order() {
        let fixture = create_game(GameId::TES5SE);

        fixture.copy_plugin(BLANK_ESM);
        fixture.write_load_order(&[(BLANK_ESM, true)]);
        fixture.game.load_all_installed_plugins(true).unwrap();

        fixture.game.create_load_order_backup("manual").unwrap();

        let backups = fixture.game.find_load_order_backups().unwrap();

        assert_eq!(1, backups.len());
        assert_eq!("manual", backups[0].name);
        assert_eq!(vec![BLANK_ESM], backups[0].load_order);
    }

    #[parameterized_test(ALL_GAME_IDS)]
    fn supports_medium_plugins_should_only_be_true_for_starfield(game_id: GameId) {
        let fixture = create_game(game_id);

        assert_eq!(
            game_id == GameId::Starfield,
            fixture.game.supports_medium_plugins()
        );
    }

    #[test]
    fn metadata_as_bbcode_yaml_should_return_plugin_metadata() {
        let fixture = create_game(GameId::TES5SE);

        fs::create_dir_all(fixture.game.loot_game_path()).unwrap();
        fs::write(
            fixture.game.masterlist_path(),
            "plugins:\n  - name: Blank.esp\n    group: A\n",
        )
        .unwrap();

        fixture.game.load_metadata(Path::new("")).unwrap();

        let yaml = fixture.game.metadata_as_bbcode_yaml(BLANK_ESP).unwrap();

        assert_eq!(
            "[spoiler][code]\nname: 'Blank.esp'\ngroup: 'A'\n[/code][/spoiler]",
            yaml
        );
    }
}

mod load_creation_club_plugins {
    use super::*;

    #[test]
    fn creation_club_plugins_should_clear_when_the_ccc_file_is_missing() {
        let temp = tempfile::tempdir().unwrap();
        let ccc_path = temp.path().join("Skyrim.ccc");
        fs::write(&ccc_path, "ccPlugin.esp\n").unwrap();

        let loaded = load_creation_club_plugins(GameId::TES5SE, temp.path()).unwrap();

        assert!(loaded.contains(&UniCase::new("ccPlugin.esp".to_owned())));

        fs::remove_file(ccc_path).unwrap();

        let loaded = load_creation_club_plugins(GameId::TES5SE, temp.path()).unwrap();

        assert!(loaded.is_empty());
    }

    #[test]
    fn creation_club_plugins_should_trim_crlf_line_endings() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("Skyrim.ccc"), "ccPlugin.esp\r\n").unwrap();

        let loaded = load_creation_club_plugins(GameId::TES5SE, temp.path()).unwrap();

        assert!(loaded.contains(&UniCase::new("ccPlugin.esp".to_owned())));
    }
}

#[test]
fn plugin_extension_filter_should_handle_supported_extensions_case_insensitively() {
    for extension in ["esp", "ESM", "EsL"] {
        assert!(has_plugin_file_extension(
            GameId::TES5SE,
            &format!("plugin.{extension}")
        ));
    }

    for extension in ["omwaddon", "OMWGAME", "omwscripts"] {
        assert!(has_plugin_file_extension(
            GameId::OpenMW,
            &format!("plugin.{extension}")
        ));
        assert!(!has_plugin_file_extension(
            GameId::TES5SE,
            &format!("plugin.{extension}")
        ));
    }

    assert!(!has_plugin_file_extension(GameId::TES5SE, "plugin"));
    assert!(!has_plugin_file_extension(GameId::TES5SE, "plugin.txt"));
}

#[test]
fn removed_plugin_message_creation_should_handle_empty_and_multiple_inputs() {
    assert_eq_empty_slice!(
        SourcedMessage,
        create_messages_for_removed_plugins::<&str>(&[]).unwrap()
    );

    let messages = create_messages_for_removed_plugins(&["first.esp", "second.esm"]).unwrap();

    assert_eq!(
        vec![
            SourcedMessage::from_plain_text(
                MessageType::Warn,
                MessageSource::RemovedPluginsCheck,
                "LOOT has detected that \"first.esp\" is invalid and is now ignoring it."
            ),
            SourcedMessage::from_plain_text(
                MessageType::Warn,
                MessageSource::RemovedPluginsCheck,
                "LOOT has detected that \"second.esm\" is invalid and is now ignoring it."
            ),
        ],
        messages
    );
}
