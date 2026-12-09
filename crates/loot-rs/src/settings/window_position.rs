#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindowPosition {
    pub top: i32,
    pub bottom: i32,
    pub left: i32,
    pub right: i32,
    pub maximised: bool,
}

impl WindowPosition {
    pub(crate) fn from_toml_table(table: &toml::Table) -> Option<WindowPosition> {
        if let (Some(top), Some(bottom), Some(left), Some(right), Some(maximised)) = (
            table.get("top").and_then(toml::Value::as_integer),
            table.get("bottom").and_then(toml::Value::as_integer),
            table.get("left").and_then(toml::Value::as_integer),
            table.get("right").and_then(toml::Value::as_integer),
            table.get("maximised").and_then(toml::Value::as_bool),
        ) {
            #[expect(clippy::as_conversions, clippy::cast_possible_truncation)]
            Some(WindowPosition {
                top: top as i32,
                bottom: bottom as i32,
                left: left as i32,
                right: right as i32,
                maximised,
            })
        } else {
            None
        }
    }

    pub(crate) fn as_toml_table(&self) -> toml::Table {
        let mut table = toml::Table::new();
        table.insert("top".to_owned(), self.top.into());
        table.insert("bottom".to_owned(), self.bottom.into());
        table.insert("left".to_owned(), self.left.into());
        table.insert("right".to_owned(), self.right.into());
        table.insert("maximised".to_owned(), self.maximised.into());

        table
    }
}
