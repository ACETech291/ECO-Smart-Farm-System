pub mod app;
pub mod components;
pub mod pages;
pub mod realtime;
pub mod server_fns;
pub mod state;

use leptos::prelude::*;
use leptos_meta::MetaTags;

pub use app::App;

/// HTML shell cho SSR (được `ECOFarm-Backend` dùng qua `leptos_axum`).
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="vi">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
                <link rel="stylesheet" id="leptos" href="/pkg/ecofarm-frontend.css" />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

/// Entry point Hydration phía trình duyệt (WASM).
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}
