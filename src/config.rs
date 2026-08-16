use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub url: String,
    pub bind_addr: String,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let url = env::var("DOCMOST_URL")
            .map_err(|_| "DOCMOST_URL is required (e.g. https://docs.example.com)".to_string())?;
        let url = url.trim_end_matches('/').to_string();
        let host = env::var("DOCMOST_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("DOCMOST_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8080);
        let bind_addr = format!("{host}:{port}");
        Ok(Self { url, bind_addr })
    }
}
