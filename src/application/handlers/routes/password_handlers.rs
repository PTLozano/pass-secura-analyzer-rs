use crate::{
    application::services::validate_password,
    domain::{dtos::response::PasswordValidationResponse, models::config::Config},
};
use axum::{extract::Json, http::StatusCode};
use tracing::info;

use crate::domain::dtos::{request, response};

pub async fn validate(
    Json(payload): Json<request::PasswordValidationRequest>,
) -> (StatusCode, Json<response::PasswordValidationResponse>) {
    let config = Config::load().await;

    let result = validate_password(config, payload.password).await;

    let (is_valid, status_code, message) = match &result {
        Ok(_) => {
            info!("Password is valid");
            (true, StatusCode::OK, None)
        }
        Err(err) => {
            let m = err.to_string();
            info!("Password isn't valid: {}", &m.clone());
            (false, StatusCode::BAD_REQUEST, Some(m))
        }
    };

    (
        status_code,
        Json(PasswordValidationResponse::new(is_valid, message)),
    )
}
