pub mod validate_max_char_length_handler;
pub mod validate_max_repeated_char_handler;
pub mod validate_min_char_length_handler;
pub mod validate_min_repeated_char_handler;

use std::{collections::HashMap, fmt::Display};

use crate::domain::models::complexity::Complexity;

pub trait Handler<'a> {
    fn set_next(&mut self, next: Box<dyn Handler<'a>>, complexity: &'a Complexity);

    fn handle(&self, char_map: &HashMap<char, u16>) -> Result<bool, ErrorHandler>;

    // fn execute(&mut self, patient: &mut Patient) {
    //     self.handle(patient);

    //     if let Some(next) = &mut self.next() {
    //         next.execute(patient);
    //     }
    // }
}

pub enum ErrorHandler {
    InvalidChar,
    MaximumCharLength(String, u16),
    MaximumRepeatedCharLength(String, u16),
    MinimumCharLength(String, u16),
    MinimumRepeatedCharLength(String, u16),
}

impl Display for ErrorHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorHandler::InvalidChar => {
                write!(f, "Senha inválida, contém caracteres não permitidos")
            }
            ErrorHandler::MaximumCharLength(identifier, value) => write!(
                f,
                "A senha deve conter no máximo {} caracter(es) válido(s) para {}",
                value, identifier
            ),
            ErrorHandler::MaximumRepeatedCharLength(identifier, value) => write!(
                f,
                "Quantidade máxima de caracteres iguais é de {} para {}",
                value, identifier
            ),
            ErrorHandler::MinimumCharLength(identifier, value) => write!(
                f,
                "A senha deve conter no mínimo {} caracter(es) válido(s) para {}",
                value, identifier
            ),
            ErrorHandler::MinimumRepeatedCharLength(identifier, value) => write!(
                f,
                "Quantidade mínima de caracteres iguais é de {} para {}",
                value, identifier
            ),
        }
    }
}
