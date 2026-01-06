use secure_types::SecureString;

use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateInvalidCharHandler;

impl ValidateInvalidCharHandler {
    pub fn validate(password: &SecureString, invalid_chars: &str) -> Result<(), ValidationError> {
        Self.execute(
            || !password.unlock_str(|unsecure| unsecure.chars().any(|c| invalid_chars.contains(c))),
            ValidationError::InvalidChar(invalid_chars.to_owned()),
        )
    }
}

impl BasicHandler for ValidateInvalidCharHandler {}

pub fn has_invalid_char(
    password: &SecureString,
    invalid_char: &Option<String>,
) -> Result<(), ValidationError> {
    if let Some(invalid_char) = invalid_char {
        return ValidateInvalidCharHandler::validate(password, invalid_char);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_invalid_char() {
        let password = SecureString::from("invalidPassword!");
        let invalid_chars = Some("!@#$".to_string());
        let result = has_invalid_char(&password, &invalid_chars);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            ValidationError::InvalidChar("!@#$".to_string())
        );

        let password2 = SecureString::from("validPassword");
        let result2 = has_invalid_char(&password2, &invalid_chars);
        assert!(result2.is_ok());

        let result3 = has_invalid_char(&password2, &None);
        assert!(result3.is_ok());
    }
}
