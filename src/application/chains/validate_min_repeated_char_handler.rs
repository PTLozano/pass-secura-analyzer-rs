use log::warn;
use std::collections::HashMap;

use crate::{
    application::chains::{Handler, into_next},
    domain::models::complexity::Complexity,
};

pub struct ValidateMinimumRepeatedCharHandler {
    next: Option<Box<dyn Handler>>,
}

impl ValidateMinimumRepeatedCharHandler {
    pub fn new() -> Self {
        Self { next: None }
    }

    pub fn set_next(next: impl Handler + 'static) -> Self {
        Self {
            next: into_next(next),
        }
    }
}

impl Handler for ValidateMinimumRepeatedCharHandler {
    fn next(&mut self) -> &mut Option<Box<dyn Handler>> {
        &mut self.next
    }

    fn handle(
        &self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<bool, super::ValidationError> {
        if complexity.enabled
            && let Some(length) = complexity.minimum_repeat_char_count
        {
            let sum = char_map.values().sum();

            if length > sum {
                return Err(super::ValidationError::MinimumRepeatedCharLength(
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
