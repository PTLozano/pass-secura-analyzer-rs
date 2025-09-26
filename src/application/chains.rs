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
        // Está contando a quantidade de caracteres distintos
        // e não a quantidade total de caracteres
        // match complexity.complexity_type {
        //     ComplexityType::Lowercase(_) => {
        //         char_map.keys().filter(|f| f.is_ascii_lowercase()).count()
        //     }
        //     ComplexityType::Uppercase(_) => {
        //         char_map.keys().filter(|f| f.is_ascii_uppercase()).count()
        //     }
        //     ComplexityType::Number(_) => char_map.keys().filter(|f| f.is_ascii_digit()).count(),
        //     ComplexityType::SpecialChar(_) =>
        //         char_map.keys().filter(|f| f.is_ascii_punctuation()).count()
        // }

        // Contar quantidade total de caracteres != contar quantidade de caracteres distintos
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
