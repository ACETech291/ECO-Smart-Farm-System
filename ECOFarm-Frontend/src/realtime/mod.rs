use leptos::prelude::*;

/// Đăng ký lắng nghe luồng SSE (`/realtime/events`) phía client WASM để cập nhật Signal.
#[cfg(feature = "hydrate")]
pub fn subscribe_sse(url: &str, target: RwSignal<Option<String>>) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    if let Ok(es) = web_sys::EventSource::new(url) {
        let onmessage = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |ev: web_sys::MessageEvent| {
            if let Some(text) = ev.data().as_string() {
                target.set(Some(text));
            }
        });
        es.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        onmessage.forget();
        // Giữ kết nối sống trong suốt vòng đời trang (sẽ bổ sung cleanup khi gắn vào module thật)
        std::mem::forget(es);
    }
}

#[cfg(not(feature = "hydrate"))]
pub fn subscribe_sse(_url: &str, _target: RwSignal<Option<String>>) {}
