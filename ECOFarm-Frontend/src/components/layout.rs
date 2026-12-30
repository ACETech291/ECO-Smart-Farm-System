use leptos::prelude::*;

#[component]
pub fn AppLayout(children: Children) -> impl IntoView {
    view! {
        <div class="min-h-screen flex bg-slate-50 text-slate-900">
            <aside class="w-60 bg-white border-r border-slate-200 p-4 flex flex-col gap-2">
                <div class="text-lg font-bold text-green-700">"ECO Smart Farm"</div>
                <nav class="mt-4 flex flex-col gap-1 text-sm">
                    <a href="/" class="px-3 py-2 rounded-md bg-green-50 text-green-800 font-medium">
                        "Tổng quan"
                    </a>
                </nav>
            </aside>
            <div class="flex-1 flex flex-col">
                <header class="h-14 bg-white border-b border-slate-200 px-6 flex items-center justify-between">
                    <span class="font-medium text-slate-700">"Bảng điều khiển trang trại"</span>
                    <span class="text-xs px-2.5 py-1 rounded-full bg-emerald-100 text-emerald-800">
                        "SSR + WASM"
                    </span>
                </header>
                <main class="flex-1 p-6">{children()}</main>
            </div>
        </div>
    }
}
