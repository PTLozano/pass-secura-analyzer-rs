use crate::domain::models::config::Config;
use crate::{
    application::services::validate_password, domain::dtos::response::PasswordValidationResponse,
};
use axum::{extract::Json, http::StatusCode};
use tracing::info;

use crate::domain::dtos::{request, response};

pub async fn validate(
    Json(payload): Json<request::PasswordValidationRequest>,
) -> (StatusCode, Json<response::PasswordValidationResponse>) {
    let config: Config = Config::default();

    let result = validate_password(config, payload.password).await;

    let mut is_valid = true;
    let mut status_code = StatusCode::OK;
    let mut message = None;

    if let Err(err) = &result {
        is_valid = false;
        status_code = StatusCode::BAD_REQUEST;
        message = Some(err.to_string());
        info!(
            "Password isn't valid: {}",
            &message.clone().unwrap_or("error unknown".to_owned())
        );
    } else {
        info!("Password is valid");
    }

    (
        status_code,
        Json(PasswordValidationResponse::new(is_valid, message)),
    )
}
