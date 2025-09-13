use crate::application::chains::{ValidationError, common::basic_validation::BasicHandler};

pub struct ValidateInvalidCharHandler;

impl ValidateInvalidCharHandler {
    pub fn validate(password: &str, invalid_chars: &str) -> Result<(), ValidationError> {
        Self.execute(
            || !password.chars().any(|c| invalid_chars.contains(c)),
            // || invalid_chars.chars().any(|c| password.contains(c)),
            ValidationError::InvalidChar(invalid_chars.to_owned()),
        )
    }
}

impl BasicHandler for ValidateInvalidCharHandler {}
