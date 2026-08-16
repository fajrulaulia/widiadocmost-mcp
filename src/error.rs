use std::fmt;

#[derive(Debug)]
pub enum AppError {
    Http(reqwest::Error),
    Json(serde_json::Error),
    Io(std::io::Error),
    Auth(String),
    Api { status: u16, body: String },
    Msg(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http(e) => write!(f, "http error: {e}"),
            Self::Json(e) => write!(f, "json error: {e}"),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::Auth(e) => write!(f, "auth error: {e}"),
            Self::Api { status, body } => write!(f, "api error {status}: {body}"),
            Self::Msg(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        Self::Http(e)
    }
}
impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}
impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<String> for AppError {
    fn from(e: String) -> Self {
        Self::Msg(e)
    }
}
impl From<&str> for AppError {
    fn from(e: &str) -> Self {
        Self::Msg(e.to_string())
    }
}
