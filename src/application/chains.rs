pub mod validate_repeated_char_handler;

use std::collections::HashMap;

use crate::domain::models::complexity::Complexity;

pub trait Handler {
    fn execute(&mut self, complexity: &Complexity, char_map: &HashMap<char, u16>) {
        self.handle(complexity, char_map);

        if let Some(next) = &mut self.next(char_map) {
            next.execute(complexity, char_map);
        }
    }

    fn handle(
        &mut self,
        complexity: &Complexity,
        char_map: &HashMap<char, u16>,
    ) -> Result<bool, String>;

    fn next(
        &mut self,
        char_map: &std::collections::HashMap<char, u16>,
    ) -> &mut Option<Box<dyn Handler>>;
}

pub fn into_next(handle: impl Handler + Sized + 'static) -> Option<Box<dyn Handler>> {
    Some(Box::new(handle))
}
