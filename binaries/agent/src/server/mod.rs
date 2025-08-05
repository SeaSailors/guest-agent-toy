use anyhow::{Context, Result};
use axum::{
    extract::connect_info,
    routing::{get, post},
    serve::IncomingStream,
    Router,
};
use std::{path::PathBuf, sync::Arc};
use tokio::net::{unix::UCred, UnixListener};
use tracing::info;

pub mod method;

pub mod errors;
pub mod types;

pub const DEFAULT_SOCKET_PATH: &str = "/tmp/agent";

pub async fn run() -> Result<()> {
    let sock_path = PathBuf::from(DEFAULT_SOCKET_PATH);

    if tokio::fs::try_exists(&sock_path).await? {
        tokio::fs::remove_file(&sock_path).await?;
    }

    tokio::fs::create_dir_all(sock_path.parent().context("invalid sock dir")?).await?;

    let app = Router::new()
        .route("/hello", get(method::hello::handler))
        .route("/get_quote", post(method::get_quote::handler))
        .route("/emit_event", post(method::emit_event::handler))
        .into_make_service_with_connect_info::<UdsConnectionInfo>();

    let sock = UnixListener::bind(sock_path.clone())?;
    info!(
        "Server listening on unix socket: {}",
        sock_path.to_str().context("invalid sock path")?
    );

    axum::serve(sock, app).await?;

    Ok(())
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
struct UdsConnectionInfo {
    peer_addr: Arc<tokio::net::unix::SocketAddr>,
    peer_cred: UCred,
}

impl connect_info::Connected<IncomingStream<'_, UnixListener>> for UdsConnectionInfo {
    fn connect_info(stream: IncomingStream<'_, UnixListener>) -> Self {
        let peer_addr = stream.io().peer_addr().expect("unix sock peer addr");
        let peer_cred = stream.io().peer_cred().expect("unix sock peer cred");

        Self {
            peer_addr: Arc::new(peer_addr),
            peer_cred,
        }
    }
}
