use fluent_templates::Loader;
use pass_secura_analyzer::{
    build_app,
    domain::models::settings::{self, LOCALES},
};
use tracing::info;

pub mod application;
pub mod domain;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let settings = settings::get_app_settings().await;

    println!("{}", LOCALES.lookup(&settings.lang, "hello-world"));

    let bind = format!("{}:{}", settings.host, settings.port);

    info!("Starting server on http://{}", bind);

    let app = build_app();

    let listener = tokio::net::TcpListener::bind(bind).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
