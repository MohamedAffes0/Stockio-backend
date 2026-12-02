//! HTTP client of the ML service, configured by `ML_API_URL`.

use std::{env, time::Duration};

use serde::{Serialize, de::DeserializeOwned};

const DEFAULT_URL: &str = "http://127.0.0.1:8000";
/// A page must not hang when the ML service does not answer.
const TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Clone)]
pub struct MlClient {
    http: reqwest::Client,
    base_url: String,
}

impl MlClient {
    pub fn from_env() -> anyhow::Result<Self> {
        let base_url = env::var("ML_API_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_URL.into());
        Self::new(&base_url)
    }

    pub fn new(base_url: &str) -> anyhow::Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder().timeout(TIMEOUT).build()?,
            base_url: base_url.trim().trim_end_matches('/').to_string(),
        })
    }

    /// `POST` a JSON body to `path`; an error status is an error.
    pub async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
    ) -> reqwest::Result<T> {
        let request = self.http.post(self.url(path)).json(body);
        request.send().await?.error_for_status()?.json().await
    }

    /// `GET` `path`; an error status is an error.
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> reqwest::Result<T> {
        let request = self.http.get(self.url(path));
        request.send().await?.error_for_status()?.json().await
    }

    /// `POST` without body, to start a background job; the answer is ignored.
    pub async fn start(&self, path: &str) -> reqwest::Result<()> {
        let request = self.http.post(self.url(path));
        request.send().await?.error_for_status()?;
        Ok(())
    }

    /// `POST` without body, for an answer that may take longer to compute.
    pub async fn compute<T: DeserializeOwned>(
        &self,
        path: &str,
        timeout: Duration,
    ) -> reqwest::Result<T> {
        let request = self.http.post(self.url(path)).timeout(timeout);
        request.send().await?.error_for_status()?.json().await
    }

    /// Like `start`, for a call that nobody waits for and may take longer.
    pub async fn start_within(&self, path: &str, timeout: Duration) -> reqwest::Result<()> {
        let request = self.http.post(self.url(path)).timeout(timeout);
        request.send().await?.error_for_status()?;
        Ok(())
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }
}
