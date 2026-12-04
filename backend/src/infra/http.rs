use std::fmt;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

use crate::core::verify::format_hash;

/// 取得済みの一時ファイルと、ストリーミング中に計算した SHA-256。
#[derive(Clone, Debug)]
pub struct DownloadedFile {
    pub path: PathBuf,
    pub name: String,
    pub sha256: String,
}

pub const USER_AGENT_VALUE: &str = "takumi-vid-dl";
const MAX_ATTEMPTS: u32 = 3;
const BASE_DELAY: Duration = Duration::from_millis(200);

#[derive(Debug)]
pub enum FetchError {
    Retryable(u16),
    Transport(String),
    Fatal(String),
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FetchError::Retryable(status) => write!(f, "retryable HTTP status {status}"),
            FetchError::Transport(message) => write!(f, "transport error: {message}"),
            FetchError::Fatal(message) => write!(f, "fatal error: {message}"),
        }
    }
}

impl std::error::Error for FetchError {}

pub fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(USER_AGENT_VALUE)
        .timeout(Duration::from_secs(60))
        .build()
        .expect("failed to build HTTP client")
}

pub fn is_retryable(status: u16) -> bool {
    status == 403 || status == 429 || (500..=599).contains(&status)
}

pub async fn fetch_with_retry<T, F, Fut>(
    max_attempts: u32,
    base_delay: Duration,
    mut operation: F,
) -> Result<T>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = std::result::Result<T, FetchError>>,
{
    let mut last_error = None;
    for attempt in 0..max_attempts {
        match operation().await {
            Ok(value) => return Ok(value),
            Err(error @ FetchError::Retryable(_)) => {
                last_error = Some(error);
                if attempt + 1 < max_attempts {
                    tokio::time::sleep(base_delay * 2u32.pow(attempt)).await;
                }
            }
            Err(error) => return Err(anyhow!(error.to_string())),
        }
    }
    Err(anyhow!(
        last_error
            .map(|e| e.to_string())
            .unwrap_or_else(|| "retry failed".into())
    ))
}

async fn get_with_retry(client: &reqwest::Client, url: &str) -> Result<reqwest::Response> {
    fetch_with_retry(MAX_ATTEMPTS, BASE_DELAY, || async {
        let mut request = client.get(url).header(USER_AGENT, USER_AGENT_VALUE);
        // CI などで GITHUB_TOKEN が渡された場合だけ GitHub API に認証を付ける。
        if url.starts_with("https://api.github.com/") {
            request = request.header(ACCEPT, "application/vnd.github+json");
            if let Ok(token) = std::env::var("GITHUB_TOKEN")
                && !token.is_empty()
            {
                request = request.header(AUTHORIZATION, format!("Bearer {token}"));
            }
        }
        match request.send().await {
            Ok(response) if response.status().is_success() => Ok(response),
            Ok(response) => {
                let status = response.status().as_u16();
                if is_retryable(status) {
                    Err(FetchError::Retryable(status))
                } else {
                    Err(FetchError::Fatal(format!("HTTP {status} for {url}")))
                }
            }
            Err(error) => Err(FetchError::Transport(error.to_string())),
        }
    })
    .await
    .with_context(|| format!("GET failed after retries: {url}"))
}

pub async fn fetch_json<T: DeserializeOwned>(url: &str, client: &reqwest::Client) -> Result<T> {
    let response = get_with_retry(client, url).await?;
    response
        .json::<T>()
        .await
        .with_context(|| format!("invalid JSON from {url}"))
}

/// 小さなテキスト資産をメモリ上に取得する。
pub async fn download_bytes(url: &str, client: &reqwest::Client) -> Result<Vec<u8>> {
    let mut response = get_with_retry(client, url).await?;
    let total = response.content_length();
    let mut bytes = Vec::with_capacity(total.unwrap_or(0) as usize);
    while let Some(chunk) = response
        .chunk()
        .await
        .with_context(|| format!("stream failed: {url}"))?
    {
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// 大きなバイナリを一時ファイルへ直接書き込み、取得中に SHA-256 を計算する。
pub async fn download_to_file(
    url: &str,
    client: &reqwest::Client,
    directory: &Path,
    name: &str,
) -> Result<DownloadedFile> {
    let mut response = get_with_retry(client, url).await?;
    tokio::fs::create_dir_all(directory).await?;
    let path = directory.join(name);
    let mut file = tokio::fs::File::create(&path).await?;
    let mut hasher = Sha256::new();

    loop {
        let read = response
            .chunk()
            .await
            .with_context(|| format!("stream failed: {url}"))?;
        let Some(chunk) = read else { break };
        tokio::io::AsyncWriteExt::write_all(&mut file, &chunk).await?;
        hasher.update(&chunk);
    }
    tokio::io::AsyncWriteExt::flush(&mut file).await?;

    Ok(DownloadedFile {
        path,
        name: name.to_string(),
        sha256: format_hash(hasher.finalize()),
    })
}
