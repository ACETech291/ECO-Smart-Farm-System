use ecofarm_shared::Role;
use tower_sessions::Session;

use crate::error::AppError;
use crate::middleware::session::SESSION_USER_ROLE_KEY;

/// Guard kiểm tra quyền RBAC (OWNER / ACCOUNTANT / WORKER) từ session.
pub async fn require_roles(session: &Session, allowed: &[Role]) -> Result<Role, AppError> {
    let role: Option<Role> = session
        .get(SESSION_USER_ROLE_KEY)
        .await
        .map_err(|_| AppError::Unauthorized)?;

    match role {
        Some(current) if allowed.contains(&current) => Ok(current),
        Some(_) => Err(AppError::Forbidden),
        None => Err(AppError::Unauthorized),
    }
}
