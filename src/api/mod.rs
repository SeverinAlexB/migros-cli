pub mod parse;
pub mod product;
pub mod promotions;
pub mod search;

use crate::error::AppError;
use fs2::FileExt;
use rquest::Client;
use rquest_util::Emulation;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::time::sleep;
use tracing::debug;

const AUTH_URL: &str = "https://www.migros.ch/authentication/public/v1/api/guest";
const TOKEN_TTL_SECS: u64 = 300; // 5 minutes
const MIN_REQUEST_INTERVAL_MS: u128 = 500;

#[derive(Debug, Serialize, Deserialize)]
struct TokenFile {
    token: String,
    obtained_at: u64,
}

pub struct MigrosClient {
    client: Client,
    cache_dir: PathBuf,
    accept_language: String,
}

impl MigrosClient {
    pub fn new(cache_dir: &PathBuf, lang: &str) -> Result<Self, AppError> {
        let client = Client::builder()
            .emulation(Emulation::Firefox136)
            .timeout(Duration::from_secs(30))
            .build()?;

        // Note: Do NOT call .default_headers() on the builder - it conflicts
        // with rquest's browser emulation by overwriting emulated browser headers.

        fs::create_dir_all(cache_dir)
            .map_err(|e| AppError::Cache(format!("Failed to create cache directory: {e}")))?;

        let accept_language = match lang {
            "de" => "de-CH,de;q=0.9,en;q=0.5".to_string(),
            "fr" => "fr-CH,fr;q=0.9,en;q=0.5".to_string(),
            "it" => "it-CH,it;q=0.9,en;q=0.5".to_string(),
            _ => "en,en-US;q=0.9".to_string(),
        };

        Ok(Self {
            client,
            cache_dir: cache_dir.clone(),
            accept_language,
        })
    }

    fn acquire_lock(&self) -> Result<fs::File, AppError> {
        let lock_path = self.cache_dir.join("rate_limit.lock");
        let lock_file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|e| AppError::Cache(format!("Failed to open lock file: {e}")))?;

        lock_file
            .lock_exclusive()
            .map_err(|e| AppError::Cache(format!("Failed to acquire lock: {e}")))?;

        Ok(lock_file)
    }

    fn get_cached_token(&self) -> Option<String> {
        let token_path = self.cache_dir.join("token.json");
        let content = fs::read_to_string(token_path).ok()?;
        let token_file: TokenFile = serde_json::from_str(&content).ok()?;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_secs();

        if now - token_file.obtained_at > TOKEN_TTL_SECS {
            return None;
        }

        Some(token_file.token)
    }

    fn save_token(&self, token: &str) -> Result<(), AppError> {
        let token_path = self.cache_dir.join("token.json");
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| AppError::Cache(format!("Time error: {e}")))?
            .as_secs();

        let token_file = TokenFile {
            token: token.to_string(),
            obtained_at: now,
        };

        let json = serde_json::to_string(&token_file)
            .map_err(|e| AppError::Cache(format!("Serialization error: {e}")))?;

        fs::write(token_path, json)
            .map_err(|e| AppError::Cache(format!("Failed to write token: {e}")))?;

        Ok(())
    }

    fn clear_token(&self) {
        let token_path = self.cache_dir.join("token.json");
        let _ = fs::remove_file(token_path);
    }

    async fn authenticate(&self) -> Result<String, AppError> {
        debug!("Authenticating with Migros guest API");

        let response = self
            .client
            .get(AUTH_URL)
            .header("accept", "application/json, text/plain, */*")
            .send()
            .await
            .map_err(|e| AppError::Auth(format!("Auth request failed: {e}")))?;

        debug!("Auth response status: {}", response.status());

        // Try to get leshopch from response headers
        if let Some(token) = response.headers().get("leshopch") {
            let token = token
                .to_str()
                .map_err(|e| AppError::Auth(format!("Invalid token header: {e}")))?
                .to_string();
            debug!("Got leshopch token from header");
            return Ok(token);
        }

        // Try Set-Cookie header
        for cookie in response.headers().get_all("set-cookie") {
            let cookie_str = cookie
                .to_str()
                .map_err(|e| AppError::Auth(format!("Invalid cookie header: {e}")))?;
            if cookie_str.starts_with("leshopch=") {
                let token = cookie_str
                    .split(';')
                    .next()
                    .unwrap_or("")
                    .trim_start_matches("leshopch=")
                    .to_string();
                if !token.is_empty() {
                    debug!("Got leshopch token from Set-Cookie");
                    return Ok(token);
                }
            }
        }

        // Try response body as JSON
        let body = response
            .text()
            .await
            .map_err(|e| AppError::Auth(format!("Failed to read auth response: {e}")))?;

        // Try parsing as JSON and look for token fields
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) {
            if let Some(token) = json.get("token").and_then(|v| v.as_str()) {
                debug!("Got token from response body");
                return Ok(token.to_string());
            }
            if let Some(token) = json.get("leshopch").and_then(|v| v.as_str()) {
                debug!("Got leshopch from response body");
                return Ok(token.to_string());
            }
        }

        Err(AppError::Auth(
            "No leshopch token found in auth response".to_string(),
        ))
    }

    async fn get_token(&self) -> Result<String, AppError> {
        // Acquire lock to prevent thundering herd
        let lock_file = self.acquire_lock()?;

        // Check cached token under lock
        if let Some(token) = self.get_cached_token() {
            debug!("Using cached token");
            drop(lock_file);
            return Ok(token);
        }

        // Authenticate and save
        let token = self.authenticate().await?;
        self.save_token(&token)?;
        drop(lock_file);
        Ok(token)
    }

    async fn rate_limit(&self) -> Result<(), AppError> {
        let lock_file = self.acquire_lock()?;
        let window_path = self.cache_dir.join("rate_limit_window.json");

        let mut timestamps: Vec<u128> = if window_path.exists() {
            let content = fs::read_to_string(&window_path).unwrap_or_default();
            serde_json::from_str(&content).unwrap_or_default()
        } else {
            Vec::new()
        };

        let now_millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| AppError::Cache(format!("Time error: {e}")))?
            .as_millis();

        // Keep only last 60 seconds of timestamps
        let window_millis: u128 = 60_000;
        timestamps.retain(|&ts| now_millis.saturating_sub(ts) < window_millis);

        // Enforce minimum interval from the last request
        if let Some(&last) = timestamps.last() {
            let elapsed = now_millis.saturating_sub(last);
            if elapsed < MIN_REQUEST_INTERVAL_MS {
                let wait = MIN_REQUEST_INTERVAL_MS - elapsed;
                debug!("Rate limiter: waiting {wait}ms");
                lock_file.unlock().ok();
                sleep(Duration::from_millis(wait as u64)).await;

                // Re-acquire and re-read
                let lock_file = self.acquire_lock()?;
                let now_millis = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|e| AppError::Cache(format!("Time error: {e}")))?
                    .as_millis();

                timestamps = if window_path.exists() {
                    let content = fs::read_to_string(&window_path).unwrap_or_default();
                    serde_json::from_str(&content).unwrap_or_default()
                } else {
                    Vec::new()
                };
                timestamps.retain(|&ts| now_millis.saturating_sub(ts) < window_millis);
                timestamps.push(now_millis);

                let json = serde_json::to_string(&timestamps)
                    .map_err(|e| AppError::Cache(format!("Serialization error: {e}")))?;
                fs::write(&window_path, json)
                    .map_err(|e| AppError::Cache(format!("Write error: {e}")))?;

                drop(lock_file);
                return Ok(());
            }
        }

        timestamps.push(now_millis);

        let json = serde_json::to_string(&timestamps)
            .map_err(|e| AppError::Cache(format!("Serialization error: {e}")))?;
        fs::write(&window_path, json)
            .map_err(|e| AppError::Cache(format!("Write error: {e}")))?;

        drop(lock_file);
        Ok(())
    }

    #[allow(unused_assignments)]
    pub async fn get_json<T: DeserializeOwned>(&self, url: &str) -> Result<T, AppError> {
        self.rate_limit().await?;
        let token = self.get_token().await?;

        let mut retries = 0u32;
        let max_retries = 3;

        loop {
            debug!("GET {url}");

            let response = self
                .client
                .get(url)
                .header("accept", "application/json, text/plain, */*")
                .header("accept-language", &self.accept_language)
                .header("leshopch", &token)
                .send()
                .await?;

            let status = response.status();

            if status == 401 || status == 403 {
                if retries == 0 {
                    debug!("Auth error ({status}), refreshing token and retrying");
                    self.clear_token();
                    retries = max_retries; // prevent further retries
                    let new_token = self.get_token().await?;
                    let response = self
                        .client
                        .get(url)
                        .header("accept", "application/json, text/plain, */*")
                        .header("accept-language", &self.accept_language)
                        .header("leshopch", &new_token)
                        .send()
                        .await?;
                    let status = response.status();
                    if !status.is_success() {
                        let body = response.text().await.unwrap_or_default();
                        return Err(AppError::Api(format!("HTTP {status}: {body}")));
                    }
                    let text = response.text().await?;
                    return serde_json::from_str(&text)
                        .map_err(|e| AppError::ParseError(format!("JSON parse error: {e}")));
                }
                let body = response.text().await.unwrap_or_default();
                return Err(AppError::Api(format!("HTTP {status}: {body}")));
            }

            if status == 429 {
                if retries >= max_retries {
                    return Err(AppError::RateLimited);
                }
                retries += 1;
                let wait = Duration::from_secs(2u64.pow(retries));
                debug!("Rate limited (429), retry {retries}/{max_retries} after {wait:?}");
                sleep(wait).await;
                continue;
            }

            if status == 404 {
                return Err(AppError::NotFound(url.to_string()));
            }

            if status.is_server_error() {
                if retries >= max_retries {
                    return Err(AppError::Api(format!(
                        "Server error {status} after {max_retries} retries"
                    )));
                }
                retries += 1;
                let wait = Duration::from_secs(2u64.pow(retries));
                debug!("Server error ({status}), retry {retries}/{max_retries} after {wait:?}");
                sleep(wait).await;
                continue;
            }

            if !status.is_success() {
                let body = response.text().await.unwrap_or_default();
                return Err(AppError::Api(format!("HTTP {status}: {body}")));
            }

            let text = response.text().await?;
            return serde_json::from_str(&text)
                .map_err(|e| AppError::ParseError(format!("JSON parse error: {e}")));
        }
    }

    #[allow(unused_assignments)]
    pub async fn post_json<B: Serialize, T: DeserializeOwned>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<T, AppError> {
        self.rate_limit().await?;
        let token = self.get_token().await?;

        let mut retries = 0u32;
        let max_retries = 3;

        loop {
            debug!("POST {url}");

            let response = self
                .client
                .post(url)
                .header("accept", "application/json, text/plain, */*")
                .header("accept-language", &self.accept_language)
                .header("content-type", "application/json")
                .header("leshopch", &token)
                .json(body)
                .send()
                .await?;

            let status = response.status();

            if status == 401 || status == 403 {
                if retries == 0 {
                    debug!("Auth error ({status}), refreshing token and retrying");
                    self.clear_token();
                    retries += 1;
                    let new_token = self.get_token().await?;
                    let response = self
                        .client
                        .post(url)
                        .header("accept", "application/json, text/plain, */*")
                        .header("accept-language", &self.accept_language)
                        .header("content-type", "application/json")
                        .header("leshopch", &new_token)
                        .json(body)
                        .send()
                        .await?;
                    let status = response.status();
                    if !status.is_success() {
                        let body = response.text().await.unwrap_or_default();
                        return Err(AppError::Api(format!("HTTP {status}: {body}")));
                    }
                    let text = response.text().await?;
                    return serde_json::from_str(&text)
                        .map_err(|e| AppError::ParseError(format!("JSON parse error: {e}")));
                }
                let body_text = response.text().await.unwrap_or_default();
                return Err(AppError::Api(format!("HTTP {status}: {body_text}")));
            }

            if status == 429 {
                if retries >= max_retries {
                    return Err(AppError::RateLimited);
                }
                retries += 1;
                let wait = Duration::from_secs(2u64.pow(retries));
                debug!("Rate limited (429), retry {retries}/{max_retries} after {wait:?}");
                sleep(wait).await;
                continue;
            }

            if status == 404 {
                return Err(AppError::NotFound(url.to_string()));
            }

            if status.is_server_error() {
                if retries >= max_retries {
                    return Err(AppError::Api(format!(
                        "Server error {status} after {max_retries} retries"
                    )));
                }
                retries += 1;
                let wait = Duration::from_secs(2u64.pow(retries));
                debug!("Server error ({status}), retry {retries}/{max_retries} after {wait:?}");
                sleep(wait).await;
                continue;
            }

            if !status.is_success() {
                let body_text = response.text().await.unwrap_or_default();
                return Err(AppError::Api(format!("HTTP {status}: {body_text}")));
            }

            let text = response.text().await?;
            return serde_json::from_str(&text)
                .map_err(|e| AppError::ParseError(format!("JSON parse error: {e}")));
        }
    }

}
