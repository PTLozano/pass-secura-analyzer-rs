use log::warn;
use std::collections::HashMap;

use crate::{application::chains::Handler, domain::models::complexity::Complexity};

pub struct ValidateBiggerThanMinimumCharLengthHandler {
    next: Option<Box<dyn Handler>>,
}

impl ValidateBiggerThanMinimumCharLengthHandler {
    pub fn new() -> Self {
        Self { next: None }
    }

    pub fn set_next(&self, handler: Option<Box<dyn Handler>>) -> Self {
        Self { next: handler }
    }
}

impl Handler for ValidateBiggerThanMinimumCharLengthHandler {
    fn next(&mut self) -> &mut Option<Box<dyn Handler>> {
        &mut self.next
    }

    fn handle(
        &self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<bool, super::ValidationError> {
        if complexity.enabled
            && let Some(length) = complexity.maximum_length
        {
            let sum = char_map.values().sum();

            if length < sum {
                return Err(super::ValidationError::MaximumCharLength(
                    complexity.identifier.to_owned(),
                    length,
                ));
            }
        } else {
            warn!("Complexidade {} não ativada", complexity.identifier);
        }

        Ok(true)
    }
}
