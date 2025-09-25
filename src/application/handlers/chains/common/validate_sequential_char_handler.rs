use secure_types::SecureString;

use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateSequentialCharHandler;

impl ValidateSequentialCharHandler {
    fn validate(password: &SecureString, max_sequential: u8) -> Result<(), ValidationError> {
        Self.execute(
            || {
                if password.char_len() < 2 {
                    return true;
                }

                let mut count = 1;
                password.unlock_str(|unsecure| {
                    let password_chars = unsecure.chars().collect::<Vec<char>>();
                    let mut previous = &password_chars[0];

                    for current in password_chars[1..].iter() {
                        if (*previous as u32) + 1 == (*current as u32) {
                            count = count + 1;
                        } else {
                            count = 1;
                        }

                        if count == max_sequential {
                            return false;
                        }

                        previous = current;
                    }

                    true
                })
            },
            ValidationError::SequentialChar,
        )
    }
}

impl BasicHandler for ValidateSequentialCharHandler {}

pub fn has_sequential_char(
    password: &SecureString,
    max_sequential: &Option<u8>,
) -> Result<(), ValidationError> {
    if let Some(max_sequential) = max_sequential {
        return ValidateSequentialCharHandler::validate(&password, *max_sequential);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_sequential_char() {
        let password = SecureString::from("abcde12345");
        let max_sequential = Some(4);
        let result = has_sequential_char(&password, &max_sequential);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ValidationError::SequentialChar);
        let password2 = SecureString::from("a1b2c3d4");
        let result2 = has_sequential_char(&password2, &max_sequential);
        assert!(result2.is_ok());
        let result3 = has_sequential_char(&password2, &None);
        assert!(result3.is_ok());
    }
}
