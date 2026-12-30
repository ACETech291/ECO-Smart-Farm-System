#[derive(Debug, Clone)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: Option<String>,
    pub session_secure: bool,
    pub mqtt_host: String,
    pub mqtt_port: u16,
    pub ai_service_url: String,
    pub license_dev_bypass: bool,
    pub vendor_host_url: Option<String>,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            port: std::env::var("PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8080),
            database_url: std::env::var("DATABASE_URL")
                .ok()
                .filter(|v| !v.trim().is_empty()),
            session_secure: std::env::var("SESSION_SECURE")
                .ok()
                .map(|v| v.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
            mqtt_host: std::env::var("MQTT_HOST").unwrap_or_else(|_| "mosquitto".to_string()),
            mqtt_port: std::env::var("MQTT_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1883),
            ai_service_url: std::env::var("AI_SERVICE_URL")
                .unwrap_or_else(|_| "http://ai-service:8081".to_string()),
            license_dev_bypass: std::env::var("LICENSE_DEV_BYPASS")
                .ok()
                .map(|v| v.eq_ignore_ascii_case("true"))
                .unwrap_or(true),
            vendor_host_url: std::env::var("VENDOR_HOST_URL")
                .ok()
                .filter(|v| !v.trim().is_empty()),
        }
    }
}
