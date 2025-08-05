use anyhow::Result;
use axum::{body::Body, extract::Request};
use http_body_util::BodyExt;
use hyper::{Method, StatusCode};
use hyper_util::rt::TokioIo;
use tokio::net::UnixStream;
use tracing::info;

pub async fn run_test() -> Result<()> {
    info!(
        "Connecting to server at: {}",
        crate::server::DEFAULT_SOCKET_PATH
    );

    // Create a Unix connector
    let stream = TokioIo::new(UnixStream::connect(crate::server::DEFAULT_SOCKET_PATH).await?);

    let (mut sender, conn) = hyper::client::conn::http1::handshake(stream).await?;
    tokio::task::spawn(async move {
        if let Err(err) = conn.await {
            println!("Connect failed: {err:?}");
        }
    });

    let req = Request::builder()
        .method(Method::GET)
        .uri("/hello")
        .body(Body::empty())?;

    let resp = sender.send_request(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    info!("Calling hello method...");
    let body = resp.into_body().collect().await?.to_bytes();
    let text = String::from_utf8(body.to_vec())?;

    info!("Server response: {}", text);

    Ok(())
}
