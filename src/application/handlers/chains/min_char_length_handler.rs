use std::collections::HashMap;
use tracing::warn;

use crate::{
    application::chains::Handler,
    domain::{enums::ValidationError, models::complexity::Complexity},
};

pub struct MinCharLengthHandler {
    next: Option<Box<dyn Handler>>,
}

impl MinCharLengthHandler {
    pub fn new(next: Option<Box<dyn Handler + 'static>>) -> Self {
        Self { next }
    }
}

impl Handler for MinCharLengthHandler {
    fn next(&mut self) -> &mut Option<Box<dyn Handler>> {
        &mut self.next
    }

    fn handle(
        &self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<(), ValidationError> {
        if complexity.enabled
            && let Some(length) = complexity.minimum_length
        {
            let count = self.count_chars_by_key_type(char_map, complexity);

            println!("{char_map:#?}");

            if count < length {
                return Err(ValidationError::ComplexityMinCharLength(
                    complexity.identifier.to_owned(),
                    length,
                ));
            }
        } else {
            warn!(
                "Complexidade {} não ativada",
                complexity.identifier.to_owned()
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
    fn test_min_char_length_handler_valid() {
        let complexity = Complexity {
            enabled: true,
            identifier: "TEST".to_owned(),
            minimum_length: Some(5),
            maximum_length: None,
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
            complexity_type: ComplexityType::Lowercase("abcd".to_owned()),
        };

        let char_map = HashMap::from([('a', 1), ('b', 1), ('c', 1), ('d', 1), ('e', 1)]);

        let handler = MinCharLengthHandler::new(None);

        let result = handler.handle(&char_map, &complexity);

        assert!(result.is_ok());
    }

    #[test]
    fn test_min_char_length_handler_invalid() {
        let complexity = Complexity {
            enabled: true,
            identifier: "TEST".to_owned(),
            minimum_length: Some(5),
            maximum_length: None,
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
            complexity_type: ComplexityType::Lowercase("abcd".to_owned()),
        };

        let handler = MinCharLengthHandler::new(None);

        let char_map = HashMap::from([('a', 1), ('b', 1), ('c', 1)]);

        let result = handler.handle(&char_map, &complexity);

        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            ValidationError::ComplexityMinCharLength("TEST".to_owned(), 5)
        )
    }
}
