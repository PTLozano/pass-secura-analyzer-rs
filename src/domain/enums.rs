use std::{borrow::Cow, collections::HashMap, fmt::Display};

use fluent_templates::Loader;

use crate::domain::models::settings::{self, LOCALES};

#[derive(Debug, PartialEq)]
pub enum ValidationError {
    BlackList,
    SequentialChar,
    InvalidChar(String),
    MaximumCharLength(u16),
    MinimumCharLength(u16),
    ComplexityMaxCharLength(String, u16),
    ComplexityMaxRepeatedCharLength(String, u16),
    ComplexityMinCharLength(String, u16),
    ComplexityMinRepeatedCharLength(String, u16),
}

impl Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let lang = settings::get_lang();
        let msg = match self {
            ValidationError::BlackList => LOCALES.lookup(&lang, "error-black-list"),
            ValidationError::SequentialChar => LOCALES.lookup(&lang, "error-sequential-char"),
            ValidationError::InvalidChar(value) => LOCALES.lookup_with_args(
                &lang,
                "error-invalid-char",
                &HashMap::from([(Cow::Borrowed("value"), value.into())]),
            ),
            ValidationError::MaximumCharLength(value) => LOCALES.lookup_with_args(
                &lang,
                "error-maximum-char-length",
                &HashMap::from([(Cow::Borrowed("value"), value.into())]),
            ),
            ValidationError::MinimumCharLength(value) => LOCALES.lookup_with_args(
                &lang,
                "error-minimum-char-length",
                &HashMap::from([(Cow::Borrowed("value"), value.into())]),
            ),
            ValidationError::ComplexityMaxCharLength(identifier, value) => LOCALES
                .lookup_with_args(
                    &lang,
                    "error-complexity-max-char-length",
                    &HashMap::from([
                        (Cow::Borrowed("identifier"), identifier.into()),
                        (Cow::Borrowed("value"), value.into()),
                    ]),
                ),
            ValidationError::ComplexityMaxRepeatedCharLength(identifier, value) => LOCALES
                .lookup_with_args(
                    &lang,
                    "error-complexity-max-repeated-char-length",
                    &HashMap::from([
                        (Cow::Borrowed("identifier"), identifier.into()),
                        (Cow::Borrowed("value"), value.into()),
                    ]),
                ),
            ValidationError::ComplexityMinCharLength(identifier, value) => LOCALES
                .lookup_with_args(
                    &lang,
                    "error-complexity-min-char-length",
                    &HashMap::from([
                        (Cow::Borrowed("identifier"), identifier.into()),
                        (Cow::Borrowed("value"), value.into()),
                    ]),
                ),
            ValidationError::ComplexityMinRepeatedCharLength(identifier, value) => LOCALES
                .lookup_with_args(
                    &lang,
                    "error-complexity-min-repeated-char-length",
                    &HashMap::from([
                        (Cow::Borrowed("identifier"), identifier.into()),
                        (Cow::Borrowed("value"), value.into()),
                    ]),
                ),
        };

        write!(f, "{}", msg)
    }
}
