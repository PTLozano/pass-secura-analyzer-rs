use crate::application::handlers::routes::password_handlers;
use axum::{Router, routing::post};

pub mod application;
pub mod domain;

pub fn build_app() -> Router {
    Router::new().route("/validate", post(password_handlers::validate))
}
