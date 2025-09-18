use serde::Deserialize;

use crate::domain::models::complexity::Complexity;

#[derive(Deserialize, Clone)]
pub struct Config {
    pub minimum_length: u16,
    pub maximum_length: Option<u16>,
    pub invalid_char: Option<String>,
    pub max_sequence_chars: Option<u8>,
    pub black_list_passwords: Option<Vec<String>>,
    pub complexities: Option<Vec<Complexity>>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            minimum_length: 8,
            maximum_length: Some(64),
            invalid_char: Some("`'\"|=".to_string()),
            max_sequence_chars: Some(3),
            black_list_passwords: Some(vec![
                "password".to_string(),
                "123456".to_string(),
                "qwerty".to_string(),
            ]),
            complexities: Some(vec![
                Complexity {
                    enabled: true,
                    minimum_length: Some(2),
                    minimum_repeat_char_count: None,
                    maximum_length: None,
                    maximum_repeat_char_count: None,
                    identifier: "letras minúsculas".to_string(),
                    characters: "abcdefghijklmnopqrstuvwxyz".to_string(),
                },
                Complexity {
                    enabled: true,
                    minimum_length: Some(2),
                    minimum_repeat_char_count: None,
                    maximum_length: None,
                    maximum_repeat_char_count: None,
                    identifier: "letras maiúsculas".to_string(),
                    characters: "ABCDEFGHIJKLMNOPQRSTUVWXYZ".to_string(),
                },
                Complexity {
                    enabled: true,
                    minimum_length: Some(2),
                    minimum_repeat_char_count: None,
                    maximum_length: None,
                    maximum_repeat_char_count: None,
                    identifier: "números".to_string(),
                    characters: "0123456789".to_string(),
                },
                Complexity {
                    enabled: true,
                    minimum_length: Some(2),
                    minimum_repeat_char_count: None,
                    maximum_length: None,
                    maximum_repeat_char_count: None,
                    identifier: "caracteres especiais".to_string(),
                    characters: "!@#$%^&*()-_+[{]}\\;:,<.>/?~".to_string(),
                },
            ]),
        }
    }
}
