use log::warn;
use std::collections::HashMap;

use crate::{
    application::chains::Handler,
    domain::{
        enums::ValidationError,
        models::complexity::{Complexity, ComplexityType},
    },
};

pub struct ValidateBiggerThanMinimumCharLengthHandler {
    next: Option<Box<dyn Handler>>,
}

impl ValidateBiggerThanMinimumCharLengthHandler {
    pub fn new(next: Option<Box<dyn Handler + 'static>>) -> Self {
        Self { next }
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
    ) -> Result<(), ValidationError> {
        const IDENTIFIER: &str = "letras maiúsculas";

        if complexity.enabled
            && let Some(length) = complexity.maximum_length
        {
            let count = self.count_chars_by_key_type(char_map, complexity);

            if count > length as usize {
                return Err(ValidationError::ComplexityMaximumCharLength(
                    IDENTIFIER.to_owned(),
                    length,
                ));
            }
        } else {
            warn!("Complexidade {} não ativada", IDENTIFIER);
        }

        Ok(())
    }
}
