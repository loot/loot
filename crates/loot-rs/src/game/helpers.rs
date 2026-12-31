use std::collections::HashSet;
use std::path::{Path, PathBuf};

use libloot::{EdgeType, Vertex};

use crate::game::has_plugin_file_extension;
use crate::translate;

use super::GameId;

const GHOST_EXTENSION: &str = "ghost";
const DOT_GHOST_EXTENSION: &str = ".ghost";

#[must_use]
pub(super) fn describe_cycle(cycle: &[Vertex]) -> String {
    use std::fmt::Write;

    let mut text = "\n\n".to_owned();

    #[expect(
        clippy::expect_used,
        clippy::write_with_newline,
        reason = "The newline is escaped, including it makes that clearer."
    )]
    for vertex in cycle {
        if let Some(edge_type) = vertex.out_edge_type() {
            write!(
                text,
                "{}\\\n&emsp;[{}]\\\n",
                vertex.name(),
                describe_edge_type(edge_type)
            )
            .expect("writing to a string should be infallible");
        } else {
            write!(text, "{}\\\n", vertex.name())
                .expect("writing to a string should be infallible");
        }
    }

    if let Some(first) = cycle.first() {
        text += first.name();
    }

    text
}

fn describe_edge_type(edge_type: EdgeType) -> String {
    match edge_type {
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::Hardcoded => translate("Hardcoded"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::MasterFlag => translate("Master Flag"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::Master => translate("Master"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::MasterlistRequirement => translate("Masterlist Requirement"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::UserRequirement => translate("User Requirement"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::MasterlistLoadAfter => translate("Masterlist Load After"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::UserLoadAfter => translate("User Load After"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::MasterlistGroup => translate("Masterlist Group"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::UserGroup => translate("User Group"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::RecordOverlap => translate("Record Overlap"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::AssetOverlap => translate("Asset Overlap"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::TieBreak => translate("Tie Break"),
        // translators: This is the descriptive name for a type of interaction
        //              that appears within a cyclic interaction error message.
        EdgeType::BlueprintMaster => translate("Blueprint Master"),
        // translators: This is the descriptive name for an unrecognised type of
        //              interaction that appears within a cyclic interaction
        //              error message.
        _ => translate("Unknown Edge Type"),
    }
}

#[must_use]
pub(super) fn find_removed_plugin_names<'a, T1: AsRef<str>, T2: AsRef<str>>(
    plugin_names_before: &'a [T1],
    plugin_names_after: &[T2],
) -> Vec<&'a T1> {
    let after_set: HashSet<_> = plugin_names_after
        .iter()
        .map(|n| trim_suffix(n.as_ref(), DOT_GHOST_EXTENSION))
        .collect();

    plugin_names_before
        .iter()
        .filter(|n| !after_set.contains(trim_suffix(n.as_ref(), DOT_GHOST_EXTENSION)))
        .collect()
}

// TODO: str::trim_suffix was stabilised in Rust 1.100, use it once that's
// an acceptable MSRV.
fn trim_suffix<'a>(string: &'a str, suffix: &str) -> &'a str {
    string.strip_suffix(suffix).unwrap_or(string)
}

#[must_use]
pub(super) fn resolve_game_file_path(
    game_id: GameId,
    external_data_paths: &[PathBuf],
    data_path: &Path,
    filename: &str,
) -> Option<PathBuf> {
    let external_path = match game_id {
        GameId::OpenMW => {
            resolve_external_game_file_path(game_id, filename, external_data_paths.iter().rev())
        }
        GameId::TES3
        | GameId::TES4
        | GameId::Nehrim
        | GameId::TES5
        | GameId::Enderal
        | GameId::TES5SE
        | GameId::EnderalSE
        | GameId::TES5VR
        | GameId::FO3
        | GameId::FONV
        | GameId::FO4
        | GameId::FO4VR
        | GameId::Starfield
        | GameId::OblivionRemastered => {
            resolve_external_game_file_path(game_id, filename, external_data_paths.iter())
        }
    };

    if external_path.is_some() {
        external_path
    } else {
        resolve_file_path(game_id, data_path, filename)
    }
}

fn resolve_external_game_file_path<'a>(
    game_id: GameId,
    filename: &str,
    mut data_paths_iter: impl Iterator<Item = &'a PathBuf>,
) -> Option<PathBuf> {
    data_paths_iter.find_map(|p| resolve_file_path(game_id, p, filename))
}

fn resolve_file_path(game_id: GameId, parent_path: &Path, filename: &str) -> Option<PathBuf> {
    let file_path = parent_path.join(filename);

    if file_path.exists() {
        return Some(file_path);
    } else if game_id != GameId::OpenMW && has_plugin_file_extension(game_id, filename) {
        let file_path = file_path.with_added_extension(GHOST_EXTENSION);
        if file_path.exists() {
            return Some(file_path);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_removed_plugin_names_should_compare_filenames_before_and_after() {
        let removed_plugins = find_removed_plugin_names(
            &["test1.esp", "test2.esp", "test3.esp"],
            &["test1.esp", "test3.esp"],
        );

        assert_eq!(vec![&"test2.esp"], removed_plugins);
    }

    mod resolve_game_file_path {
        use array_parameterized_test::{parameterized_test, test_parameter};
        use tempfile::{TempDir, tempdir};

        use super::*;

        #[test_parameter]
        const TEST_GAME_IDS: [GameId; 2] = [GameId::TES5SE, GameId::OpenMW];
        const BLANK_ESM: &str = "Blank.esm";

        struct TestPaths {
            _temp_dir: TempDir,
            data_path: PathBuf,
            external_data_path: PathBuf,
        }

        impl TestPaths {
            fn new() -> Self {
                let temp_dir = tempdir().unwrap();
                let data_path = temp_dir.path().join("data");
                let external_data_path = temp_dir.path().join("externalData");

                std::fs::create_dir_all(&data_path).unwrap();

                Self {
                    _temp_dir: temp_dir,
                    data_path,
                    external_data_path,
                }
            }
        }

        fn touch(path: &Path) {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, []).unwrap();
        }

        #[parameterized_test(TEST_GAME_IDS)]
        fn should_return_filename_in_external_data_path_if_it_exists_there(game_id: GameId) {
            let paths = TestPaths::new();
            let file_path = paths.external_data_path.join(BLANK_ESM);
            touch(&file_path);

            let plugin_path = resolve_game_file_path(
                game_id,
                &[paths.external_data_path],
                &paths.data_path,
                BLANK_ESM,
            );

            assert_eq!(Some(file_path), plugin_path);
        }

        #[parameterized_test(TEST_GAME_IDS)]
        fn should_check_external_data_paths_in_order(game_id: GameId) {
            let paths = TestPaths::new();
            let other_data_path = paths.external_data_path.parent().unwrap().join("other");
            let file_path = paths.external_data_path.join(BLANK_ESM);
            let other_file_path = other_data_path.join(BLANK_ESM);
            touch(&file_path);
            touch(&other_file_path);

            let plugin_path = resolve_game_file_path(
                game_id,
                &[paths.external_data_path, other_data_path],
                &paths.data_path,
                BLANK_ESM,
            );

            let expected_path = if game_id == GameId::OpenMW {
                // Should check in reverse order for OpenMW.
                other_file_path
            } else {
                file_path
            };
            assert_eq!(Some(expected_path), plugin_path);
        }

        #[parameterized_test(TEST_GAME_IDS)]
        fn should_return_ghosted_plugin_in_external_data_path(game_id: GameId) {
            let paths = TestPaths::new();
            let filename = "external.esp";
            let ghosted_path = paths
                .external_data_path
                .join(format!("{filename}{DOT_GHOST_EXTENSION}"));
            touch(&ghosted_path);

            let plugin_path = resolve_game_file_path(
                game_id,
                &[paths.external_data_path],
                &paths.data_path,
                filename,
            );

            let expected_path = (game_id != GameId::OpenMW).then_some(ghosted_path);
            assert_eq!(expected_path, plugin_path);
        }

        #[parameterized_test(TEST_GAME_IDS)]
        fn should_return_filename_in_data_path_if_it_only_exists_there(game_id: GameId) {
            let paths = TestPaths::new();
            let file_path = paths.data_path.join(BLANK_ESM);
            touch(&file_path);

            let plugin_path = resolve_game_file_path(
                game_id,
                &[paths.external_data_path],
                &paths.data_path,
                BLANK_ESM,
            );

            assert_eq!(Some(file_path), plugin_path);
        }

        #[parameterized_test(TEST_GAME_IDS)]
        fn should_return_ghosted_filename_in_data_path_if_it_only_exists_there(game_id: GameId) {
            let paths = TestPaths::new();
            let ghosted_path = paths
                .data_path
                .join(format!("{BLANK_ESM}{DOT_GHOST_EXTENSION}"));
            touch(&ghosted_path);

            let plugin_path = resolve_game_file_path(
                game_id,
                &[paths.external_data_path],
                &paths.data_path,
                BLANK_ESM,
            );

            let expected_path = (game_id != GameId::OpenMW).then_some(ghosted_path);
            assert_eq!(expected_path, plugin_path);
        }

        #[parameterized_test(TEST_GAME_IDS)]
        fn should_return_none_if_file_does_not_exist_in_any_data_path(game_id: GameId) {
            let paths = TestPaths::new();

            let plugin_path = resolve_game_file_path(
                game_id,
                &[paths.external_data_path],
                &paths.data_path,
                "missing.esp",
            );

            assert_eq!(None, plugin_path);
        }
    }
}
