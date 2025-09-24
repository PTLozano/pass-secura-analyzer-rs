use secure_types::SecureString;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct PasswordValidationRequest {
    pub password: SecureString,
}
