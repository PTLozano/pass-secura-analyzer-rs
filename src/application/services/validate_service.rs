use crate::{
    application::chains::{
        Handler, validate_max_char_length_handler::ValidateBiggerThanMinimumCharLengthHandler,
        validate_max_repeated_char_handler::ValidateMaximumRepeatedCharHandler,
        validate_min_char_length_handler::ValidateLowerThanMinimumCharLengthHandler,
        validate_min_repeated_char_handler::ValidateMinimumRepeatedCharHandler,
    },
    domain::models::complexity::Complexity,
};

pub async fn get_validator_handlers(complexity: &Complexity) -> Option<Box<dyn Handler>> {
    if !complexity.enabled {
        return None;
    }

    let mut chain: Option<Box<dyn Handler>> = None;

    if complexity.minimum_length.is_some() {
        chain = Some(Box::new(ValidateLowerThanMinimumCharLengthHandler::new()));
    };

    if complexity.maximum_length.is_some() {
        let handler = ValidateBiggerThanMinimumCharLengthHandler::new();

        if chain.is_some() {
            handler.set_next(chain);
        }
        chain = Some(Box::new(handler));
    };

    if complexity.minimum_repeat_char_count.is_some() {
        let handler = ValidateMinimumRepeatedCharHandler::new();

        if chain.is_some() {
            handler.set_next(chain);
        }
        chain = Some(Box::new(handler));
    };

    if complexity.minimum_repeat_char_count.is_some() {
        let handler = ValidateMaximumRepeatedCharHandler::new();

        if chain.is_some() {
            handler.set_next(chain);
        }
        chain = Some(Box::new(handler));
    };

    if chain.is_some() { chain } else { None }
}

// pub async fn get_validator_handlers(complexity: &Complexity) -> Option<Box<dyn Handler>> {
//     if !complexity.enabled {
//         return None;
//     }

//     let mut chain: Option<Box<dyn Handler>> = None;

//     if complexity.minimum_length.is_some() {
//         chain = Some(Box::new(ValidateLowerThanMinimumCharLengthHandler::new()));
//     };

//     if complexity.maximum_length.is_some() {
//         let handler = ValidateBiggerThanMinimumCharLengthHandler::new();

//         if let Some(existing_chain) = chain {
//             handler.set_next(Some(existing_chain));
//         }
//         chain = Some(Box::new(handler));
//     };

//     if complexity.minimum_repeat_char_count.is_some() {
//         let handler = ValidateMinimumRepeatedCharHandler::new();

//         if let Some(existing_chain) = chain {
//             handler.set_next(Some(existing_chain));
//         }
//         chain = Some(Box::new(handler));
//     };

//     if complexity.minimum_repeat_char_count.is_some() {
//         let handler = ValidateMaximumRepeatedCharHandler::new();

//         if let Some(existing_chain) = chain {
//             handler.set_next(Some(existing_chain));
//         }
//         chain = Some(Box::new(handler));
//     };

//     if chain.is_some() { chain } else { None }
// }
