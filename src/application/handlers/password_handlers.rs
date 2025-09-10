use crate::domain::dtos::response::PasswordValidationResponse;
use crate::domain::models::complexity::Complexity;
use crate::domain::models::settings::Settings;
use axum::{extract::Json, http::StatusCode};
use log::info;

use crate::application::services::validate_service;
use crate::domain::dtos::{request, response};

pub async fn validate(
    Json(payload): Json<request::PasswordValidationRequest>,
) -> (StatusCode, Json<response::PasswordValidationResponse>) {
    let settings: Settings = Settings {
        invalid_char: Some("˜`".to_owned()),
        complexities: vec![
            Complexity {
                enabled: true,
                minimum_length: Some(8),
                minimum_repeat_char_count: Some(1),
                maximum_length: Some(16),
                maximum_repeat_char_count: Some(2),
                identifier: "números".to_string(),
                // characters: "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()"
                characters: "0123456789".to_string(),
            },
            Complexity {
                enabled: true,
                minimum_length: Some(8),
                minimum_repeat_char_count: Some(1),
                maximum_length: Some(16),
                maximum_repeat_char_count: Some(2),
                identifier: "letras minúsculas".to_string(),
                // characters: "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()"
                characters: "abcdefghijklmnopqrstuvwxyz".to_string(),
            },
        ],
    };

    let result = validate_service::validate_password(&payload.password.to_owned(), settings).await;

    let (is_valid, status_code, message) = if result.is_ok() {
        info!("Workout create successfully");
        (true, StatusCode::OK, None)
    } else {
        let message = result.unwrap_err();
        info!("Workout wasn't created: {}", &message);
        (
            false,
            StatusCode::BAD_REQUEST,
            Some(vec![message.to_string()]),
        )
    };

    (
        status_code,
        Json(PasswordValidationResponse::new(is_valid, message)),
    )
}
