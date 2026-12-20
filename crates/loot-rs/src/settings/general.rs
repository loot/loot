use std::sync::LazyLock;

use super::game::DEFAULT_MASTERLIST_BRANCH;
use crate::settings::{
    language::Language,
    metadata::{MetadataFileType, OLD_DEFAULT_BRANCHES, migrate_branch, migrate_using_regex},
};

static DEFAULT_PRELUDE_SOURCE: LazyLock<String> =
    LazyLock::new(|| prelude_source(DEFAULT_MASTERLIST_BRANCH));

#[expect(clippy::struct_excessive_bools, reason = "This isn't a state machine")]
#[derive(Clone, Debug, PartialEq)]
pub struct GeneralSettings {
    pub enable_debug_logging: bool,
    pub update_masterlist_before_sort: bool,
    pub enable_loot_update_check: bool,
    pub use_no_sorting_changes_dialog: bool,
    pub warn_on_case_sensitive_game_paths: bool,
    pub default_game: String,
    pub theme: String,
    pub language: String,
    pub prelude_source: String,
}

impl std::default::Default for GeneralSettings {
    fn default() -> Self {
        Self {
            enable_debug_logging: false,
            update_masterlist_before_sort: true,
            enable_loot_update_check: true,
            use_no_sorting_changes_dialog: true,
            warn_on_case_sensitive_game_paths: true,
            default_game: "auto".to_owned(),
            theme: "default".to_owned(),
            language: "en".to_owned(),
            prelude_source: DEFAULT_PRELUDE_SOURCE.clone(),
        }
    }
}

impl GeneralSettings {
    pub(super) fn load<S: AsRef<str>>(
        &mut self,
        table: &toml::Table,
        languages: &[Language],
        preferred_ui_languages: &[S],
    ) -> bool {
        self.enable_debug_logging = table
            .get("enableDebugLogging")
            .and_then(toml::Value::as_bool)
            .unwrap_or(self.enable_debug_logging);

        self.update_masterlist_before_sort = table
            .get("updateMasterlist")
            .and_then(toml::Value::as_bool)
            .unwrap_or(self.update_masterlist_before_sort);

        self.enable_loot_update_check = table
            .get("enableLootUpdateCheck")
            .and_then(toml::Value::as_bool)
            .unwrap_or(self.enable_loot_update_check);

        self.use_no_sorting_changes_dialog = table
            .get("useNoSortingChangesDialog")
            .and_then(toml::Value::as_bool)
            .unwrap_or(self.use_no_sorting_changes_dialog);

        self.warn_on_case_sensitive_game_paths = table
            .get("warnOnCaseSensitiveGamePaths")
            .and_then(toml::Value::as_bool)
            .unwrap_or(self.warn_on_case_sensitive_game_paths);

        if let Some(game) = table.get("game").and_then(toml::Value::as_str) {
            game.clone_into(&mut self.default_game);
        }

        if let Some(theme) = table.get("theme").and_then(toml::Value::as_str) {
            theme.clone_into(&mut self.theme);
        }

        if let Some(language) = table.get("language").and_then(toml::Value::as_str) {
            language.clone_into(&mut self.language);
        } else if let Some(preferred_language) =
            super::find_preferred_language(preferred_ui_languages, languages)
        {
            self.language = preferred_language;
        }

        let mut prelude_migration_failed = false;

        if let Some(source) = table.get("preludeSource").and_then(toml::Value::as_str) {
            self.prelude_source = migrate_prelude_source(source);
        } else {
            let url = table.get("preludeRepo").and_then(toml::Value::as_str);
            let branch = table.get("preludeBranch").and_then(toml::Value::as_str);

            if let Some(source) = migrate_prelude_repo_settings(url, branch) {
                self.prelude_source = source;
            } else if url.is_some() || branch.is_some() {
                prelude_migration_failed = true;
            }
        }

        prelude_migration_failed
    }

    pub(super) fn as_toml_table(&self) -> toml::Table {
        let mut table = toml::Table::new();
        table.insert(
            "enableDebugLogging".to_owned(),
            self.enable_debug_logging.into(),
        );
        table.insert(
            "updateMasterlist".to_owned(),
            self.update_masterlist_before_sort.into(),
        );
        table.insert(
            "enableLootUpdateCheck".to_owned(),
            self.enable_loot_update_check.into(),
        );
        table.insert(
            "useNoSortingChangesDialog".to_owned(),
            self.use_no_sorting_changes_dialog.into(),
        );
        table.insert(
            "warnOnCaseSensitiveGamePaths".to_owned(),
            self.warn_on_case_sensitive_game_paths.into(),
        );
        table.insert("game".to_owned(), self.default_game.clone().into());
        table.insert("language".to_owned(), self.language.clone().into());
        table.insert("theme".to_owned(), self.theme.clone().into());
        table.insert(
            "preludeSource".to_owned(),
            self.prelude_source.clone().into(),
        );

        table
    }
}

fn prelude_source(branch: &str) -> String {
    format!("https://raw.githubusercontent.com/loot/prelude/{branch}/prelude.yaml")
}

fn migrate_prelude_source(source: &str) -> String {
    if OLD_DEFAULT_BRANCHES
        .iter()
        .any(|b| source == prelude_source(b))
    {
        let new_source = DEFAULT_PRELUDE_SOURCE.clone();

        log::info!("Migrating prelude source from {source} to {new_source}");

        new_source
    } else {
        source.to_owned()
    }
}

fn migrate_prelude_repo_settings(url: Option<&str>, branch: Option<&str>) -> Option<String> {
    if url.is_none() && branch.is_none() {
        log::debug!("Prelude URL and branch are not configured.");
        return None;
    }

    let branch = migrate_branch(MetadataFileType::Prelude, branch);

    let Some(url) = url else {
        return Some(prelude_source(branch));
    };

    migrate_using_regex(MetadataFileType::Prelude, url, branch)
}

#[cfg(test)]
mod tests {
    use super::*;
    mod load {
        use std::str::FromStr;

        use tempfile::tempdir;
        use toml::{Table, toml};

        use super::*;

        #[test]
        fn should_migrate_prelude_source_using_official_repo_and_an_old_default_branch() {
            let table = toml! {
                preludeSource = "https://raw.githubusercontent.com/loot/prelude/v0.17/prelude.yaml"
            };

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(!failed);
            assert_eq!(
                "https://raw.githubusercontent.com/loot/prelude/v0.29/prelude.yaml",
                settings.prelude_source
            );
        }

        #[test]
        fn should_not_migrate_prelude_source_using_official_repo_and_a_non_old_default_branch() {
            let table = toml! {
                preludeSource = "https://raw.githubusercontent.com/loot/prelude/custom/prelude.yaml"
            };

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(!failed);
            assert_eq!(
                "https://raw.githubusercontent.com/loot/prelude/custom/prelude.yaml",
                settings.prelude_source
            );
        }

        #[test]
        fn should_not_migrate_prelude_source_using_non_official_repo_and_an_old_default_branch() {
            let table = toml! {
                preludeSource = "https://raw.githubusercontent.com/not-loot/prelude/v0.17/prelude.yaml"
            };

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(!failed);
            assert_eq!(
                "https://raw.githubusercontent.com/not-loot/prelude/v0.17/prelude.yaml",
                settings.prelude_source
            );
        }

        #[test]
        fn should_not_migrate_prelude_source_that_is_a_path() {
            let table = toml! {
                preludeSource = "C:\\prelude.yaml"
            };

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(!failed);
            assert_eq!("C:\\prelude.yaml", settings.prelude_source);
        }

        #[test]
        fn should_ignore_prelude_repo_and_url_if_source_is_present() {
            let table = toml! {
                preludeRepo = "https://github.com/loot/prelude.git"
                preludeBranch = "v0.17"
                preludeSource = "prelude-source"
            };

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(!failed);
            assert_eq!("prelude-source", settings.prelude_source);
        }

        #[test]
        fn should_migrate_branch_using_default_prelude_repo_if_repo_is_not_given() {
            let table = toml! {
                preludeBranch = "custom"
            };

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(!failed);
            assert_eq!(
                "https://raw.githubusercontent.com/loot/prelude/custom/prelude.yaml",
                settings.prelude_source
            );
        }

        #[test]
        fn should_migrate_branch_using_default_prelude_branch_if_branch_is_not_given() {
            let table = toml! {
                preludeRepo = "https://github.com/loot/prelude.git"
            };

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(!failed);
            assert_eq!(
                "https://raw.githubusercontent.com/loot/prelude/v0.29/prelude.yaml",
                settings.prelude_source
            );
        }

        #[test]
        fn should_migrate_repo_as_local_path_if_it_is_a_git_repo_with_a_prelude_file_and_the_given_branch_is_checked_out()
         {
            let tempdir = tempdir().unwrap();

            std::fs::create_dir_all(tempdir.path().join(".git")).unwrap();
            std::fs::write(tempdir.path().join("prelude.yaml"), "").unwrap();
            std::fs::write(
                tempdir.path().join(".git").join("HEAD"),
                "ref: refs/heads/custom",
            )
            .unwrap();

            let table = Table::from_str(&format!(
                r#"
preludeRepo = "{}"
preludeBranch = "custom"
"#,
                tempdir.path().to_string_lossy().replace('\\', "\\\\")
            ))
            .unwrap();

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(!failed);
            assert_eq!(
                tempdir.path().join("prelude.yaml").to_string_lossy(),
                settings.prelude_source
            );
        }

        #[test]
        fn should_ignore_repo_and_branch_if_repo_is_local_git_repo_but_not_a_directory_containing_a_prelude()
         {
            let tempdir = tempdir().unwrap();

            std::fs::create_dir_all(tempdir.path().join(".git")).unwrap();
            std::fs::write(
                tempdir.path().join(".git").join("HEAD"),
                "ref: refs/heads/custom",
            )
            .unwrap();

            let table = Table::from_str(&format!(
                r#"
preludeRepo = "{}"
preludeBranch = "custom"
"#,
                tempdir.path().to_string_lossy().replace('\\', "\\\\")
            ))
            .unwrap();

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(failed);
            assert_eq!(*DEFAULT_PRELUDE_SOURCE, settings.prelude_source);
        }

        #[test]
        fn should_ignore_repo_if_it_is_a_local_path_containing_a_prelude_but_not_a_git_repo() {
            let tempdir = tempdir().unwrap();

            std::fs::write(tempdir.path().join("prelude.yaml"), "").unwrap();

            let table = Table::from_str(&format!(
                r#"
preludeRepo = "{}"
preludeBranch = "custom"
"#,
                tempdir.path().to_string_lossy().replace('\\', "\\\\")
            ))
            .unwrap();

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(failed);
            assert_eq!(*DEFAULT_PRELUDE_SOURCE, settings.prelude_source);
        }

        #[test]
        fn should_migrate_repo_if_it_is_a_local_git_repo_containing_a_prelude_and_has_a_different_branch_checked_out()
         {
            let tempdir = tempdir().unwrap();

            std::fs::create_dir_all(tempdir.path().join(".git")).unwrap();
            std::fs::write(
                tempdir.path().join(".git").join("HEAD"),
                "ref: refs/heads/other",
            )
            .unwrap();
            std::fs::write(tempdir.path().join("prelude.yaml"), "").unwrap();

            let table = Table::from_str(&format!(
                r#"
preludeRepo = "{}"
preludeBranch = "custom"
"#,
                tempdir.path().to_string_lossy().replace('\\', "\\\\")
            ))
            .unwrap();

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(!failed);
            assert_eq!(
                tempdir.path().join("prelude.yaml").to_string_lossy(),
                settings.prelude_source
            );
        }

        #[test]
        fn cannot_migrate_prelude_repo_and_branch_for_non_github_repo_urls() {
            let table = toml! {
                preludeRepo = "http://example.com/loot/prelude.git"
                preludeBranch = "v0.17"
            };

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(failed);
            assert_eq!(*DEFAULT_PRELUDE_SOURCE, settings.prelude_source);
        }

        #[test]
        fn should_migrate_prelude_repo_for_any_github_repo_url() {
            let table = toml! {
                preludeRepo = "https://github.com/my-forks/my-repo.git"
                preludeBranch = "custom"
            };

            let mut settings = GeneralSettings::default();
            let failed = settings.load::<&str>(&table, &[], &[]);

            assert!(!failed);
            assert_eq!(
                "https://raw.githubusercontent.com/my-forks/my-repo/custom/prelude.yaml",
                settings.prelude_source
            );
        }
    }
}
