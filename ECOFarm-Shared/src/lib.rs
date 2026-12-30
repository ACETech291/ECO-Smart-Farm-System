pub use chrono;
pub use rust_decimal;
pub use serde;
pub use serde_json;
pub use thiserror;
pub use uuid;
pub use validator;

use chrono::{DateTime, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Rounding policy chuẩn cho tài chính, tồn kho FIFO, FCR, ADG (Zero-Float Policy).
pub fn round_half_up(value: Decimal, scale: u32) -> Decimal {
    value.round_dp_with_strategy(scale, RoundingStrategy::MidpointAwayFromZero)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Owner,
    Accountant,
    Worker,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    pub fn ok(message: impl Into<String>, data: T) -> Self {
        Self {
            success: true,
            message: message.into(),
            data: Some(data),
        }
    }

    pub fn err(message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            data: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub service: String,
    pub status: String,
    pub timestamp: DateTime<Utc>,
}

impl HealthResponse {
    pub fn ok(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
            status: "ok".to_string(),
            timestamp: Utc::now(),
        }
    }
}

/// License & Heartbeat contract dùng chung giữa Backend (Khối A) và VendorHost (Khối B).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicensePayload {
    pub license_id: Uuid,
    pub farm_name: String,
    pub machine_fingerprint: String,
    pub issued_at: DateTime<Utc>,
    pub lease_expires_at: DateTime<Utc>,
    pub rolling_nonce: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedLicense {
    pub payload: LicensePayload,
    pub signature_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatRequest {
    pub license_id: Uuid,
    pub machine_fingerprint: String,
    pub app_version: String,
    pub rolling_nonce: String,
    pub disk_used_pct: u8,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatResponse {
    pub valid: bool,
    pub next_rolling_nonce: Option<String>,
    pub refreshed_license: Option<SignedLicense>,
    pub message: Option<String>,
}
