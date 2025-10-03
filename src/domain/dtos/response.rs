use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PasswordValidationResponse {
    is_valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
}

impl PasswordValidationResponse {
    pub fn new(is_valid: bool, messages: Option<String>) -> Self {
        if is_valid {
            Self::new_with_success(is_valid)
        } else {
            Self::new_with_errors(messages.unwrap_or("error".to_owned()))
        }
    }

    fn new_with_success(is_valid: bool) -> Self {
        Self {
            is_valid,
            message: None,
        }
    }

    fn new_with_errors(errors: String) -> Self {
        Self {
            is_valid: false,
            message: Some(errors),
        }
    }
}
