use log::warn;

use crate::{application::chains::Handler, domain::models::complexity::Complexity};

impl Handler for Complexity {
    fn handle(
        &mut self,
        complexity: &Complexity,
        char_map: &std::collections::HashMap<char, u16>,
    ) -> Result<bool, String> {
        if !complexity.enabled {
            warn!("Complexidade {} não ativada", complexity.identifier);
            return &mut self.next(char_map);
        }

        let sum: u16 = char_map.values().sum();

        if complexity.maximum_repeat_char_count > sum {
            return (
                false,
                Some(format!(
                    "O máximo de caracteres é superior ao limite de {} caracteres",
                    complexity.maximum_repeat_char_count
                )),
            );
        }
    }

    fn next(
        &mut self,
        char_map: &std::collections::HashMap<char, u16>,
    ) -> &mut Option<Box<dyn Handler>> {
        todo!()
    }
}
