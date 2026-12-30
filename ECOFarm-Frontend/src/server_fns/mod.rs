use ecofarm_shared::HealthResponse;
use leptos::prelude::*;

/// Leptos Server Function mẫu kiểm tra kết nối SSR/Hydration <-> Backend.
#[server(GetServerHealth, "/api")]
pub async fn get_server_health() -> Result<HealthResponse, ServerFnError> {
    Ok(HealthResponse::ok("ecofarm-backend"))
}
