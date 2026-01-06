use std::collections::HashMap;

use secure_types::SecureString;

use crate::domain::models::complexity::Complexity;

pub fn process_chars(password: SecureString, complexity: &Complexity) -> HashMap<char, u16> {
    let chars = complexity.complexity_type.get_value();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::complexity::{Complexity, ComplexityType};
    use secure_types::SecureString;
    use std::collections::HashMap;

    #[test]
    fn test_process_chars() {
        let complexity = Complexity {
            identifier: "lowercase".to_string(),
            enabled: true,
            complexity_type: ComplexityType::Lowercase("abcdefghijklmnopqrstuvwxyz".to_string()),
            minimum_length: None,
            maximum_length: None,
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
        };
        let password = SecureString::from("eababcdcdeABC123!@#");
        let result = process_chars(password, &complexity);
        let mut expected = HashMap::new();
        expected.insert('a', 2);
        expected.insert('b', 2);
        expected.insert('c', 2);
        expected.insert('d', 2);
        expected.insert('e', 2);
        assert_eq!(result, expected);

        let expected_sum: u16 = expected.values().sum();
        let result_sum: u16 = result.values().sum();
        assert_eq!(expected_sum, result_sum);
    }
}
