use log::warn;

use crate::{application::chains::Handler, domain::models::complexity::Complexity};

impl Handler for Complexity {
    fn handle(&mut self, complexity: &Complexity, char_map: &std::collections::HashMap<char, u16>) {
        if !complexity.enabled {
            warn!("Complexidade {} não ativada", complexity.identifier);
            return;
        }

        let sum: u16 = char_map.values().sum();
    }

    fn next(
        &mut self,
        char_map: &std::collections::HashMap<char, u16>,
    ) -> &mut Option<Box<dyn Handler>> {
        todo!()
    }
}
