use serde::Deserialize;

use crate::application::{
    chains::Handler,
    handlers::chains::{
        max_char_length_handler::MaxCharLengthHandler,
        max_repeated_char_handler::MaxRepeatedCharHandler,
        min_char_length_handler::MinCharLengthHandler,
        min_repeated_char_handler::MinRepeatedCharHandler,
    },
};

#[derive(Deserialize, Clone)]
pub struct Complexity {
    pub enabled: bool,
    pub minimum_length: Option<u16>,
    pub maximum_length: Option<u16>,
    pub minimum_repeat_char_count: Option<u16>,
    pub maximum_repeat_char_count: Option<u16>,
    pub complexity_type: ComplexityType,
    pub identifier: String,
}

impl Complexity {
    pub fn get_handlers(&self) -> Option<Box<dyn Handler>> {
        if !self.enabled {
            return None;
        }

        let mut chain: Option<Box<dyn Handler>> = None;

        if self.minimum_length.is_some() {
            chain = Some(Box::new(MinCharLengthHandler::new(None)));
        };

        if self.maximum_length.is_some() {
            chain = Some(Box::new(MaxCharLengthHandler::new(chain)));
        };

        if self.minimum_repeat_char_count.is_some() {
            chain = Some(Box::new(MinRepeatedCharHandler::new(chain)));
        };

        if self.minimum_repeat_char_count.is_some() {
            chain = Some(Box::new(MaxRepeatedCharHandler::new(chain)));
        };

        if chain.is_some() { chain } else { None }
    }
}

#[derive(Deserialize, Clone)]
pub enum ComplexityType {
    Lowercase(String),
    Uppercase(String),
    Number(String),
    SpecialChar(String),
}

impl ComplexityType {
    pub fn get_value(&self) -> &str {
        match self {
            ComplexityType::Lowercase(char_to_verify) => char_to_verify,
            ComplexityType::Uppercase(char_to_verify) => char_to_verify,
            ComplexityType::Number(char_to_verify) => char_to_verify,
            ComplexityType::SpecialChar(char_to_verify) => char_to_verify,
        }
    }
}
