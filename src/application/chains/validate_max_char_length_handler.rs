use log::warn;
use std::collections::HashMap;

use crate::{application::chains::Handler, domain::models::complexity::Complexity};

pub struct ValidateBiggerThanMinimumCharLengthHandler<'a> {
    next: Option<(Box<dyn Handler<'a>>, &'a Complexity)>,
}

impl ValidateBiggerThanMinimumCharLengthHandler {
    pub fn new() {
        Self { next: None }
    }
}

impl<'a> Handler<'a> for ValidateBiggerThanMinimumCharLengthHandler<'a> {
    fn set_next(&mut self, next: Box<dyn Handler<'a>>, complexity: &'a Complexity) {
        self.next = Some((next, complexity));
    }

    fn handle(&self, char_map: &HashMap<char, u16>) -> Result<bool, super::ErrorHandler> {
        if let Some((ref handle, ref complexity)) = self.next {
            if complexity.enabled
                && let Some(length) = complexity.maximum_length
            {
                let sum = char_map.values().sum();

                if length < sum {
                    return Err(super::ErrorHandler::MaximumCharLength(
                        complexity.identifier.to_owned(),
                        length,
                    ));
                }
            } else {
                warn!("Complexidade {} não ativada", complexity.identifier);
            }

            return handle.handle(char_map);
        }
        Ok(true)
    }
}
