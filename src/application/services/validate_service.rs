use std::collections::HashMap;

use crate::{
    application::chains::{
        Handler, validate_max_char_length_handler::ValidateBiggerThanMinimumCharLengthHandler,
        validate_max_repeated_char_handler::ValidateMaximumRepeatedCharHandler,
        validate_min_char_length_handler::ValidateLowerThanMinimumCharLengthHandler,
        validate_min_repeated_char_handler::ValidateMinimumRepeatedCharHandler,
    },
    domain::models::complexity::Complexity,
};

pub async fn get_validators(
    complexities: &[Complexity],
) -> Vec<(&Complexity, Option<Box<dyn Handler>>)> {
    let mut tasks = Vec::with_capacity(complexities.len());
    for comp in complexities {
        // spawns.push(tokio::spawn(create_handler_chain(comp)));
        tasks.push(create_handler_chain(comp));
    }

    let mut outputs = Vec::with_capacity(tasks.len());
    for task in tasks {
        outputs.push(task.await);
    }

    outputs
        .into_iter()
        .filter(|(_, o)| o.is_some())
        .map(|opt| opt)
        .collect()
}

async fn create_handler_chain(complexity: &Complexity) -> (&Complexity, Option<Box<dyn Handler>>) {
    if !complexity.enabled {
        return (complexity, None);
    }

    let mut chain: Option<Box<dyn Handler>> = None;

    if complexity.minimum_length.is_some() {
        chain = Some(Box::new(ValidateLowerThanMinimumCharLengthHandler::new()));
    };

    if complexity.maximum_length.is_some() {
        let handler = ValidateBiggerThanMinimumCharLengthHandler::new();

        if let Some(existing_chain) = chain {
            handler.set_next(Some(existing_chain));
        }
        chain = Some(Box::new(handler));
    };

    if complexity.minimum_repeat_char_count.is_some() {
        let handler = ValidateMinimumRepeatedCharHandler::new();

        if let Some(existing_chain) = chain {
            handler.set_next(Some(existing_chain));
        }
        chain = Some(Box::new(handler));
    };

    if complexity.minimum_repeat_char_count.is_some() {
        let handler = ValidateMaximumRepeatedCharHandler::new();

        if let Some(existing_chain) = chain {
            handler.set_next(Some(existing_chain));
        }
        chain = Some(Box::new(handler));
    };

    // chain.unwrap_or_else(|| Box::new(DefaultHandler {})) // handler default se nada for escolhido
    (complexity, chain)
}

pub fn is_valid_char(
    password_hash: &HashMap<char, u16>,
    invalid_chars: &Option<String>,
) -> Option<()> {
    if let Some(invalid_char) = invalid_chars {
        let has_invalid_char = invalid_char.chars().any(|c| password_hash.contains_key(&c));

        if has_invalid_char {
            return None;
        }
    }

    Some(())
}
