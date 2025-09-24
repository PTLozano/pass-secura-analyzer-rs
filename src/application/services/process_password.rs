use std::collections::HashMap;

use secure_types::SecureString;

use crate::domain::models::complexity::{Complexity, ComplexityType};

pub fn process_chars(password: SecureString, complexity: &Complexity) -> HashMap<char, u16> {
    let chars = match &complexity.complexity_type {
        ComplexityType::Lowercase(char_to_verify) => char_to_verify,
        ComplexityType::Uppercase(char_to_verify) => char_to_verify,
        ComplexityType::Number(char_to_verify) => char_to_verify,
        ComplexityType::SpecialChar(char_to_verify) => char_to_verify,
    };
    let mut map = HashMap::new();

    password.unlock_str(|unsecure| {
        unsecure.chars().for_each(|c| {
            if !chars.contains(c) {
                return;
            }

            let counter = map.entry(c).or_insert(0);
            *counter += 1;
        });
    });

    map
}
