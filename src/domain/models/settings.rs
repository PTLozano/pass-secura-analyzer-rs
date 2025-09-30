use serde::Deserialize;
use tracing::trace;

#[derive(Deserialize, Clone)]
pub struct Settings {
    pub port: u16,
}

impl Settings {
    pub fn build() -> Self {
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

        Self { port }
    }
}
