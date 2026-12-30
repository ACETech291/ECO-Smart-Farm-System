use leptos::prelude::*;

use crate::components::chart::SensorChart;
use crate::realtime::subscribe_sse;
use crate::server_fns::get_server_health;
use crate::state::use_app_state;

#[component]
pub fn HomePage() -> impl IntoView {
    let state = use_app_state();
    let health = Resource::new(|| (), |_| async move { get_server_health().await });

    Effect::new(move |_| {
        subscribe_sse("/realtime/events", state.last_event);
    });

    view! {
        <section class="space-y-6">
            <div class="bg-white rounded-xl border border-slate-200 p-6 shadow-xs">
                <h1 class="text-xl font-semibold text-slate-900">
                    "ECO Smart Farm — Base SSR + Hydration"
                </h1>
                <p class="mt-1 text-sm text-slate-600">
                    "Kiểm tra Leptos SSR, Hydration WASM, Server Function và kênh SSE realtime."
                </p>

                <div class="mt-4 flex flex-wrap gap-4 text-sm">
                    <div class="px-4 py-2 rounded-lg bg-slate-50 border border-slate-200">
                        <span class="font-medium text-slate-700">"Backend Health: "</span>
                        <Suspense fallback=move || view! { <span>"Đang kiểm tra..."</span> }>
                            {move || {
                                health.get().map(|res| match res {
                                    Ok(h) => format!("{} ({})", h.status, h.service),
                                    Err(e) => format!("Lỗi: {e}"),
                                })
                            }}
                        </Suspense>
                    </div>
                    <div class="px-4 py-2 rounded-lg bg-slate-50 border border-slate-200">
                        <span class="font-medium text-slate-700">"SSE Event gần nhất: "</span>
                        <span>
                            {move || {
                                state
                                    .last_event
                                    .get()
                                    .unwrap_or_else(|| "Chưa có sự kiện".to_string())
                            }}
                        </span>
                    </div>
                </div>
            </div>

            <SensorChart id="home-sensor-chart" />
        </section>
    }
}
