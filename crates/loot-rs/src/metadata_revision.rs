use std::path::{Path, PathBuf};

use jiff::ZonedDateTime;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use crate::{Error, translate};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct MetadataRevision {
    #[serde(rename = "blob_sha1")]
    pub id: String,
    #[serde(rename = "update_timestamp")]
    pub date: String,
}

impl MetadataRevision {
    fn read(path: &Path) -> Result<Self, Error> {
        let content = std::fs::read(path)?;

        let metadata_revision: MetadataRevision = toml::from_slice(&content)?;

        Ok(metadata_revision)
    }

    pub fn read_for_display(path: &Path) -> Result<Self, Error> {
        const SHORT_HASH_LENGTH: usize = 7;

        let hash = calculate_git_blob_hash_of_file(path)?;

        let metadata_path = get_file_metadata_path(path);

        let mut metadata_revision = Self::read(&metadata_path)
            .map_err(|e| format!("{} could not be read: {}", metadata_path.display(), e))?;

        if hash == metadata_revision.id {
            metadata_revision.id.truncate(SHORT_HASH_LENGTH);
        } else {
            // TODO: Replace this fragment with the complete phrase including
            // the placeholder.
            // translators: this text is displayed if LOOT has detected that the
            //              masterlist has been modified since it was downloaded.
            let edited = translate("(edited)");

            metadata_revision.id = format!(
                "{} {}",
                hash.get(..SHORT_HASH_LENGTH).unwrap_or(&hash),
                edited
            );
            metadata_revision.date = format!("{} {}", metadata_revision.date, edited);
        }

        Ok(metadata_revision)
    }

    fn write(&self, path: &Path) -> Result<(), Error> {
        let contents = toml::to_string(self)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    pub fn write_for(&self, path: &Path) -> Result<(), Error> {
        log::info!(
            "Writing file revision info for {} with ID {} and date {}",
            path.display(),
            self.id,
            self.date
        );
        let metadata_path = get_file_metadata_path(path);

        self.write(&metadata_path)
    }
}

pub fn update_file_with_data(file_path: &Path, data: &[u8]) -> Result<bool, Error> {
    let new_hash = calculate_git_blob_hash(data);

    update_file_if_changed(new_hash, file_path, || {
        std::fs::write(file_path, data)?;
        Ok(())
    })
}

pub fn update_file(source: &Path, destination: &Path) -> Result<bool, Error> {
    log::info!(
        "Updating file at \"{}\" using file at \"{}\"",
        source.display(),
        destination.display()
    );

    if source.is_empty() {
        return Err("source path is empty".into());
    }

    let new_hash = calculate_git_blob_hash_of_file(source)?;

    update_file_if_changed(new_hash, destination, || {
        std::fs::copy(source, destination)?;
        Ok(())
    })
}

fn update_file_if_changed(
    new_hash: String,
    destination: &Path,
    updater: impl Fn() -> Result<(), Error>,
) -> Result<bool, Error> {
    let has_changed = !is_file_up_to_date(destination, &new_hash);

    if has_changed {
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }

        updater()?;

        log::debug!(
            "Updated file at {}, new blob hash is {}",
            destination.display(),
            new_hash
        );
    } else {
        log::debug!(
            "{} is already up to date with blob hash {}",
            destination.display(),
            new_hash
        );
    }

    // Update the metadata file even if the file is up to date, as the
    // update timestamp may have changed.
    let update_timestamp = ZonedDateTime::now().date().to_string();

    MetadataRevision {
        id: new_hash,
        date: update_timestamp,
    }
    .write_for(destination)?;

    Ok(has_changed)
}

fn is_file_up_to_date(file_path: &Path, expected_hash: &str) -> bool {
    if !file_path.exists() {
        return false;
    }

    calculate_git_blob_hash_of_file(file_path).map_or_else(
        |e| {
            log::error!("Error when getting file revision, assuming file is not up to date: {e}");
            false
        },
        |h| {
            log::debug!(
                "Calculated blob hash for file at {}: {}",
                file_path.display(),
                h
            );
            h == expected_hash
        },
    )
}

fn get_file_metadata_path(file_path: &Path) -> PathBuf {
    file_path.with_added_extension("metadata.toml")
}

// This calculates the same hash as `git hash-object <file>`.
// Commits that touch a blob with a hash can be found using
// `git log --raw --all --find-object=<hash>`.
// This won't be useable with those commands when they're run on a SHA-256 Git
// repository. The compatObjectFormat Git config setting is supposed to allow
// mapping between SHA-1 and SHA-256, but it doesn't seem to work and the docs
// note that it's incomplete and is not designed for end users.
fn calculate_git_blob_hash(data: &[u8]) -> String {
    use std::fmt::Write as _;

    let header = format!("blob {}\0", data.len());

    let mut hasher = Sha1::new();
    hasher.update(header.as_bytes());
    hasher.update(data);

    let hash = hasher.finalize();
    let mut string = String::with_capacity(hash.len() * 2);
    for byte in hash {
        #[expect(clippy::expect_used)]
        write!(string, "{byte:02x}").expect("writing a hex byte to a string should be infallible");
    }

    string
}

fn calculate_git_blob_hash_of_file(file_path: &Path) -> Result<String, Error> {
    if !file_path.exists() {
        return Err(format!("{} does not exist", file_path.display()).into());
    }

    if !file_path.is_file() {
        return Err(format!("{} is not a regular file", file_path.display()).into());
    }

    let content = std::fs::read(file_path)?;

    let mut bytes = content.into_iter().peekable();

    let normalised: Vec<u8> = std::iter::from_fn(|| {
        let byte = bytes.next()?;

        if byte == b'\r' && bytes.next_if_eq(&b'\n').is_some() {
            Some(b'\n')
        } else {
            Some(byte)
        }
    })
    .collect();

    Ok(calculate_git_blob_hash(&normalised))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use tempfile::tempdir;

    fn write_metadata(path: &Path, hash: &str) {
        let metadata_path = path.with_added_extension("metadata.toml");
        fs::write(
            metadata_path,
            format!("blob_sha1 = \"{hash}\"\nupdate_timestamp = \"2022-01-22\""),
        )
        .unwrap();
    }

    fn assert_updated_metadata(path: &Path, expected_hash: &str) {
        let revision = MetadataRevision::read(&path.with_added_extension("metadata.toml")).unwrap();

        assert_eq!(expected_hash, revision.id);
        assert_eq!(
            ZonedDateTime::now().date().to_string(),
            revision.date,
            "metadata should have today's date"
        );
    }

    #[test]
    fn calculate_git_blob_hash_matches_git_for_blob_data() {
        assert_eq!(
            "f0cdcd7eb1d4118095dc0fd8bf4dd448a73354c0",
            calculate_git_blob_hash(b"some text to hash")
        );
    }

    mod calculate_git_blob_hash_of_file {
        use super::*;

        #[test]
        fn matches_git() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("text.txt");

            fs::write(&path, b"First line\nSecond line\n").unwrap();

            assert_eq!(
                "7d91453217afc429984c4706e8df22aaac47c9ce",
                calculate_git_blob_hash_of_file(&path).unwrap()
            );
        }

        #[test]
        fn normalizes_crlf() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("text.txt");

            fs::write(&path, b"First line\r\nSecond line\r\n").unwrap();

            assert_eq!(
                "7d91453217afc429984c4706e8df22aaac47c9ce",
                calculate_git_blob_hash_of_file(&path).unwrap()
            );
        }
    }

    mod read_for_display {
        use super::*;

        #[test]
        fn errors_when_given_a_directory() {
            let tempdir = tempdir().unwrap();

            assert_eq!(
                format!("{} is not a regular file", tempdir.path().display()),
                MetadataRevision::read_for_display(tempdir.path())
                    .unwrap_err()
                    .to_string()
            );
        }

        #[test]
        fn errors_when_metadata_is_missing() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("masterlist.yaml");

            fs::write(&path, b"some content").unwrap();

            assert_eq!(
                format!(
                    "{} could not be read",
                    path.with_added_extension("metadata.toml").display()
                ),
                MetadataRevision::read_for_display(&path)
                    .unwrap_err()
                    .to_string()
                    .split_once(": ")
                    .unwrap()
                    .0
            );
        }

        #[test]
        fn errors_when_metadata_is_missing_hash() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("masterlist.yaml");

            fs::write(&path, b"some content").unwrap();
            fs::write(
                path.with_added_extension("metadata.toml"),
                "update_timestamp = \"2022-01-22\"",
            )
            .unwrap();

            assert_eq!(
                format!(
                    "{} could not be read: TOML parse error at line 1, column 1\n  |\n1 | update_timestamp = \"2022-01-22\"\n  | ^\nmissing field `blob_sha1`\n",
                    path.with_added_extension("metadata.toml").display()
                ),
                MetadataRevision::read_for_display(&path)
                    .unwrap_err()
                    .to_string()
            );
        }

        #[test]
        fn errors_when_metadata_is_missing_timestamp() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("masterlist.yaml");

            fs::write(&path, b"some content").unwrap();
            fs::write(
                path.with_added_extension("metadata.toml"),
                "blob_sha1 = \"686d51d2991e7359e636720c5cb04446257a42af\"",
            )
            .unwrap();

            assert_eq!(
                format!(
                    "{} could not be read: TOML parse error at line 1, column 1\n  |\n1 | blob_sha1 = \"686d51d2991e7359e636720c5cb04446257a42af\"\n  | ^\nmissing field `update_timestamp`\n",
                    path.with_added_extension("metadata.toml").display()
                ),
                MetadataRevision::read_for_display(&path)
                    .unwrap_err()
                    .to_string()
            );
        }

        #[test]
        fn returns_the_short_hash_when_the_file_is_unmodified() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("masterlist.yaml");

            fs::write(&path, b"some text to hash").unwrap();
            write_metadata(&path, "f0cdcd7eb1d4118095dc0fd8bf4dd448a73354c0");

            let revision = MetadataRevision::read_for_display(&path).unwrap();

            assert_eq!("f0cdcd7", revision.id);
            assert_eq!("2022-01-22", revision.date);
        }

        #[test]
        fn marks_the_hash_and_date_when_the_file_is_modified() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("masterlist.yaml");

            fs::write(&path, b"").unwrap();
            write_metadata(&path, "686d51d2991e7359e636720c5cb04446257a42af");

            let revision = MetadataRevision::read_for_display(&path).unwrap();

            assert_eq!("e69de29 (edited)", revision.id);
            assert_eq!("2022-01-22 (edited)", revision.date);
        }

        #[test]
        fn errors_when_the_file_is_missing() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("missing.yaml");

            assert_eq!(
                format!("{} does not exist", path.display()),
                MetadataRevision::read_for_display(&path)
                    .unwrap_err()
                    .to_string()
            );
        }
    }

    mod update_file_with_data {
        use super::*;

        #[test]
        fn replaces_content_when_hashes_differ() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("masterlist.yaml");

            fs::write(&path, b"old data").unwrap();

            let original_hash = calculate_git_blob_hash_of_file(&path).unwrap();
            let data = b"new data";
            let data_hash = calculate_git_blob_hash(data);

            let changed = update_file_with_data(&path, data).unwrap();
            let new_hash = calculate_git_blob_hash_of_file(&path).unwrap();

            assert!(changed);
            assert_ne!(original_hash, new_hash);
            assert_eq!(data_hash, new_hash);
            assert_eq!(fs::read(&path).unwrap(), data);
        }

        #[test]
        fn writes_metadata_when_hashes_differ() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("masterlist.yaml");

            fs::write(&path, b"old data").unwrap();

            let data = b"new data";
            let data_hash = calculate_git_blob_hash(data);

            let changed = update_file_with_data(&path, data).unwrap();
            let metadata_path = path.with_added_extension("metadata.toml");

            assert!(changed);
            assert!(metadata_path.exists());
            assert_updated_metadata(&path, &data_hash);
        }

        #[test]
        fn writes_metadata_when_hash_is_unchanged() {
            let tempdir = tempdir().unwrap();
            let path = tempdir.path().join("masterlist.yaml");

            let data = b"new data";
            fs::write(&path, data).unwrap();
            let data_hash = calculate_git_blob_hash(data);

            let changed = update_file_with_data(&path, data).unwrap();
            let metadata_path = path.with_added_extension("metadata.toml");

            assert!(!changed);
            assert!(metadata_path.exists());
            assert_updated_metadata(&path, &data_hash);
        }
    }

    mod update_file {
        use super::*;

        #[test]
        fn replaces_destination_when_hashes_differ() {
            let tempdir = tempdir().unwrap();
            let destination = tempdir.path().join("masterlist.yaml");
            let source = tempdir.path().join("source");

            fs::write(&destination, b"old data").unwrap();
            fs::write(&source, b"new data").unwrap();

            let original_hash = calculate_git_blob_hash_of_file(&destination).unwrap();
            let data_hash = calculate_git_blob_hash_of_file(&source).unwrap();

            let changed = update_file(&source, &destination).unwrap();
            let new_hash = calculate_git_blob_hash_of_file(&destination).unwrap();

            assert!(changed);
            assert_ne!(original_hash, new_hash);
            assert_eq!(data_hash, new_hash);
            assert_eq!(fs::read(&destination).unwrap(), b"new data");
        }

        #[test]
        fn writes_metadata_when_hashes_differ() {
            let tempdir = tempdir().unwrap();
            let destination = tempdir.path().join("masterlist.yaml");
            let source = tempdir.path().join("source");

            fs::write(&destination, b"old data").unwrap();
            fs::write(&source, b"new data").unwrap();

            let data_hash = calculate_git_blob_hash_of_file(&source).unwrap();

            let changed = update_file(&source, &destination).unwrap();
            let metadata_path = destination.with_added_extension("metadata.toml");

            assert!(changed);
            assert!(metadata_path.exists());
            assert_updated_metadata(&destination, &data_hash);
        }

        #[test]
        fn writes_metadata_when_hash_is_unchanged() {
            let tempdir = tempdir().unwrap();
            let destination = tempdir.path().join("masterlist.yaml");
            let source = tempdir.path().join("source");

            fs::write(&source, b"new data").unwrap();
            fs::copy(&source, &destination).unwrap();

            let data_hash = calculate_git_blob_hash_of_file(&source).unwrap();

            let changed = update_file(&source, &destination).unwrap();
            let metadata_path = destination.with_added_extension("metadata.toml");

            assert!(!changed);
            assert!(metadata_path.exists());
            assert_updated_metadata(&destination, &data_hash);
        }
    }
}
