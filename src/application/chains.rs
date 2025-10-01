use std::collections::HashMap;

use crate::domain::{
    enums::ValidationError,
    models::complexity::{Complexity, ComplexityType},
};

pub trait Handler {
    fn execute(
        &mut self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<(), ValidationError> {
        self.handle(char_map, complexity)?;

        if let Some(next) = &mut self.next() {
            return next.execute(char_map, complexity);
        }

        Ok(())
    }

    fn next(&mut self) -> &mut Option<Box<dyn Handler>>;

    fn handle(
        &self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<(), ValidationError>;

    fn count_chars_by_key_type(
        &self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> u16 {
        match complexity.complexity_type {
            ComplexityType::Lowercase(_) => char_map
                .iter()
                .filter(|(k, _v)| k.is_ascii_lowercase())
                .map(|(_k, v)| *v)
                .sum(),
            ComplexityType::Uppercase(_) => char_map
                .iter()
                .filter(|(k, _v)| k.is_ascii_uppercase())
                .map(|(_k, v)| *v)
                .sum(),
            ComplexityType::Number(_) => char_map
                .iter()
                .filter(|(k, _v)| k.is_ascii_digit())
                .map(|(_k, v)| *v)
                .sum(),
            ComplexityType::SpecialChar(_) => char_map
                .iter()
                .filter(|(k, _v)| k.is_ascii_punctuation())
                .map(|(_k, v)| *v)
                .sum(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::complexity::Complexity;

    struct DummyHandler {
        next: Option<Box<dyn Handler>>,
    }

    impl DummyHandler {
        fn new(next: Option<Box<dyn Handler>>) -> Self {
            Self { next }
        }
    }

    impl Handler for DummyHandler {
        fn next(&mut self) -> &mut Option<Box<dyn Handler>> {
            &mut self.next
        }

        fn handle(
            &self,
            _char_map: &HashMap<char, u16>,
            _complexity: &Complexity,
        ) -> Result<(), ValidationError> {
            // Mark as called
            println!("DummyHandler called");
            Ok(())
        }
    }

    #[test]
    fn test_handler_chain_execute() {
        let complexity = Complexity {
            identifier: "lowercase".to_string(),
            enabled: true,
            complexity_type: ComplexityType::Lowercase("abcdefghijklmnopqrstuvwxyz".to_string()),
            minimum_length: None,
            maximum_length: None,
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
        };

        let mut char_map = HashMap::new();
        char_map.insert('a', 2);
        char_map.insert('b', 2);
        char_map.insert('c', 2);
        char_map.insert('d', 2);
        char_map.insert('e', 2);

        let mut handler_chain = DummyHandler::new(None);

        let result = handler_chain.execute(&char_map, &complexity);
        assert!(result.is_ok());
    }

    #[test]
    fn test_handler_chain_count_chars_by_key_type_lowercase() {
        let complexity = Complexity {
            identifier: "lowercase".to_string(),
            enabled: true,
            complexity_type: ComplexityType::Lowercase("abcdefghijklmnopqrstuvwxyz".to_string()),
            minimum_length: None,
            maximum_length: None,
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
        };

        let mut char_map = HashMap::new();
        char_map.insert('a', 2);
        char_map.insert('b', 2);
        char_map.insert('c', 2);
        char_map.insert('d', 2);
        char_map.insert('e', 2);

        let char_map_sum: u16 = char_map.values().sum();

        char_map.insert('A', 2);
        char_map.insert('B', 2);
        char_map.insert('C', 2);

        let handler_chain = DummyHandler::new(None);

        let result = handler_chain.count_chars_by_key_type(&char_map, &complexity);
        assert_eq!(char_map_sum, result);
    }

    #[test]
    fn test_handler_chain_count_chars_by_key_type_uppercase() {
        let complexity = Complexity {
            identifier: "uppercase".to_string(),
            enabled: true,
            complexity_type: ComplexityType::Uppercase("ABCDEFGHIJKLMNOPQRSTUVWXYZ".to_string()),
            minimum_length: None,
            maximum_length: None,
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
        };

        let mut char_map = HashMap::new();
        char_map.insert('A', 2);
        char_map.insert('B', 2);
        char_map.insert('C', 2);

        let char_map_sum: u16 = char_map.values().sum();

        char_map.insert('a', 2);
        char_map.insert('b', 2);
        char_map.insert('c', 2);

        let handler_chain = DummyHandler::new(None);

        let result = handler_chain.count_chars_by_key_type(&char_map, &complexity);
        assert_eq!(char_map_sum, result);
    }

    #[test]
    fn test_handler_chain_count_chars_by_key_type_number() {
        let complexity = Complexity {
            identifier: "number".to_string(),
            enabled: true,
            complexity_type: ComplexityType::Number("0123456789".to_string()),
            minimum_length: None,
            maximum_length: None,
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
        };

        let mut char_map = HashMap::new();
        char_map.insert('1', 2);
        char_map.insert('3', 2);
        char_map.insert('5', 2);

        let char_map_sum: u16 = char_map.values().sum();

        char_map.insert('a', 2);
        char_map.insert('b', 2);
        char_map.insert('c', 2);

        let handler_chain = DummyHandler::new(None);

        let result = handler_chain.count_chars_by_key_type(&char_map, &complexity);
        assert_eq!(char_map_sum, result);
    }

    #[test]
    fn test_handler_chain_count_chars_by_key_type_special_char() {
        let complexity = Complexity {
            identifier: "special char".to_string(),
            enabled: true,
            complexity_type: ComplexityType::SpecialChar("!@#$%".to_string()),
            minimum_length: None,
            maximum_length: None,
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
        };

        let mut char_map = HashMap::new();
        char_map.insert('!', 2);
        char_map.insert('@', 2);
        char_map.insert('$', 2);

        let char_map_sum: u16 = char_map.values().sum();

        char_map.insert('A', 2);
        char_map.insert('a', 2);
        char_map.insert('0', 2);

        let handler_chain = DummyHandler::new(None);

        let result = handler_chain.count_chars_by_key_type(&char_map, &complexity);
        assert_eq!(char_map_sum, result);
    }
}
