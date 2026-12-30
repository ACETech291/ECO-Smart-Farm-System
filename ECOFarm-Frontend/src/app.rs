use leptos::prelude::*;
use leptos_meta::{Title, provide_meta_context};
use leptos_router::StaticSegment;
use leptos_router::components::{Route, Router, Routes};

use crate::components::layout::AppLayout;
use crate::pages::home::HomePage;
use crate::state::provide_app_state;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_app_state();

    view! {
        <Title text="ECO Smart Farm System" />
        <Router>
            <AppLayout>
                <Routes fallback=|| view! { <p class="p-6 text-slate-500">"Không tìm thấy trang."</p> }>
                    <Route path=StaticSegment("") view=HomePage />
                </Routes>
            </AppLayout>
        </Router>
    }
}
