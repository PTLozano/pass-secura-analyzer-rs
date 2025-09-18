use secure_string::SecureString;

use crate::{
    application::{
        chains::Handler,
        handlers::chains::{
            validate_max_char_length_handler::ValidateBiggerThanMinimumCharLengthHandler,
            validate_max_repeated_char_handler::ValidateMaximumRepeatedCharHandler,
            validate_min_char_length_handler::ValidateLowerThanMinimumCharLengthHandler,
            validate_min_repeated_char_handler::ValidateMinimumRepeatedCharHandler,
        },
        services::process_password::process_chars,
    },
    domain::{enums::ValidationError, models::complexity::Complexity},
};

pub async fn custom_validations(
    password: SecureString,
    complexities: &[Complexity],
) -> Result<(), ValidationError> {
    for complexity in complexities {
        let validators = get_validator_handlers(&complexity).await;

        if validators.is_none() {
            continue;
        }

        let password_hash = process_chars(password.clone(), &complexity);

        let mut validate = validators.unwrap();

        let result = validate.execute(&password_hash, &complexity);

        if result.is_err() {
            return result;
        };
    }

    Ok(())
}

async fn get_validator_handlers(complexity: &Complexity) -> Option<Box<dyn Handler>> {
    if !complexity.enabled {
        return None;
    }

    let mut chain: Option<Box<dyn Handler>> = None;

    if complexity.minimum_length.is_some() {
        chain = Some(Box::new(ValidateLowerThanMinimumCharLengthHandler::new(
            None,
        )));
    };

    if complexity.maximum_length.is_some() {
        chain = Some(Box::new(ValidateBiggerThanMinimumCharLengthHandler::new(
            chain,
        )));
    };

    if complexity.minimum_repeat_char_count.is_some() {
        chain = Some(Box::new(ValidateMinimumRepeatedCharHandler::new(chain)));
    };

    if complexity.minimum_repeat_char_count.is_some() {
        chain = Some(Box::new(ValidateMaximumRepeatedCharHandler::new(chain)));
    };

    if chain.is_some() { chain } else { None }
}
