use axum::extract::State;
use axum::{Json, Router, routing::get};
use ecofarm_database::health_check;
use ecofarm_frontend::{App, shell};
use ecofarm_shared::{ApiResponse, HealthResponse};
use leptos_axum::{LeptosRoutes, generate_route_list};
use tower_http::compression::CompressionLayer;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

use crate::middleware::session::build_session_layer;
use crate::realtime::{sse::sse_handler, ws::ws_handler};
use crate::state::AppState;

async fn api_health(State(state): State<AppState>) -> Json<ApiResponse<HealthResponse>> {
    let mut res = HealthResponse::ok("ecofarm-backend");
    if let Some(pool) = &state.db
        && let Err(err) = health_check(pool).await
    {
        tracing::warn!("database health check failed: {err}");
        res.status = "degraded".to_string();
    }
    Json(ApiResponse::ok("Hệ thống hoạt động bình thường", res))
}

pub fn build_router(state: AppState) -> Router {
    let leptos_options = state.leptos_options.clone();
    let site_root = leptos_options.site_root.to_string();
    let routes = generate_route_list(App);
    let session_layer = build_session_layer(state.config.session_secure);

    Router::new()
        .route("/health", get(api_health))
        .route("/api/health", get(api_health))
        .route("/realtime/events", get(sse_handler))
        .route("/realtime/ws", get(ws_handler))
        .leptos_routes(&state, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .fallback_service(ServeDir::new(site_root))
        .with_state(state)
        .layer(session_layer)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
}
