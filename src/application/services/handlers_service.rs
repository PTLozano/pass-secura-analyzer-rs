use secure_types::SecureString;

use crate::{
    application::services::process_password::process_chars,
    domain::{enums::ValidationError, models::complexity::Complexity},
};

pub async fn custom_validations(
    password: SecureString,
    complexities: &[Complexity],
) -> Result<(), ValidationError> {
    for complexity in complexities {
        let handlers = complexity.get_handlers();

        if let Some(mut validate) = handlers {
            let password_hash = process_chars(password.clone(), complexity);

            validate.execute(&password_hash, complexity)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::enums::ValidationError;
    use crate::domain::models::complexity::Complexity;
    use crate::domain::models::complexity::ComplexityType;
    use secure_types::SecureString;

    #[tokio::test]
    async fn test_custom_validations() {
        let complexity = Complexity {
            enabled: true,
            minimum_length: None,
            maximum_length: None,
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
            complexity_type: ComplexityType::Lowercase("abcdefghijklmnopqrstuvwxyz".to_string()),
            identifier: "lowercase".to_string(),
        };

        let password = SecureString::from("eababcdcdeABC123!@#");
        let complexities = vec![complexity];
        let result = custom_validations(password, &complexities).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_custom_validations_no_complexities() {
        let password = SecureString::from("eababcdcdeABC123!@#");
        let complexities: Vec<Complexity> = vec![];
        let result = custom_validations(password, &complexities).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_custom_validations_invalid() {
        let complexity = Complexity {
            enabled: true,
            minimum_length: Some(10),
            maximum_length: None,
            minimum_repeat_char_count: None,
            maximum_repeat_char_count: None,
            complexity_type: ComplexityType::Lowercase("abcdefghijklmnopqrstuvwxyz".to_string()),
            identifier: "lowercase".to_string(),
        };
        let password = SecureString::from("abc");
        let complexities = vec![complexity];
        let result = custom_validations(password, &complexities).await;
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            ValidationError::ComplexityMinCharLength("lowercase".to_string(), 10)
        );
    }
}
