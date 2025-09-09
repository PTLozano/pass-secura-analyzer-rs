use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct PasswordValidationRequest {
    pub password: String,
}
