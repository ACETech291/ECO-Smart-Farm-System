use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use ecofarm_shared::ApiResponse;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Chưa đăng nhập hoặc phiên làm việc đã hết hạn")]
    Unauthorized,
    #[error("Bạn không có quyền thực hiện thao tác này")]
    Forbidden,
    #[error("Không tìm thấy dữ liệu yêu cầu")]
    NotFound,
    #[error("{0}")]
    BadRequest(String),
    #[error("Lỗi hệ thống nội bộ")]
    Internal(#[from] Box<dyn std::error::Error + Send + Sync>),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::Unauthorized => StatusCode::UNAUTHORIZED,
            AppError::Forbidden => StatusCode::FORBIDDEN,
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Internal(err) => {
                tracing::error!("internal error: {err}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };

        let body = ApiResponse::<()>::err(self.to_string());
        (status, Json(body)).into_response()
    }
}
