pub use rumqttc;

use std::time::Duration;

use rumqttc::MqttOptions;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MqttConfig {
    pub host: String,
    pub port: u16,
    pub client_id: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl Default for MqttConfig {
    fn default() -> Self {
        Self {
            host: "mosquitto".to_string(),
            port: 1883,
            client_id: "ecofarm-backend".to_string(),
            username: None,
            password: None,
        }
    }
}

pub fn build_mqtt_options(cfg: &MqttConfig) -> MqttOptions {
    let mut opts = MqttOptions::new(&cfg.client_id, &cfg.host, cfg.port);
    opts.set_keep_alive(Duration::from_secs(30));
    if let (Some(user), Some(pass)) = (&cfg.username, &cfg.password)
        && !user.is_empty()
    {
        opts.set_credentials(user, pass);
    }
    opts
}
