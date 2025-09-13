use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Settings {
    pub split_password_at: Option<u32>,
}
