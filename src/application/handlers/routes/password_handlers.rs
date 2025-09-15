use crate::domain::models::config::Config;
use crate::{
    application::services::validate_password, domain::dtos::response::PasswordValidationResponse,
};
use axum::{extract::Json, http::StatusCode};
use log::info;

use crate::domain::dtos::{request, response};

pub async fn validate(
    Json(payload): Json<request::PasswordValidationRequest>,
) -> (StatusCode, Json<response::PasswordValidationResponse>) {
    let config: Config = Config::default();

    let password = payload.password.to_owned();

    let result = validate_password(config, password).await;

    let mut is_valid = true;
    let mut status_code = StatusCode::OK;
    let mut message = None;
    if result.is_ok() {
        info!("Password is valid");
    } else {
        is_valid = false;
        status_code = StatusCode::BAD_REQUEST;
        message = Some(result.unwrap_err().to_string());
        info!(
            "Password isn't valid: {}",
            &message.clone().unwrap_or("error unknown".to_owned())
        );
    };

    (
        status_code,
        Json(PasswordValidationResponse::new(is_valid, message)),
    )
}
