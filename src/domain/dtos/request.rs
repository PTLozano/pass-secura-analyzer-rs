use secure_string::SecureString;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
pub struct PasswordValidationRequest {
    pub password: SecureString,
}
