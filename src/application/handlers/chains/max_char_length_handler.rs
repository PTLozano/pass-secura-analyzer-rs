use std::collections::HashMap;
use tracing::warn;

use crate::{
    application::chains::Handler,
    domain::{enums::ValidationError, models::complexity::Complexity},
};

pub struct MaxCharLengthHandler {
    next: Option<Box<dyn Handler>>,
}

impl MaxCharLengthHandler {
    pub fn new(next: Option<Box<dyn Handler + 'static>>) -> Self {
        Self { next }
    }
}

impl Handler for MaxCharLengthHandler {
    fn next(&mut self) -> &mut Option<Box<dyn Handler>> {
        &mut self.next
    }

    fn handle(
        &self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<(), ValidationError> {
        if complexity.enabled
            && let Some(length) = complexity.maximum_length
        {
            let count = self.count_chars_by_key_type(char_map, complexity);

            if count > length {
                return Err(ValidationError::ComplexityMaxCharLength(
                    complexity.identifier.to_owned(),
                    length,
                ));
            }
        } else {
            warn!(
                "Complexidade {} não ativada",
                complexity.identifier.to_owned(),
            );
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::models::complexity::ComplexityType;

    use super::*;

    #[test]
    fn test_max_char_length_handler_valid() {
        let complexity = Complexity {
            enabled: true,
            identifier: "TEST".to_owned(),
            complexity_type: ComplexityType::Lowercase("abcde".to_owned()),
            minimum_length: None,
            maximum_length: Some(10),
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
        };

        let handler = MaxCharLengthHandler::new(None);

        let mut char_map = HashMap::new();
        char_map.insert('a', 1);
        char_map.insert('b', 2);
        char_map.insert('c', 3);
        char_map.insert('d', 4);

        let result = handler.handle(&char_map, &complexity);
        assert!(result.is_ok());
    }

    #[test]
    fn test_max_char_length_handler_invalid() {
        let complexity = Complexity {
            enabled: true,
            identifier: "TEST".to_owned(),
            complexity_type: ComplexityType::Lowercase("abcde".to_owned()),
            minimum_length: None,
            maximum_length: Some(10),
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
        };

        let handler = MaxCharLengthHandler::new(None);

        let mut char_map = HashMap::new();
        char_map.insert('a', 1);
        char_map.insert('b', 2);
        char_map.insert('c', 3);
        char_map.insert('d', 4);
        char_map.insert('e', 5);

        let result = handler.handle(&char_map, &complexity);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            ValidationError::ComplexityMaxCharLength("TEST".to_owned(), 10)
        );
    }
}
