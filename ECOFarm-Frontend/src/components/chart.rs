use leptos::prelude::*;

/// Wrapper cơ bản vẽ biểu đồ cảm biến bằng `charming` (Apache ECharts / WASM).
#[component]
pub fn SensorChart(
    #[prop(into)] id: String,
    #[prop(default = 600)] width: u32,
    #[prop(default = 300)] height: u32,
) -> impl IntoView {
    #[cfg(feature = "hydrate")]
    {
        let chart_id = id.clone();
        Effect::new(move |_| {
            use charming::Chart;
            use charming::WasmRenderer;
            use charming::component::Axis;
            use charming::element::AxisType;
            use charming::series::Line;

            let chart = Chart::new()
                .x_axis(Axis::new().type_(AxisType::Category).data(vec!["00h", "06h", "12h", "18h"]))
                .y_axis(Axis::new().type_(AxisType::Value))
                .series(Line::new().data(vec![26, 27, 30, 28]));

            let renderer = WasmRenderer::new(width, height);
            let _ = renderer.render(&chart_id, &chart);
        });
    }

    #[cfg(not(feature = "hydrate"))]
    let _ = (width, height);

    view! {
        <div
            id=id
            class="w-full h-[300px] bg-white rounded-lg border border-slate-200 flex items-center justify-center text-sm text-slate-400"
        >
            "Biểu đồ cảm biến (ECharts / charming)"
        </div>
    }
}
