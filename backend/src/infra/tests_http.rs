use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::infra::http::{
    FetchError, client, download_bytes, download_to_file, fetch_with_retry, is_retryable,
};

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
                Err(FetchError::Retryable {
                    status: 503,
                    retry_after: None,
                })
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
        async {
            Err(FetchError::Retryable {
                status: 429,
                retry_after: None,
            })
        }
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
        async { Err(FetchError::Fatal("bad error".into())) }
    })
    .await;
    assert!(result.is_err());
    assert_eq!(attempts.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn streams_bytes_and_computes_hash() {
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

    let dir = std::env::temp_dir().join(format!("http-test-{}", std::process::id()));
    let artifact = download_to_file(
        &format!("http://{addr}/asset"),
        &client(),
        &dir,
        "asset.bin",
    )
    .await
    .unwrap();
    server.await.unwrap();

    assert_eq!(std::fs::read(&artifact.path).unwrap(), b"hello");
    assert_eq!(artifact.sha256, crate::core::verify::sha256_hex(b"hello"));
    assert_eq!(artifact.name, "asset.bin");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn downloads_small_text_into_memory() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0u8; 1024];
        let _ = socket.read(&mut request).await.unwrap();
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
            .await
            .unwrap();
    });

    let bytes = download_bytes(&format!("http://{addr}/sums"), &client())
        .await
        .unwrap();
    server.await.unwrap();
    assert_eq!(bytes, b"ok");
}
