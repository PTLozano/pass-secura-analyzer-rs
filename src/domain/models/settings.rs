use std::sync::{Arc, RwLock};

use fluent_templates::{LanguageIdentifier, static_loader};
use once_cell::sync::Lazy;
use serde::Deserialize;
use tracing::trace;

static_loader! {
    pub static LOCALES = {
        locales: "./locales",
        fallback_language: "en-US"
    };
}

#[derive(Deserialize, Clone)]
pub struct AppSettings {
    pub host: String,
    pub port: u16,
    pub lang: LanguageIdentifier,
}

pub static CONFIG: Lazy<Arc<RwLock<AppSettings>>> =
    Lazy::new(|| Arc::new(RwLock::new(AppSettings::build())));

pub async fn get_app_settings() -> AppSettings {
    CONFIG.read().unwrap().clone()
}

pub fn get_lang() -> LanguageIdentifier {
    CONFIG.read().unwrap().lang.clone()
}

impl AppSettings {
    fn build() -> Self {
        let host = Self::get_env_string("HOST", "0.0.0.0");

        let port = Self::get_env_u16("PORT", 8080);

        let lang = Self::get_env_string("LANG", "en-US")
            .parse()
            .unwrap_or("en-US".parse().unwrap());

        Self { host, port, lang }
    }

    fn get_env_string(env_name: &str, default_value: &str) -> String {
        let mut value = default_value.to_owned();
        if let Ok(converted) = std::env::var(env_name) {
            value = converted;
        } else {
            trace!(
                "Invalid or missing {} environment variable, using default value: {}",
                env_name, value,
            );
        }

        value
    }

    fn get_env_u16(env_name: &str, default_value: u16) -> u16 {
        let mut value = default_value.to_owned();
        if let Ok(converted) = std::env::var(env_name)
            && let Ok(p) = converted.parse::<u16>()
        {
            value = p;
        } else {
            trace!(
                "Invalid or missing {} environment variable, using default value: {}",
                env_name, value,
            );
        }

        value
    }
}
