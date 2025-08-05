use anyhow::Result;
use tracing::{info, Level};

mod client;
mod server;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    info!("Starting agent server and client demo");

    // Start the server
    let handle = tokio::spawn(server::run());

    // Give the server a moment to start
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    // Run the client test
    client::run_test().await?;

    handle.abort();

    Ok(())
}