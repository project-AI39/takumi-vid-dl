use std::fmt;
use std::future::Future;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use reqwest::header::USER_AGENT;
use serde::de::DeserializeOwned;
use tokio::sync::mpsc;

pub const USER_AGENT_VALUE: &str = "takumi-vid-dl";
const MAX_ATTEMPTS: u32 = 3;
const BASE_DELAY: Duration = Duration::from_millis(200);

#[derive(Clone, Debug)]
pub struct Progress {
    pub label: String,
    pub received: u64,
    pub total: Option<u64>,
    pub done: bool,
}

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
    Err(anyhow!(last_error
        .map(|e| e.to_string())
        .unwrap_or_else(|| "retry failed".into())))
}

async fn get_with_retry(client: &reqwest::Client, url: &str) -> Result<reqwest::Response> {
    fetch_with_retry(MAX_ATTEMPTS, BASE_DELAY, || async {
        match client
            .get(url)
            .header(USER_AGENT, USER_AGENT_VALUE)
            .send()
            .await
        {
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

pub async fn download_stream(
    url: &str,
    client: &reqwest::Client,
    label: &str,
    tx: &mpsc::Sender<Progress>,
) -> Result<Vec<u8>> {
    let mut response = get_with_retry(client, url).await?;
    let total = response.content_length();
    let mut bytes = Vec::with_capacity(total.unwrap_or(0) as usize);
    let mut received = 0u64;
    while let Some(chunk) = response
        .chunk()
        .await
        .with_context(|| format!("stream failed: {url}"))?
    {
        bytes.extend_from_slice(&chunk);
        received += chunk.len() as u64;
        let event = Progress {
            label: label.to_string(),
            received,
            total,
            done: false,
        };
        if tx.send(event).await.is_err() {
            break;
        }
    }
    let final_received = total.unwrap_or(received);
    let _ = tx
        .send(Progress {
            label: label.to_string(),
            received: final_received,
            total,
            done: true,
        })
        .await;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn classifies_retryable_statuses() {
        assert!(is_retryable(403));
        assert!(is_retryable(429));
        assert!(is_retryable(500));
        assert!(is_retryable(503));
        assert!(!is_retryable(200));
        assert!(!is_retryable(404));
    }

    #[tokio::test]
    async fn retry_succeeds_after_transient_failures() {
        let attempts = Arc::new(AtomicUsize::new(0));
        let counter = attempts.clone();
        let value = fetch_with_retry(3, Duration::from_millis(1), || {
            let count = counter.fetch_add(1, Ordering::SeqCst);
            async move {
                if count < 2 {
                    Err(FetchError::Retryable(503))
                } else {
                    Ok(count)
                }
            }
        })
        .await
        .unwrap();
        assert_eq!(value, 2);
        assert_eq!(attempts.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn retry_stops_at_limit() {
        let attempts = Arc::new(AtomicUsize::new(0));
        let counter = attempts.clone();
        let result = fetch_with_retry::<(), _, _>(3, Duration::from_millis(1), || {
            counter.fetch_add(1, Ordering::SeqCst);
            async { Err(FetchError::Retryable(429)) }
        })
        .await;
        assert!(result.is_err());
        assert_eq!(attempts.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn retry_does_not_retry_fatal_errors() {
        let attempts = Arc::new(AtomicUsize::new(0));
        let counter = attempts.clone();
        let result = fetch_with_retry::<(), _, _>(3, Duration::from_millis(1), || {
            counter.fetch_add(1, Ordering::SeqCst);
            async { Err(FetchError::Fatal("bad request".into())) }
        })
        .await;
        assert!(result.is_err());
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn streams_bytes_and_emits_progress() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0u8; 1024];
            let _ = socket.read(&mut request).await.unwrap();
            let header = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\n";
            socket.write_all(header).await.unwrap();
            socket.write_all(b"hello").await.unwrap();
        });

        let (tx, mut rx) = mpsc::channel(16);
        let bytes = download_stream(
            &format!("http://{addr}/asset"),
            &client(),
            "test-asset",
            &tx,
        )
        .await
        .unwrap();
        server.await.unwrap();

        assert_eq!(bytes, b"hello");
        let events: Vec<Progress> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
        assert!(events.len() >= 2);
        assert!(events.iter().all(|event| event.label == "test-asset"));
        assert_eq!(events.iter().filter(|event| event.done).count(), 1);
        let last = events.last().unwrap();
        assert!(last.done);
        assert_eq!(last.received, 5);
        assert_eq!(last.total, Some(5));
    }
}
