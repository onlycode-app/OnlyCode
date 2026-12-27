use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedLayout {
    pub left: SavedColumn,
    pub right: SavedColumn,
    #[serde(default)]
    pub has_sidebar_on_right: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedColumn {
    pub width: f32,
    pub is_hidden: bool,
    pub panes: Vec<SavedPane>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedPane {
    pub name: String,
    pub is_open: bool,
    pub share: f32,
}
