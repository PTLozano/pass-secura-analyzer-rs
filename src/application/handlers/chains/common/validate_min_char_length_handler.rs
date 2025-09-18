use secure_string::SecureString;

use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateMinCharLengthHandler;

impl ValidateMinCharLengthHandler {
    fn validate(password: &SecureString, min_length: u16) -> Result<(), ValidationError> {
        Self.execute(
            || return password.unsecure().len() >= min_length as usize,
            ValidationError::MinimumCharLength(min_length),
        )
    }
}

impl BasicHandler for ValidateMinCharLengthHandler {}

pub fn is_lower_than_minimum(
    password: &SecureString,
    min_length: u16,
) -> Result<(), ValidationError> {
    return ValidateMinCharLengthHandler::validate(&password, min_length);
}
