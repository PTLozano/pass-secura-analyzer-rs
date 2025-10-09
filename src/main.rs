use cryptovault_analyzer::build_app;
use tracing::info;

use crate::domain::models::settings::Settings;

pub mod application;
pub mod domain;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let settings = Settings::build();

    let bind = format!("{}:{}", settings.host, settings.port);

    info!("Starting server on http://{}", bind);

    let app = build_app();

    let listener = tokio::net::TcpListener::bind(bind).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
