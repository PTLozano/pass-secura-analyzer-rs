use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Complexity {
    pub enabled: bool,
    pub minimum_length: usize,
    pub maximum_length: usize,
    pub maximum_repeat_char_count: usize,
    pub identifier: String,
    pub characters: String,
}
