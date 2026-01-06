use secure_types::SecureString;

use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateMaxCharLengthHandler;

impl ValidateMaxCharLengthHandler {
    fn validate(password: &SecureString, max_length: u16) -> Result<(), ValidationError> {
        Self.execute(
            || password.char_len() <= max_length as usize,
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
        return ValidateMaxCharLengthHandler::validate(password, *max_length);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_bigger_than_maximum() {
        let password = SecureString::from("invalidPassword");
        let max_length = Some(10);
        let result = is_bigger_than_maximum(&password, &max_length);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ValidationError::MaximumCharLength(10));

        let password2 = SecureString::from("short");
        let result2 = is_bigger_than_maximum(&password2, &max_length);
        assert!(result2.is_ok());

        let result3 = is_bigger_than_maximum(&password2, &None);
        assert!(result3.is_ok());
    }
}
