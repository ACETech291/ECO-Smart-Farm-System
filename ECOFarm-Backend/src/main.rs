use std::net::SocketAddr;

use leptos::config::get_configuration;
use tracing_subscriber::EnvFilter;

use ecofarm_backend::infra::db::init_db_pool;
use ecofarm_backend::realtime::RealtimeHub;
use ecofarm_backend::{AppConfig, AppState, build_router};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = AppConfig::from_env();
    let conf = get_configuration(None)?;
    let leptos_options = conf.leptos_options;

    let db = init_db_pool(config.database_url.as_deref()).await;
    let realtime = RealtimeHub::new(256);

    let state = AppState {
        db,
        leptos_options,
        realtime,
        config: config.clone(),
    };

    let app = build_router(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!("ecofarm-backend (Axum + Leptos SSR) listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
