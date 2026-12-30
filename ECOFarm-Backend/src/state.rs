use axum::extract::FromRef;
use leptos::config::LeptosOptions;
use sqlx::PgPool;

use crate::config::AppConfig;
use crate::realtime::RealtimeHub;

#[derive(Clone, FromRef)]
pub struct AppState {
    pub db: Option<PgPool>,
    pub leptos_options: LeptosOptions,
    pub realtime: RealtimeHub,
    pub config: AppConfig,
}
