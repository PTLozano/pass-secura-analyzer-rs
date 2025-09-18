use std::collections::HashMap;

use secure_string::SecureString;

use crate::domain::models::complexity::Complexity;

pub fn process_chars(password: SecureString, complexity: &Complexity) -> HashMap<char, u16> {
    let mut map = HashMap::new();

    password.unsecure().chars().for_each(|c| {
        if !complexity.characters.contains(c) {
            return;
        }

        let counter = map.entry(c).or_insert(0);
        *counter += 1;
    });

    map
}
