use serde::Deserialize;
use tokio::fs;

use crate::domain::models::complexity::{Complexity, ComplexityType};

#[derive(Deserialize, Clone)]
pub struct Config {
    pub minimum_length: u16,
    pub maximum_length: Option<u16>,
    pub invalid_char: Option<String>,
    pub max_sequence_chars: Option<u8>,
    pub black_list_passwords: Option<Vec<String>>,
    pub complexities: Option<Vec<Complexity>>,
}

impl Config {
    pub async fn load() -> Self {
        if let Ok(file_path) = std::env::var("CONFIG_PATH") {
            let contents = fs::read_to_string(file_path).await;

            if let Err(_) = contents {
                return Config::default();
            }

            let settings = contents.unwrap();

            return serde_json::from_str(&settings).unwrap_or_else(|_| Config::default());
        }

        Config::default()
    }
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
                    complexity_type: ComplexityType::Lowercase(
                        "abcdefghijklmnopqrstuvwxyz".to_string(),
                    ),
                    identifier: "letras minúsculas".to_string(),
                },
                Complexity {
                    enabled: true,
                    minimum_length: Some(2),
                    minimum_repeat_char_count: None,
                    maximum_length: None,
                    maximum_repeat_char_count: None,
                    complexity_type: ComplexityType::Uppercase(
                        "ABCDEFGHIJKLMNOPQRSTUVWXYZ".to_string(),
                    ),
                    identifier: "letras maiúsculas".to_string(),
                },
                Complexity {
                    enabled: true,
                    minimum_length: Some(2),
                    minimum_repeat_char_count: None,
                    maximum_length: None,
                    maximum_repeat_char_count: None,
                    complexity_type: ComplexityType::Number("0123456789".to_string()),
                    identifier: "números".to_string(),
                },
                Complexity {
                    enabled: true,
                    minimum_length: Some(2),
                    minimum_repeat_char_count: None,
                    maximum_length: None,
                    maximum_repeat_char_count: None,
                    complexity_type: ComplexityType::SpecialChar(
                        "!@#$%^&*()-_+[{]}\\;:,<.>/?~".to_string(),
                    ),
                    identifier: "caracteres especiais".to_string(),
                },
            ]),
        }
    }
}
