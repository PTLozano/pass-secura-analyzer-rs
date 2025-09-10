use log::warn;
use std::collections::HashMap;

use crate::{
    application::chains::{Handler, into_next},
    domain::models::complexity::Complexity,
};

pub struct ValidateInvalidCharHandler {
    next: Option<Box<dyn Handler>>,
}

impl ValidateInvalidCharHandler {
    pub fn new() -> Self {
        Self { next: None }
    }

    pub fn set_next(next: impl Handler + 'static) -> Self {
        Self {
            next: into_next(next),
        }
    }
}

impl Handler for ValidateInvalidCharHandler {
    fn next(&mut self) -> &mut Option<Box<dyn Handler>> {
        &mut self.next
    }

    fn handle(
        &self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<bool, super::ValidationError> {
        if complexity.enabled
            && let Some(ref invalid_char) = complexity.invalid_char
        {
            let has_invalid_char = invalid_char.chars().any(|c| char_map.contains_key(&c));

            if has_invalid_char {
                return Err(super::ValidationError::InvalidChar(invalid_char.to_owned()));
            }
        } else {
            warn!("Complexidade {} não ativada", complexity.identifier);
        }

        Ok(true)
    }
}
