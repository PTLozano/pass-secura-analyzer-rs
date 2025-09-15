use std::collections::HashMap;

use crate::domain::{enums::ValidationError, models::complexity::Complexity};

pub trait Handler {
    fn execute(
        &mut self,
        char_map: &HashMap<char, usize>,
        complexity: &Complexity,
    ) -> Result<(), ValidationError> {
        let result = self.handle(char_map, complexity);

        if result.is_err() {
            return result;
        }

        if let Some(next) = &mut self.next() {
            return next.execute(char_map, complexity);
        }

        Ok(())
    }

    fn next(&mut self) -> &mut Option<Box<dyn Handler>>;

    fn handle(
        &self,
        char_map: &HashMap<char, usize>,
        complexity: &Complexity,
    ) -> Result<(), ValidationError>;
}
