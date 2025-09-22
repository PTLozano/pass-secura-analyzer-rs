use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Complexity {
    pub enabled: bool,
    pub minimum_length: Option<u16>,
    pub maximum_length: Option<u16>,
    pub minimum_repeat_char_count: Option<u16>,
    pub maximum_repeat_char_count: Option<u16>,
    pub complexity_type: ComplexityType,
    pub identifier: String,
}

#[derive(Deserialize, Clone)]
pub enum ComplexityType {
    Lowercase(String),
    Uppercase(String),
    Number(String),
    SpecialChar(String),
}
