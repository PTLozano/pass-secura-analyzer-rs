use secure_types::SecureString;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct PasswordValidationRequest {
    pub password: SecureString,
}
