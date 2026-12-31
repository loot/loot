use std::{collections::HashSet, path::Path};

use libloot::metadata::{Tag, TagSuggestion};

use crate::Error;

pub(crate) fn read_bash_tags_file(data_path: &Path, plugin_name: &str) -> Result<Vec<Tag>, Error> {
    let file_path = data_path
        .join("BashTags")
        .join(plugin_name)
        .with_extension("txt");

    if !file_path.exists() {
        return Ok(Vec::new());
    }

    let content = std::fs::read_to_string(file_path)?;

    let tags: Vec<_> = content
        .lines()
        .flat_map(|l| l.split_once('#').map_or(l, |(s, _)| s).split(','))
        .map(str::trim_ascii)
        .filter(|t| !t.is_empty())
        .map(|t| {
            let (name, suggestion) = t
                .strip_prefix('-')
                .map_or((t, TagSuggestion::Addition), |name| {
                    (name, TagSuggestion::Removal)
                });

            Tag::new(name.to_owned(), suggestion)
        })
        .collect();

    Ok(tags)
}

pub(crate) fn get_tag_conflicts(tags1: &[Tag], tags2: &[Tag]) -> Vec<String> {
    let additions1: HashSet<_> = tags1
        .iter()
        .filter(|t| t.is_addition())
        .map(Tag::name)
        .collect();
    let additions2: HashSet<_> = tags2
        .iter()
        .filter(|t| t.is_addition())
        .map(Tag::name)
        .collect();
    let removals1: HashSet<_> = tags1
        .iter()
        .filter(|t| !t.is_addition())
        .map(Tag::name)
        .collect();
    let removals2: HashSet<_> = tags2
        .iter()
        .filter(|t| !t.is_addition())
        .map(Tag::name)
        .collect();

    let mut conflicts: Vec<String> = additions1
        .intersection(&removals2)
        .map(|t| (*t).to_owned())
        .collect();
    conflicts.extend(additions2.intersection(&removals1).map(|t| (*t).to_owned()));

    conflicts.sort();
    conflicts
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    mod read_bash_tags_file {
        use crate::tests::assert_eq_empty_slice;

        use super::*;

        #[test]
        fn should_correctly_read_the_example_file_content() {
            let data_path = tempdir().unwrap();
            let bash_tags_path = data_path.path().join("BashTags");

            std::fs::create_dir_all(&bash_tags_path).unwrap();
            std::fs::write(
                bash_tags_path.join("Blank.txt"),
                "
# Everything after a '#' is a comment
# Every line that is not a comment
# or empty will add or remove tags
# from the plugin

Delev, Relev # This line will add two
             # new tags to the plugin...

-C.Water     # ...while this line removes
             # a tag from the plugin

# Addition and removal can also be
# done in one line:
C.Location, -C.LockList

# The result of this file would be:
# Added: C.Location, Delev, Relev
# Removed: C.LockList, C.Water",
            )
            .unwrap();

            let tags = read_bash_tags_file(data_path.path(), "Blank.esp").unwrap();
            let expected_tags = vec![
                Tag::new("Delev".into(), TagSuggestion::Addition),
                Tag::new("Relev".into(), TagSuggestion::Addition),
                Tag::new("C.Water".into(), TagSuggestion::Removal),
                Tag::new("C.Location".into(), TagSuggestion::Addition),
                Tag::new("C.LockList".into(), TagSuggestion::Removal),
            ];

            assert_eq!(expected_tags, tags);
        }

        #[test]
        fn should_return_an_empty_vector_if_the_path_does_not_exist() {
            let data_path = tempdir().unwrap();

            assert_eq_empty_slice!(
                Tag,
                read_bash_tags_file(data_path.path(), "Blank.esp").unwrap()
            );
        }

        #[test]
        fn should_read_from_a_plugin_file() {
            let tempdir = tempdir().unwrap();
            let bash_tags_path = tempdir.path().join("BashTags");

            std::fs::create_dir_all(&bash_tags_path).unwrap();
            std::fs::write(
                bash_tags_path.join("Blank.txt"),
                "C.Location, Delev, -Relev",
            )
            .unwrap();

            let tags = read_bash_tags_file(tempdir.path(), "Blank.esp").unwrap();
            let expected_tags = vec![
                Tag::new("C.Location".into(), TagSuggestion::Addition),
                Tag::new("Delev".into(), TagSuggestion::Addition),
                Tag::new("Relev".into(), TagSuggestion::Removal),
            ];

            assert_eq!(expected_tags, tags);
        }
    }

    #[test]
    fn get_tag_conflicts_should_return_tags_added_by_one_source_and_removed_by_the_other() {
        let tags1 = vec![
            Tag::new("A".into(), TagSuggestion::Removal),
            Tag::new("B".into(), TagSuggestion::Addition),
            Tag::new("C".into(), TagSuggestion::Removal),
            Tag::new("D".into(), TagSuggestion::Addition),
        ];
        let tags2 = vec![
            Tag::new("A".into(), TagSuggestion::Addition),
            Tag::new("B".into(), TagSuggestion::Removal),
            Tag::new("C".into(), TagSuggestion::Removal),
        ];

        let conflicts = get_tag_conflicts(&tags1, &tags2);
        let expected_conflicts = vec!["A".to_owned(), "B".to_owned()];

        assert_eq!(expected_conflicts, conflicts);
    }
}
