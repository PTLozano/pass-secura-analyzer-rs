pub mod validate_invalid_char_handler;
pub mod validate_max_char_length_handler;
pub mod validate_max_repeated_char_handler;
pub mod validate_min_char_length_handler;
pub mod validate_min_repeated_char_handler;

use std::{collections::HashMap, fmt::Display};

use crate::domain::models::complexity::Complexity;

pub trait Handler {
    fn execute(
        &mut self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<bool, ValidationError> {
        let result = self.handle(char_map, complexity);

        if result.is_err() {
            return result;
        }

        if let Some(next) = &mut self.next() {
            return next.execute(char_map, complexity);
        }

        Ok(true)
    }

    fn next(&mut self) -> &mut Option<Box<dyn Handler>>;

    fn handle(
        &self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<bool, ValidationError>;
}

pub fn into_next(handler: impl Handler + Sized + 'static) -> Option<Box<dyn Handler>> {
    Some(Box::new(handler))
}

pub enum ValidationError {
    InvalidChar(String),
    MaximumCharLength(String, u16),
    MaximumRepeatedCharLength(String, u16),
    MinimumCharLength(String, u16),
    MinimumRepeatedCharLength(String, u16),
}

impl Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationError::InvalidChar(value) => {
                write!(
                    f,
                    "A senha não pode conter um dos seguintes caracteres \"{}\"",
                    value
                )
            }
            ValidationError::MaximumCharLength(identifier, value) => write!(
                f,
                "A senha deve conter no máximo {} caracter(es) válido(s) para {}",
                value, identifier
            ),
            ValidationError::MaximumRepeatedCharLength(identifier, value) => write!(
                f,
                "Quantidade máxima de caracteres iguais é de {} para {}",
                value, identifier
            ),
            ValidationError::MinimumCharLength(identifier, value) => write!(
                f,
                "A senha deve conter no mínimo {} caracter(es) válido(s) para {}",
                value, identifier
            ),
            ValidationError::MinimumRepeatedCharLength(identifier, value) => write!(
                f,
                "Quantidade mínima de caracteres iguais é de {} para {}",
                value, identifier
            ),
        }
    }
}
