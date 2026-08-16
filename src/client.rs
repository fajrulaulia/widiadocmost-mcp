use crate::auth::{Credentials, Session};
use crate::config::Config;
use crate::error::AppError;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

const API_PREFIX: &str = "/api";

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base: String,
    sessions: Arc<Mutex<HashMap<String, Session>>>,
}

impl Client {
    pub fn new(cfg: &Config) -> Result<Self, AppError> {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()?;
        Ok(Self {
            http,
            base: cfg.url.trim_end_matches('/').to_string(),
            sessions: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    async fn session_for(&self, creds: &Credentials) -> Session {
        let mut map = self.sessions.lock().await;
        if let Some(s) = map.get(&creds.email) {
            if s.url == self.base {
                return s.clone();
            }
        }
        let session = Session::new(self.base.clone(), &creds.email, false);
        map.insert(creds.email.clone(), session.clone());
        session
    }

    async fn auth_header(&self, creds: &Credentials) -> Result<String, AppError> {
        let mut session = self.session_for(creds).await;
        let token = session.ensure_token(&self.http, creds).await?;
        Ok(format!("Bearer {token}"))
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}{}{}", self.base, API_PREFIX, path)
    }

    pub async fn post_json(
        &self,
        path: &str,
        body: Value,
        creds: &Credentials,
    ) -> Result<Value, AppError> {
        let url = self.endpoint(path);
        let mut attempt = 0;
        loop {
            let auth = self.auth_header(creds).await?;
            let resp = self
                .http
                .post(&url)
                .header(reqwest::header::AUTHORIZATION, &auth)
                .json(&body)
                .send()
                .await?;
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();

            if status == reqwest::StatusCode::UNAUTHORIZED && attempt == 0 {
                self.sessions.lock().await.get_mut(&creds.email).map(|s| s.clear());
                attempt = 1;
                continue;
            }
            if status.is_success() {
                return Ok(serde_json::from_str(&text).unwrap_or(Value::Null));
            }
            if retryable(status) && attempt < 3 {
                attempt += 1;
                tokio::time::sleep(std::time::Duration::from_millis(500 * attempt as u64)).await;
                continue;
            }
            return Err(AppError::Api {
                status: status.as_u16(),
                body: text,
            });
        }
    }

    pub async fn post_multipart(
        &self,
        path: &str,
        fields: Vec<(String, String)>,
        file: Option<(String, String, Vec<u8>, String)>,
        creds: &Credentials,
    ) -> Result<Value, AppError> {
        let url = self.endpoint(path);
        let mut attempt = 0;
        loop {
            let mut form = reqwest::multipart::Form::new();
            for (k, v) in &fields {
                form = form.text(k.clone(), v.clone());
            }
            if let Some((name, file_name, bytes, mime)) = &file {
                let part = reqwest::multipart::Part::bytes(bytes.clone())
                    .file_name(file_name.clone())
                    .mime_str(mime)?;
                form = form.part(name.clone(), part);
            }
            let auth = self.auth_header(creds).await?;
            let resp = self
                .http
                .post(&url)
                .header(reqwest::header::AUTHORIZATION, &auth)
                .multipart(form)
                .send()
                .await?;
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();

            if status == reqwest::StatusCode::UNAUTHORIZED && attempt == 0 {
                self.sessions.lock().await.get_mut(&creds.email).map(|s| s.clear());
                attempt = 1;
                continue;
            }
            if status.is_success() {
                return Ok(serde_json::from_str(&text).unwrap_or(Value::Null));
            }
            if retryable(status) && attempt < 3 {
                attempt += 1;
                tokio::time::sleep(std::time::Duration::from_millis(500 * attempt as u64)).await;
                continue;
            }
            return Err(AppError::Api {
                status: status.as_u16(),
                body: text,
            });
        }
    }
}

fn retryable(status: reqwest::StatusCode) -> bool {
    status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}
