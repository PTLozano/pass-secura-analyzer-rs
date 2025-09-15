use axum::{Router, routing::post};
use log::info;

use crate::application::handlers::routes::password_handlers;

pub mod application;
pub mod domain;

const APP_BIND: &str = "0.0.0.0:5002";

#[tokio::main]
async fn main() {
    // initialize tracing
    tracing_subscriber::fmt::init();

    // build our application with a route
    let app = Router::new().route("/api/password/validate", post(password_handlers::validate));

    info!("Starting server on http://{APP_BIND}");

    // run our app with hyper, listening globally on port 5002
    let listener = tokio::net::TcpListener::bind(APP_BIND).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
