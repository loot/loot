use std::{io::BufRead, path::Path, sync::LazyLock};

use regex::{Regex, RegexBuilder};

use super::game::DEFAULT_MASTERLIST_BRANCH;

pub(crate) const OLD_DEFAULT_BRANCHES: [&str; 11] = [
    "master", "v0.7", "v0.8", "v0.10", "v0.13", "v0.14", "v0.15", "v0.17", "v0.18", "v0.21",
    "v0.26",
];

#[expect(clippy::expect_used)]
static GITHUB_URL_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    RegexBuilder::new(r"^https://github\.com/([^/]+)/([^/]+?)(?:\.git)?/?$")
        .case_insensitive(true)
        .build()
        .expect("GitHub repo URL regex should be valid")
});

#[derive(Clone, Copy, Debug)]
pub(crate) enum MetadataFileType {
    Masterlist,
    Prelude,
}

impl MetadataFileType {
    fn filename(self) -> &'static str {
        match self {
            MetadataFileType::Masterlist => "masterlist.yaml",
            MetadataFileType::Prelude => "prelude.yaml",
        }
    }
}

impl std::fmt::Display for MetadataFileType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MetadataFileType::Masterlist => f.write_str("masterlist"),
            MetadataFileType::Prelude => f.write_str("masterlist prelude"),
        }
    }
}

pub(crate) fn migrate_branch(metadata_type: MetadataFileType, branch: Option<&str>) -> &str {
    branch.map_or_else(
        || {
            let b = DEFAULT_MASTERLIST_BRANCH;
            log::warn!("Found {metadata_type} repository URL config property but not branch, using branch {b}.");
            b
        },
        |b| {
            if OLD_DEFAULT_BRANCHES.contains(&b) {
                log::info!(
                    "Updating {metadata_type} repository branch from {b} to {DEFAULT_MASTERLIST_BRANCH}"
                );
                DEFAULT_MASTERLIST_BRANCH
            } else {
                b
            }
        },
    )
}

pub(crate) fn migrate_using_regex(
    metadata_type: MetadataFileType,
    url: &str,
    branch: &str,
) -> Option<String> {
    if is_local_path(url, metadata_type.filename()) {
        if !is_branch_checked_out(Path::new(url), branch) {
            log::warn!(
                "The URL {url} is a local Git repository path but the configured branch {branch} is not checked out. LOOT will use the path as the {metadata_type} source, but there may be unexpected differences in the loaded metadata if the {branch} branch is not manually checked out before the next time the {metadata_type} is updated."
            );
        }

        return Some(format!(
            "{}{}{}",
            url,
            std::path::MAIN_SEPARATOR,
            metadata_type.filename()
        ));
    }

    if let Some((Some(owner), Some(repo))) =
        GITHUB_URL_REGEX.captures(url).map(|c| (c.get(1), c.get(2)))
    {
        let migrated = format!(
            "https://raw.githubusercontent.com/{}/{}/{}/{}",
            owner.as_str(),
            repo.as_str(),
            branch,
            metadata_type.filename()
        );
        log::info!(
            "Migrated {metadata_type} repository URL {url} and branch {branch} to source {migrated}."
        );
        return Some(migrated);
    }

    log::warn!(
        "Failed to migrate {metadata_type} repository URL {url} and branch {branch} as the URL does not point to a repository on GitHub."
    );

    None
}

fn is_local_path(location: &str, filename: &str) -> bool {
    if location.starts_with("http://") || location.starts_with("https://") {
        return false;
    }

    let location_path = Path::new(location);

    if !location_path.join(filename).is_file() {
        return false;
    }

    location_path.join(".git").join("HEAD").is_file()
}

// This doesn't work with Git's "reftable" format, where .git/HEAD is a
// stub that contains "ref: refs/heads/.invalid".
// <https://git-scm.com/docs/reftable>
// That's unlikely to be an issue because this is only used to migrate from
// Git repositories used by LOOT v0.17.0 and earlier, which are from 2022 and
// earlier, while reftable was introduced in 2024.
fn is_branch_checked_out(repo_path: &Path, branch: &str) -> bool {
    std::fs::File::open(repo_path.join(".git").join("HEAD"))
        .ok()
        .and_then(|f| std::io::BufReader::new(f).lines().next())
        .and_then(Result::ok)
        .is_some_and(|l| l == format!("ref: refs/heads/{branch}"))
}
