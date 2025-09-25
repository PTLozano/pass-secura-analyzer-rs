use log::warn;
use std::collections::HashMap;

use crate::{
    application::chains::Handler,
    domain::{enums::ValidationError, models::complexity::Complexity},
};

pub struct ValidateMaxCharLengthHandler {
    next: Option<Box<dyn Handler>>,
}

impl ValidateMaxCharLengthHandler {
    pub fn new(next: Option<Box<dyn Handler + 'static>>) -> Self {
        Self { next }
    }
}

impl Handler for ValidateMaxCharLengthHandler {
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

            if count > length as usize {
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
    fn test_validate_bigger_than_minimum_char_length_handler() {
        let complexity = Complexity {
            enabled: true,
            identifier: "TEST".to_owned(),
            complexity_type: ComplexityType::Lowercase("abcde".to_owned()),
            minimum_length: None,
            maximum_length: Some(4),
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
        };

        let handler = ValidateMaxCharLengthHandler::new(None);

        let mut char_map = HashMap::new();
        char_map.insert('a', 1);
        char_map.insert('b', 2);
        char_map.insert('c', 3);
        char_map.insert('d', 4);

        let result = handler.handle(&char_map, &complexity);
        assert!(result.is_ok());

        char_map.insert('e', 5);

        let result = handler.handle(&char_map, &complexity);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            ValidationError::ComplexityMaxCharLength("TEST".to_owned(), 4)
        );
    }
}
