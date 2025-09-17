use log::warn;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Settings {
    pub port: u16,
    pub split_password_at: u32,
}

impl Settings {
    pub fn build() -> Self {
        let mut port = 8080;
        if let Ok(converted) = std::env::var("PORT")
            && let Ok(p) = converted.parse::<u16>()
        {
            port = p;
        } else {
            warn!(
                "Invalid or missing PORT environment variable, using default value: {}",
                port
            );
        }

        let mut split_password = u32::MAX;
        if let Ok(converted) = std::env::var("SPLIT_PASSWORD_AT")
            && let Ok(s) = converted.parse::<u32>()
        {
            split_password = s;
        } else {
            warn!(
                "Invalid or missing SPLIT_PASSWORD_AT environment variable, using default value: {}",
                split_password
            );
        }

        Self {
            port: port,
            split_password_at: split_password,
        }
    }
}
