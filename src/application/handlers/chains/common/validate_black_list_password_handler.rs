use secure_types::SecureString;

use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateBlackListPasswordHandler;

impl ValidateBlackListPasswordHandler {
    pub fn validate(
        password: &SecureString,
        invalid_password: &[String],
    ) -> Result<(), ValidationError> {
        Self.execute(
            || {
                password.unlock_str(|unsecure| {
                    !invalid_password
                        .iter()
                        .any(|e| e.to_ascii_lowercase() == unsecure.to_ascii_lowercase())
                })
            },
            ValidationError::BlackList,
        )
    }
}

impl BasicHandler for ValidateBlackListPasswordHandler {}

pub fn is_forbidden_password(
    password: &SecureString,
    password_list: &Option<Vec<String>>,
) -> Result<(), ValidationError> {
    if let Some(password_list) = password_list {
        return ValidateBlackListPasswordHandler::validate(&password, password_list);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_forbidden_password() {
        let password = SecureString::from("password123");
        let black_list = Some(vec![
            "123456".to_string(),
            "password".to_string(),
            "password123".to_string(),
        ]);

        let result = is_forbidden_password(&password, &black_list);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ValidationError::BlackList);

        let password2 = SecureString::from("uniquePassword!");
        let result2 = is_forbidden_password(&password2, &black_list);
        assert!(result2.is_ok());

        let result3 = is_forbidden_password(&password2, &None);
        assert!(result3.is_ok());
    }
}
