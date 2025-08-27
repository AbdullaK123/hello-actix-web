use dotenvy::dotenv;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Settings {
    pub database_url: String,
    pub secret_key: String,
    pub jwt_expire_time: u64,

    #[serde(default = "default_port")]
    pub port: u16,

    #[serde(default = "default_host")]
    pub host: String 
}

fn default_port() -> u16 {
    8080
}

fn default_host() -> String {
    "127.0.0.1".to_string()
}

pub fn get_settings() -> Result<Settings, serde_env::Error> {
    dotenvy::dotenv().ok();
    serde_env::from_env()
}