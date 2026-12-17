use std::env;

pub struct Config {
    pub bind_addr: String,
}

impl Config {
    pub fn from_env() -> Self {
        let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
        Self {
            bind_addr: format!("127.0.0.1:{port}"),
        }
    }
}
