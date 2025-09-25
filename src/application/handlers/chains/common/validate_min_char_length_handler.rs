use secure_types::SecureString;

use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateMinCharLengthHandler;

impl ValidateMinCharLengthHandler {
    fn validate(password: &SecureString, min_length: u16) -> Result<(), ValidationError> {
        Self.execute(
            || password.char_len() >= min_length as usize,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_lower_than_minimum() {
        let password = SecureString::from("short");
        let min_length = 10;
        let result = is_lower_than_minimum(&password, min_length);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ValidationError::MinimumCharLength(10));
        let password2 = SecureString::from("validPassword");
        let result2 = is_lower_than_minimum(&password2, min_length);
        assert!(result2.is_ok());
    }
}
