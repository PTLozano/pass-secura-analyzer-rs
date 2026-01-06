use secure_types::SecureString;

use crate::{
    application::services::basics_service::basic_validations,
    domain::{enums::ValidationError, models::config::Config},
};

mod basics_service;
mod handlers_service;
mod process_password;

pub async fn validate_password(
    config: Config,
    password: SecureString,
) -> Result<(), ValidationError> {
    basic_validations(&password, &config)?;

    if let Some(complexities) = &config.complexities {
        handlers_service::custom_validations(password, complexities).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{application::services::validate_password, domain::models::config::Config};
    use secure_types::SecureString;

    #[tokio::test]
    async fn test_password_validate_password_valid() {
        let config = Config::default();
        let password = SecureString::from("Val!dP@s$w0rd1!");
        let result = validate_password(config, password).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_password_no_complexities_validate_password_valid() {
        let config = Config {
            complexities: None,
            ..Config::default()
        };
        let password = SecureString::from("Val!dP@s$w0rd1!");
        let result = validate_password(config, password).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_basic_validation_validate_password_invalid() {
        let config = Config::default();
        let password = SecureString::from("Val!dP@s$w0rd123!");
        let result = validate_password(config, password).await;
        assert!(result.is_err());
    }
}
