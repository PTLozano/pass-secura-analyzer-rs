use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateMinCharLengthHandler;

impl ValidateMinCharLengthHandler {
    fn validate(password: &str, min_length: u16) -> Result<(), ValidationError> {
        Self.execute(
            || return password.len() as u16 >= min_length,
            ValidationError::MinimumCharLength(min_length),
        )
    }
}

impl BasicHandler for ValidateMinCharLengthHandler {}

pub fn is_lower_than_minimum(password: &str, min_length: u16) -> Result<(), ValidationError> {
    return ValidateMinCharLengthHandler::validate(&password, min_length);
}
