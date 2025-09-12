use std::collections::HashMap;

use log::warn;

use crate::{
    application::{
        chains::ValidationError,
        services::{
            process_password::process_all_chars,
            validate_service::{get_validators, is_valid_char},
        },
    },
    domain::models::configs::Configs,
};

pub async fn validate_password<S: Into<String>>(
    password: S,
    settings: Configs,
) -> Result<bool, ValidationError> {
    let password = &password.into();

    let password_hash = process_all_chars(password);

    let has_invalid_char = is_valid_char(&password_hash, &settings.invalid_char);

    if has_invalid_char.is_none() {
        return Err(ValidationError::InvalidChar(
            settings.invalid_char.unwrap_or_default(),
        ));
    }

    let validators = get_validators(&settings.complexities[..]).await;

    for valitade in validators {
        valitade.execute(&password_hash[..], complexity)
    }
    validate_max_repeated_char.execute(&password_hash, &settings.complexities[0])
}
