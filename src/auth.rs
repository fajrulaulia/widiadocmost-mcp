use crate::error::AppError;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Credentials {
    pub email: String,
    pub password: String,
}

#[derive(Clone)]
pub struct Session {
    pub token: Option<String>,
    pub url: String,
    cache_path: Option<PathBuf>,
}

fn cache_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".cache").join("widiadocmost-mcp")
}

impl Session {
    pub fn new(url: String, email: &str, no_cache: bool) -> Self {
        let mut s = Self {
            token: None,
            url,
            cache_path: if no_cache {
                None
            } else {
                let mut p = cache_dir();
                p.push(format!("{email}.json"));
                Some(p)
            },
        };
        s.load_cache(email);
        s
    }

    fn load_cache(&mut self, email: &str) {
        let Some(path) = &self.cache_path else { return };
        if !path.exists() {
            return;
        }
        let Ok(text) = std::fs::read_to_string(path) else { return };
        let Ok(data) = serde_json::from_str::<serde_json::Value>(&text) else {
            return;
        };
        if data["url"] == self.url && data["email"] == email
            && let Some(t) = data["token"].as_str() {
                self.token = Some(t.to_string());
            }
    }

    fn save_cache(&self, email: &str) {
        let Some(path) = &self.cache_path else { return };
        let Some(token) = &self.token else { return };
        let data = serde_json::json!({
            "token": token,
            "url": self.url,
            "email": email,
        });
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(&data)
            && std::fs::write(path, text).is_ok() {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
            }
    }

    pub fn clear(&mut self) {
        self.token = None;
    }

    pub async fn ensure_token(
        &mut self,
        http: &reqwest::Client,
        creds: &Credentials,
    ) -> Result<String, AppError> {
        if let Some(t) = &self.token {
            return Ok(t.clone());
        }
        self.login(http, creds).await
    }

    /// POST /api/auth/login, extract JWT from `Set-Cookie: authToken=`.
    pub async fn login(
        &mut self,
        http: &reqwest::Client,
        creds: &Credentials,
    ) -> Result<String, AppError> {
        let url = format!("{}/api/auth/login", self.url);
        let resp = http
            .post(&url)
            .json(&serde_json::json!({
                "email": creds.email,
                "password": creds.password,
            }))
            .send()
            .await?;
        let status = resp.status();
        if !status.is_success() {
            return Err(AppError::Auth(format!(
                "login failed for {} (HTTP {status})",
                creds.email
            )));
        }
        let token = resp
            .headers()
            .get_all(reqwest::header::SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .find_map(|c| {
                c.split(';')
                    .next()
                    .and_then(|p| p.strip_prefix("authToken="))
                    .map(|t| t.to_string())
            });
        let Some(token) = token else {
            return Err(AppError::Auth(
                "login succeeded but no authToken cookie found".into(),
            ));
        };
        self.token = Some(token.clone());
        self.save_cache(&creds.email);
        Ok(token)
    }
}
