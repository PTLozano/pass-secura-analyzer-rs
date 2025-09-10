use std::collections::HashMap;

use crate::domain::models::complexity::Complexity;

pub fn process_all_chars(password: &str) -> HashMap<char, u16> {
    let mut map = HashMap::new();

    password.chars().for_each(|c| {
        let counter = map.entry(c).or_insert(0);
        *counter += 1;
    });

    map
}

pub fn process_chars(password: &str, complexity: &Complexity) -> HashMap<char, u16> {
    let mut map = HashMap::new();

    password.chars().for_each(|c| {
        if !complexity.characters.contains(c) {
            return;
        }

        let counter = map.entry(c).or_insert(0);
        *counter += 1;
    });

    map
}
