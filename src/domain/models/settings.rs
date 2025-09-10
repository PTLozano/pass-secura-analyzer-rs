use serde::Deserialize;

use crate::domain::models::complexity::Complexity;

#[derive(Deserialize, Clone)]
pub struct Settings {
    pub invalid_char: Option<String>,
    pub complexities: Vec<Complexity>,
}
