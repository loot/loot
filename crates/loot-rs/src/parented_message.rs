use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::Error;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParentedMessage {
    // A value of None indicates that the parent is the general messages list.
    #[serde(rename = "pluginName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_name: Option<String>,
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct ParentedMessages {
    messages: Vec<ParentedMessage>,
}

pub fn read_recorded_messages(file_path: &Path) -> Result<Vec<ParentedMessage>, Error> {
    if !file_path.exists() {
        return Ok(Vec::new());
    }

    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let value: ParentedMessages = serde_json::from_reader(reader)?;

    Ok(value.messages)
}

pub fn record_messages(file_path: &Path, messages: &[ParentedMessage]) -> Result<(), Error> {
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let json = json!({
        "messages": messages
    });

    std::fs::write(file_path, json.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tempfile::tempdir;

    use super::*;

    mod read_recorded_messages {
        use crate::tests::assert_eq_empty_slice;

        use super::*;

        #[test]
        fn should_read_parented_messages_from_json_file() {
            let tempdir = tempdir().unwrap();
            let file_path = tempdir.path().join("messages.json");

            let json = json!({
                "messages": [
                    { "text": "general message" },
                    { "pluginName": "plugin name", "text": "plugin message" },
                ],
            });

            std::fs::write(&file_path, json.to_string()).unwrap();

            let expected = vec![
                ParentedMessage {
                    plugin_name: None,
                    text: "general message".to_owned(),
                },
                ParentedMessage {
                    plugin_name: Some("plugin name".to_owned()),
                    text: "plugin message".to_owned(),
                },
            ];

            assert_eq!(expected, read_recorded_messages(&file_path).unwrap());
        }

        #[test]
        fn should_return_empty_vec_if_json_file_does_not_exist() {
            let tempdir = tempdir().unwrap();
            let file_path = tempdir.path().join("messages.json");

            assert_eq_empty_slice!(ParentedMessage, read_recorded_messages(&file_path).unwrap());
        }
    }

    #[test]
    fn record_messages_should_write_given_messages_to_a_json_file() {
        let tempdir = tempdir().unwrap();
        let file_path = tempdir.path().join("messages.json");

        let messages = vec![
            ParentedMessage {
                plugin_name: None,
                text: "general message".to_owned(),
            },
            ParentedMessage {
                plugin_name: Some("plugin name".to_owned()),
                text: "plugin message".to_owned(),
            },
        ];

        record_messages(&file_path, &messages).unwrap();

        let written = std::fs::read_to_string(&file_path).unwrap();

        assert_eq!(
            "{\"messages\":[{\"text\":\"general message\"},{\"pluginName\":\"plugin name\",\"text\":\"plugin message\"}]}",
            written
        );
    }
}
