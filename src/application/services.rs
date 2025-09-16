use crate::{
    application::services::validate_basic_service::basic_validations,
    domain::{enums::ValidationError, models::config::Config},
};

mod process_password;
mod validate_basic_service;
mod validate_handler_service;

pub async fn validate_password<S: Into<String>>(
    config: Config,
    password: S,
) -> Result<(), ValidationError> {
    let password = &password.into();

    let validation_chars = basic_validations(&config, &password);

    if validation_chars.is_err() {
        return validation_chars;
    }

    if config.complexities.is_none() {
        return Ok(());
    }

    validate_handler_service::custom_validations(&password, &config.complexities.unwrap()).await
}
