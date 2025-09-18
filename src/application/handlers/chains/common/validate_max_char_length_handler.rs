use secure_string::SecureString;

use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateMaxCharLengthHandler;

impl ValidateMaxCharLengthHandler {
    fn validate(password: &SecureString, max_length: u16) -> Result<(), ValidationError> {
        Self.execute(
            || return password.unsecure().len() <= max_length as usize,
            ValidationError::MaximumCharLength(max_length),
        )
    }
}

impl BasicHandler for ValidateMaxCharLengthHandler {}

pub fn is_bigger_than_maximum(
    password: &SecureString,
    max_length: &Option<u16>,
) -> Result<(), ValidationError> {
    if let Some(max_length) = max_length {
        return ValidateMaxCharLengthHandler::validate(&password, *max_length);
    }

    Ok(())
}
