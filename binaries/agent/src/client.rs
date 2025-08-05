use anyhow::Result;
use attest::types::Quote;
use axum::{
    body::{Body, Bytes},
    extract::Request,
};
use http_body_util::BodyExt;
use hyper::{Method, StatusCode};
use hyper_util::rt::TokioIo;
use tokio::net::UnixStream;
use tracing::info;

use crate::server::method::{
    emit_event::{EmitEventPayload, EmitEventResponse},
    get_quote::{AttestQuotePayload, AttestQuoteResponse},
};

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

    info!("Calling hello method...");
    let resp = sender.send_request(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    let body = resp.into_body().collect().await?.to_bytes();
    let text = String::from_utf8(body.to_vec())?;

    info!("Server response: {text}");

    let payload = EmitEventPayload {
        event: b"hello".to_vec(),
    };

    let req = Request::builder()
        .method(Method::POST)
        .uri("/emit_event")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload)?))?;

    info!("Calling emit event method...");
    let resp = sender.send_request(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    let body = resp.into_body().collect().await?.to_bytes();
    let resp: EmitEventResponse = serde_json::from_slice(&body)?;

    let text = serde_json::to_string_pretty(&resp)?;
    info!("Server response emit event: {text}");

    let report_data = blake3::hash(b"hello");
    let payload = AttestQuotePayload {
        report_data: report_data.as_bytes().to_vec(),
    };

    let req = Request::builder()
        .method(Method::POST)
        .uri("/get_quote")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload)?))?;

    info!("Calling get quote method...");
    let resp = sender.send_request(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    let body = resp.into_body().collect().await?.to_bytes();
    let resp: AttestQuoteResponse = serde_json::from_slice(&body)?;

    let quote = Quote::from_bytes(&resp.quote)?;
    let rtmr3 = quote.quote_report().rtmr3();
    info!(
        "Server rtmr3 {:x}",
        Bytes::copy_from_slice(rtmr3.as_slice())
    );

    Ok(())
}
