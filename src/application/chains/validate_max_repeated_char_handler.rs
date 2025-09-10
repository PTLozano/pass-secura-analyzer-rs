use log::warn;
use std::collections::HashMap;

use crate::{application::chains::Handler, domain::models::complexity::Complexity};

pub struct ValidateRepeatedCharHandler<'a> {
    next: Option<(Box<dyn Handler<'a>>, &'a Complexity)>,
}

impl<'a> Handler<'a> for ValidateRepeatedCharHandler<'a> {
    fn set_next(&mut self, next: Box<dyn Handler<'a>>, complexity: &'a Complexity) {
        self.next = Some((next, complexity));
    }

    fn handle(&self, char_map: &HashMap<char, u16>) -> Result<bool, super::ErrorHandler> {
        if let Some((ref handle, ref complexity)) = self.next {
            if complexity.enabled
                && let Some(length) = complexity.maximum_repeat_char_count
            {
                let sum = char_map.values().sum();

                if length > sum {
                    return Err(super::ErrorHandler::MaximumRepeatedCharLength(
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
