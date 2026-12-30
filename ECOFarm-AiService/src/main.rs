use std::net::SocketAddr;

use axum::{Json, Router, routing::get};
use ecofarm_shared::HealthResponse;
use tracing_subscriber::EnvFilter;

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse::ok("ecofarm-ai-service"))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8081);

    let ai_mode = std::env::var("AI_MODE").unwrap_or_else(|_| "byok".to_string());
    tracing::info!("ecofarm-ai-service starting in mode='{ai_mode}'");

    let app = Router::new().route("/health", get(health));

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("ecofarm-ai-service listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
