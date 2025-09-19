use log::warn;
use std::collections::HashMap;

use crate::{
    application::chains::Handler,
    domain::{enums::ValidationError, models::complexity::Complexity},
};

pub struct ValidateLowerThanMinimumCharLengthHandler {
    next: Option<Box<dyn Handler>>,
}

impl ValidateLowerThanMinimumCharLengthHandler {
    pub fn new(next: Option<Box<dyn Handler + 'static>>) -> Self {
        Self { next }
    }
}

impl Handler for ValidateLowerThanMinimumCharLengthHandler {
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
            let count = char_map.keys().filter(|f| f.is_ascii_lowercase()).count();

            if count < length as usize {
                return Err(ValidationError::ComplexityMinimumCharLength(
                    complexity.identifier.to_owned(),
                    length,
                ));
            }
        } else {
            warn!("Complexidade {} não ativada", complexity.identifier);
        }

        Ok(())
    }
}
