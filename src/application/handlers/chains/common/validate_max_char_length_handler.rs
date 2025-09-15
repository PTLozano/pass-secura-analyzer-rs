use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateMaxCharLengthHandler;

impl ValidateMaxCharLengthHandler {
    fn validate(password: &str, max_length: usize) -> Result<(), ValidationError> {
        Self.execute(
            || return password.len() > max_length,
            ValidationError::SequentialChar,
        )
    }
}

impl BasicHandler for ValidateMaxCharLengthHandler {}

pub fn is_bigger_than_maximum(
    password: &str,
    max_length: &Option<usize>,
) -> Result<(), ValidationError> {
    if let Some(max_length) = max_length {
        return ValidateMaxCharLengthHandler::validate(&password, *max_length);
    }

    Ok(())
}
