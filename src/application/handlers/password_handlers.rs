use crate::domain::dtos::response::PasswordValidationResponse;
use axum::{extract::Json, http::StatusCode};
use log::info;

use crate::application::services::validate_services;
use crate::domain::dtos::{request, response};

pub async fn validate(
    Json(payload): Json<request::PasswordValidationRequest>,
) -> (StatusCode, Json<response::PasswordValidationResponse>) {
    let (is_valid, message) =
        validate_services::validate_password(&payload.password.to_owned()).await;

    let message = message.unwrap_or("is invalid".to_owned());

    let status_code = if is_valid {
        info!("Workout create successfully");
        StatusCode::OK
    } else {
        info!("Workout wasn't created");
        StatusCode::BAD_REQUEST
    };

    (
        status_code,
        Json(PasswordValidationResponse::new(
            is_valid,
            Some(vec![message]),
        )),
    )
}
