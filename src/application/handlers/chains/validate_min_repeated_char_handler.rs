use log::warn;
use std::collections::HashMap;

use crate::{
    application::chains::Handler,
    domain::{enums::ValidationError, models::complexity::Complexity},
};

pub struct ValidateMinRepeatedCharHandler {
    next: Option<Box<dyn Handler>>,
}

impl ValidateMinRepeatedCharHandler {
    pub fn new(next: Option<Box<dyn Handler + 'static>>) -> Self {
        Self { next }
    }
}

impl Handler for ValidateMinRepeatedCharHandler {
    fn next(&mut self) -> &mut Option<Box<dyn Handler>> {
        &mut self.next
    }

    fn handle(
        &self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<(), ValidationError> {
        if complexity.enabled
            && let Some(length) = complexity.minimum_repeat_char_count
        {
            let sum = char_map.values().min().unwrap_or(&0);

            if length > *sum {
                return Err(ValidationError::ComplexityMinRepeatedCharLength(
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
    fn test_validate_minimum_repeated_char_handler() {
        let complexity = Complexity {
            enabled: true,
            identifier: "TEST".to_owned(),
            minimum_length: None,
            maximum_length: None,
            minimum_repeat_char_count: Some(2),
            maximum_repeat_char_count: None,
            complexity_type: ComplexityType::Lowercase("abcd".to_owned()),
        };

        let mut char_map = HashMap::new();
        char_map.insert('a', 5);
        char_map.insert('b', 2);
        char_map.insert('c', 3);

        let handler = ValidateMinRepeatedCharHandler::new(None);

        let result = handler.handle(&char_map, &complexity);
        assert!(result.is_ok());

        char_map.insert('d', 1);
        let result = handler.handle(&char_map, &complexity);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            ValidationError::ComplexityMinRepeatedCharLength("TEST".to_owned(), 2)
        );
    }
}
