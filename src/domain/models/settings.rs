use serde::Deserialize;
use tracing::trace;

#[derive(Deserialize, Clone)]
pub struct Settings {
    pub host: String,
    pub port: u16,
}

impl Settings {
    pub fn build() -> Self {
        let mut host = "0.0.0.0".to_owned();
        if let Ok(converted) = std::env::var("HOST") {
            host = converted;
        } else {
            trace!(
                "Invalid or missing HOST environment variable, using default value: {}",
                host
            );
        }

        let mut port = 8080;
        if let Ok(converted) = std::env::var("PORT")
            && let Ok(p) = converted.parse::<u16>()
        {
            port = p;
        } else {
            trace!(
                "Invalid or missing PORT environment variable, using default value: {}",
                port
            );
        }

        Self { host, port }
    }
}
