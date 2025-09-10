use std::collections::HashMap;

use log::warn;

use crate::{
    application::{
        chains::{
            Handler, ValidationError,
            validate_max_char_length_handler::ValidateBiggerThanMinimumCharLengthHandler,
            validate_max_repeated_char_handler::ValidateMaximumRepeatedCharHandler,
            validate_min_char_length_handler::ValidateLowerThanMinimumCharLengthHandler,
            validate_min_repeated_char_handler::ValidateMinimumRepeatedCharHandler,
        },
        services::process_password::{process_all_chars, process_chars},
    },
    domain::models::settings::Settings,
};

pub async fn validate_password<S: Into<String>>(
    password: S,
    settings: Settings,
) -> Result<bool, ValidationError> {
    let password = &password.into();

    let password_hash = process_all_chars(password);

    let has_invalid_char = is_valid_char(&password_hash, &settings.invalid_char);

    if has_invalid_char.is_none() {
        return Err(ValidationError::InvalidChar(
            settings.invalid_char.unwrap_or_default(),
        ));
    }

    let validate_min_char = ValidateLowerThanMinimumCharLengthHandler::new();
    let validate_max_char = ValidateBiggerThanMinimumCharLengthHandler::set_next(validate_min_char);
    let validate_min_repeated_char =
        ValidateMinimumRepeatedCharHandler::set_next(validate_max_char);
    let mut validate_max_repeated_char =
        ValidateMaximumRepeatedCharHandler::set_next(validate_min_repeated_char);

    validate_max_repeated_char.execute(&password_hash, &settings.complexities[0])
}

fn is_valid_char(password_hash: &HashMap<char, u16>, invalid_chars: &Option<String>) -> Option<()> {
    if let Some(invalid_char) = invalid_chars {
        let has_invalid_char = invalid_char.chars().any(|c| password_hash.contains_key(&c));

        if has_invalid_char {
            return None;
        }
    }

    Some(())
}
