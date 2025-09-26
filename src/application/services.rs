use secure_types::SecureString;

use crate::{
    application::services::validate_basic_service::basic_validations,
    domain::{enums::ValidationError, models::config::Config},
};

mod process_password;
mod validate_basic_service;
mod validate_handler_service;

pub async fn validate_password(
    config: Config,
    password: SecureString,
) -> Result<(), ValidationError> {
    basic_validations(&password, &config)?;

    if config.complexities.is_none() {
        return Ok(());
    }

    validate_handler_service::custom_validations(password, &config.complexities.unwrap()).await
}
