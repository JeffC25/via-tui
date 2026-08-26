use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Definition {
    #[serde(default)]
    pub name: Option<String>,
    pub matrix: Matrix,
    pub layouts: Layouts,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Layouts {
    pub keymap: serde_json::Value,
}
