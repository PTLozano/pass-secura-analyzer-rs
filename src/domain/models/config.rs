use serde::Deserialize;

use crate::domain::models::complexity::Complexity;

#[derive(Deserialize, Clone)]
pub struct Config {
    pub minimum_length: usize,
    pub maximum_length: Option<usize>,
    pub invalid_char: Option<String>,
    pub max_sequence_chars: Option<usize>,
    pub black_list_passwords: Option<Vec<String>>,
    pub complexities: Vec<Complexity>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            minimum_length: 8,
            maximum_length: Some(64),
            invalid_char: Some("`|=<>".to_string()),
            max_sequence_chars: Some(3),
            black_list_passwords: Some(vec![
                "password".to_string(),
                "123456".to_string(),
                "qwerty".to_string(),
            ]),
            complexities: vec![
                Complexity {
                    enabled: true,
                    minimum_length: Some(1),
                    minimum_repeat_char_count: Some(1),
                    maximum_length: Some(8),
                    maximum_repeat_char_count: Some(2),
                    identifier: "números".to_string(),
                    characters: "0123456789".to_string(),
                },
                Complexity {
                    enabled: true,
                    minimum_length: Some(1),
                    minimum_repeat_char_count: Some(1),
                    maximum_length: Some(8),
                    maximum_repeat_char_count: Some(2),
                    identifier: "letras minúsculas".to_string(),
                    characters: "abcdefghijklmnopqrstuvwxyz".to_string(),
                },
            ],
        }
    }
}
