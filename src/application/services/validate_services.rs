use std::collections::HashMap;

use crate::{application::chains::{validate_max_char_length_handler::ValidateBiggerThanMinimumCharLengthHandler, Handler}, domain::models::complexity::Complexity};

pub async fn validate_password<S: Into<String>>(password: S) -> (bool, Option<String>) {
    let complexity = vec![
        Complexity {
            enabled: true,
            minimum_length: Some(8),
            minimum_repeat_char_count: Some(1),
            maximum_length: Some(16),
            maximum_repeat_char_count: Some(2),
            identifier: "números".to_string(),
            // characters: "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()"
            characters: "0123456789".to_string(),
        },
        Complexity {
            enabled: true,
            minimum_length: Some(8),
            minimum_repeat_char_count: Some(1),
            maximum_length: Some(16),
            maximum_repeat_char_count: Some(2),
            identifier: "letras minúsculas".to_string(),
            // characters: "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()"
            characters: "abcdefghijklmnopqrstuvwxyz".to_string(),
        },
    ];

    let password = &password.into();

    let tmp_char_map = complexity
        .iter()
        .map(|comp| process_chars(password, comp))
        .collect::<Vec<HashMap<char, u16>>>();

    let mut char_map: HashMap<char, u16> = HashMap::new();
    for hashmap in tmp_char_map {
        char_map.extend(hashmap);
    }
    
    let validate_max_char = ValidateBiggerThanMinimumCharLengthHandler::set_next(None, complexity[0]);

    (true, None)
}

fn process_chars(password: &str, complexity: &Complexity) -> HashMap<char, u16> {
    let mut map: HashMap<char, u16> = HashMap::new();

    password.chars().for_each(|c| {
        if !complexity.characters.contains(c) {
            return;
        }

        let counter = map.entry(c).or_insert(0);
        *counter += 1;
    });

    map
}
