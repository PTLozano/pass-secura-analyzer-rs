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
