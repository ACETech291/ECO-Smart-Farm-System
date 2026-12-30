pub mod sse;
pub mod ws;

use tokio::sync::broadcast;

/// Hub phát sóng sự kiện realtime (telemetry cảm biến, cảnh báo, thao tác đa người dùng).
#[derive(Clone)]
pub struct RealtimeHub {
    tx: broadcast::Sender<String>,
}

impl RealtimeHub {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        Self { tx }
    }

    pub fn publish(&self, payload: impl Into<String>) {
        let _ = self.tx.send(payload.into());
    }

    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.tx.subscribe()
    }
}
