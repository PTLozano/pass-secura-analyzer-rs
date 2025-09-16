use crate::{
    application::handlers::chains::common::basic_validation::BasicHandler,
    domain::enums::ValidationError,
};

pub struct ValidateSequentialCharHandler;

impl ValidateSequentialCharHandler {
    fn validate(password: &str, max_sequential: u8) -> Result<(), ValidationError> {
        Self.execute(
            || {
                if password.len() < 2 {
                    return true;
                }

                let max_sequential = max_sequential - 1;

                let mut count = 1;
                let password_chars = password.chars().collect::<Vec<char>>();
                let mut previous = &password_chars[0];

                for current in password_chars[1..].iter() {
                    if (*previous as u32) + 1 == (*current as u32) {
                        count = count + 1;
                    } else {
                        count = 1;
                    }

                    if count == max_sequential - 1 {
                        return false;
                    }

                    previous = current;
                }

                return true;
            },
            ValidationError::SequentialChar,
        )
    }
}

impl BasicHandler for ValidateSequentialCharHandler {}

pub fn has_sequential_char(
    password: &str,
    max_sequential: &Option<u8>,
) -> Result<(), ValidationError> {
    if let Some(max_sequential) = max_sequential {
        return ValidateSequentialCharHandler::validate(&password, *max_sequential);
    }

    Ok(())
}
