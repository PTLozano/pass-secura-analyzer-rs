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

    if config.complexities.is_none() {
        return Ok(());
    }

    handlers_service::custom_validations(password, &config.complexities.unwrap()).await
}
