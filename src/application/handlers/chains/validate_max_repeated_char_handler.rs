use log::warn;
use std::collections::HashMap;

use crate::{
    application::chains::Handler,
    domain::{enums::ValidationError, models::complexity::Complexity},
};

pub struct ValidateMaximumRepeatedCharHandler {
    next: Option<Box<dyn Handler>>,
}

impl ValidateMaximumRepeatedCharHandler {
    pub fn new(next: Option<Box<dyn Handler + 'static>>) -> Self {
        Self { next }
    }
}

impl Handler for ValidateMaximumRepeatedCharHandler {
    fn next(&mut self) -> &mut Option<Box<dyn Handler>> {
        &mut self.next
    }

    fn handle(
        &self,
        char_map: &HashMap<char, u16>,
        complexity: &Complexity,
    ) -> Result<(), ValidationError> {
        if complexity.enabled
            && let Some(length) = complexity.maximum_repeat_char_count
        {
            let sum = char_map.values().max().unwrap_or(&0);

            if length < *sum {
                return Err(ValidationError::ComplexityMaximumRepeatedCharLength(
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
