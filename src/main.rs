use axum::{Router, routing::post};
use log::info;

use crate::{application::handlers::routes::password_handlers, domain::models::settings::Settings};

pub mod application;
pub mod domain;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let settings = Settings::build();

    let bind = format!("0.0.0.0:{}", settings.port);

    let app = Router::new().route("/api/password/validate", post(password_handlers::validate));

    info!("Starting server on http://{}", bind);

    // run our app with hyper, listening globally on port 5002
    let listener = tokio::net::TcpListener::bind(bind).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
