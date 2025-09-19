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
        let result = self.handle(char_map, complexity);

        if result.is_err() {
            return result;
        }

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
    ) -> usize {
        match complexity.identifier {
            ComplexityType::Lowercase(_) => {
                char_map.keys().filter(|f| f.is_ascii_lowercase()).count()
            }
            ComplexityType::Uppercase(_) => {
                char_map.keys().filter(|f| f.is_ascii_uppercase()).count()
            }
            ComplexityType::Number(_) => char_map.keys().filter(|f| f.is_ascii_digit()).count(),
            ComplexityType::Special(_) => {
                char_map.keys().filter(|f| f.is_ascii_punctuation()).count()
            }
        }

        // Retornar a quantidade de caracteres do tipo especificado (VALUE)
    }
}
