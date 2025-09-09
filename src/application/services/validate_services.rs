use std::collections::HashMap;

use crate::domain::models::complexity::Complexity;

pub async fn validate_password<S: Into<String>>(password: S) -> (bool, Option<String>) {
    let complexity = Complexity {
        enabled: true,
        minimum_length: 8,
        maximum_length: 16,
        maximum_repeat_char_count: 2,
        identifier: "números".to_string(),
        // characters: "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()"
        characters: "0123456789".to_string(),
    };

    if !complexity.enabled {
        return (
            true,
            Some(format!(
                "Complexidade {} desabilitada",
                complexity.identifier
            )),
        );
    }

    let password = &password.into();

    if password.len() < complexity.minimum_length || password.len() > complexity.maximum_length {
        return (
            false,
            Some(format!(
                "O mínimo/máximo de caracteres da senha não atende ao esperado pelo sistema: mín {} e máx {} caracteres",
                complexity.minimum_length, complexity.maximum_length,
            )),
        );
    }

    let char_map = process_chars(&password, &complexity);

    let sum = char_map.values().sum();

    if complexity.maximum_repeat_char_count > sum {
        return (
            false,
            Some(format!(
                "O máximo de caracteres é superior ao limite de {} caracteres",
                complexity.maximum_repeat_char_count
            )),
        );
    }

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
