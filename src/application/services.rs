use std::collections::HashMap;

use crate::{
    application::{
        chains::{
            ValidationError, common::validate_invalid_char_handler::ValidateInvalidCharHandler,
        },
        services::process_password::process_all_chars,
    },
    domain::models::{complexity::Complexity, configs::Configs},
};

mod process_password;
mod validate_service;

pub async fn validate_password<S: Into<String>>(
    password: S,
    settings: Configs,
) -> Result<(), ValidationError> {
    let password = &password.into();

    let password_hash = process_all_chars(&password);

    let validation_chars = has_invalid_char(&password, &settings.invalid_char);

    if validation_chars.is_err() {
        return validation_chars;
    }

    check_validations(&settings.complexities, &password_hash).await
}

fn has_invalid_char(password: &str, invalid_char: &Option<String>) -> Result<(), ValidationError> {
    if let Some(invalid_char) = invalid_char {
        let result = ValidateInvalidCharHandler::validate(&password, &invalid_char);
        if result.is_err() {
            return result;
        }
    }
    Ok(())
}

async fn check_validations(
    complexities: &[Complexity],
    password_hash: &HashMap<char, u16>,
) -> Result<(), ValidationError> {
    for complexity in complexities {
        let validators = validate_service::get_validator_handlers(&complexity).await;

        if validators.is_none() {
            continue;
        }

        let mut validate = validators.unwrap();

        let result = validate.execute(&password_hash, &complexity);

        if result.is_err() {
            return result;
        };
    }

    Ok(())
}
