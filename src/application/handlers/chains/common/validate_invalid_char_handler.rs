use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateInvalidCharHandler;

impl ValidateInvalidCharHandler {
    pub fn validate(password: &str, invalid_chars: &str) -> Result<(), ValidationError> {
        Self.execute(
            || !password.chars().any(|c| invalid_chars.contains(c)),
            ValidationError::InvalidChar(invalid_chars.to_owned()),
        )
    }
}

impl BasicHandler for ValidateInvalidCharHandler {}

pub fn has_invalid_char(
    password: &str,
    invalid_char: &Option<String>,
) -> Result<(), ValidationError> {
    if let Some(invalid_char) = invalid_char {
        return ValidateInvalidCharHandler::validate(&password, &invalid_char);
    }

    Ok(())
}
