use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateMinCharLengthHandler;

impl ValidateMinCharLengthHandler {
    fn validate(password: &str, min_length: usize) -> Result<(), ValidationError> {
        Self.execute(
            || return password.len() < min_length,
            ValidationError::SequentialChar,
        )
    }
}

impl BasicHandler for ValidateMinCharLengthHandler {}

pub fn is_lower_than_minimum(
    password: &str,
    min_length: &Option<usize>,
) -> Result<(), ValidationError> {
    if let Some(min_length) = min_length {
        return ValidateMinCharLengthHandler::validate(&password, *min_length);
    }

    Ok(())
}
