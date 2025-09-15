use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Complexity {
    pub enabled: bool,
    pub minimum_length: Option<usize>,
    pub maximum_length: Option<usize>,
    pub minimum_repeat_char_count: Option<usize>,
    pub maximum_repeat_char_count: Option<usize>,
    pub identifier: String,
    pub characters: String,
}
