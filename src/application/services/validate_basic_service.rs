use secure_types::SecureString;

use crate::{
    application::handlers::chains::common::{
        validate_black_list_password_handler::is_forbidden_password,
        validate_invalid_char_handler::has_invalid_char,
        validate_max_char_length_handler::is_bigger_than_maximum,
        validate_min_char_length_handler::is_lower_than_minimum,
        validate_sequential_char_handler::has_sequential_char,
    },
    domain::{enums::ValidationError, models::config::Config},
};

pub fn basic_validations(password: &SecureString, config: &Config) -> Result<(), ValidationError> {
    is_lower_than_minimum(password, config.minimum_length)?;

    is_bigger_than_maximum(password, &config.maximum_length)?;

    has_invalid_char(password, &config.invalid_char)?;

    is_forbidden_password(password, &config.black_list_passwords)?;

    has_sequential_char(password, &config.max_sequence_chars)?;

    Ok(())
}
