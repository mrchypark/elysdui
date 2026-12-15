use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px};
use serde_json::json;

fn screen(kind: &str) -> Screen {
    let props = match kind {
        "charts/LineChart" => json!({"ariaLabel": "Trend", "caption": "Revenue", "viewBox": "0 0 100 100", "gridPath": "M0 50H100", "points": "0,90 50,10 100,70"}),
        "charts/DonutChart" => json!({
            "viewBox": "0 0 100 100",
            "segments": [{"label": "Alpha", "path": "M50 50 L50 0 A50 50 0 1 1 20 90 Z"}, {"label": "Beta", "path": "M50 50 L20 90 A50 50 0 0 1 50 0 Z"}]
        }),
        "charts/BubbleChart" => json!({"viewBox": "0 0 100 100", "points": [{"label": "One", "x": 20, "y": 70, "r": 10}, {"label": "Two", "x": 70, "y": 25, "r": 18}]}),
        "charts/BarChart" | "charts/StackedArea" => json!({
            "viewBox": "0 0 100 100",
            "bars": [{"x": 5, "y": 70, "width": 20, "height": 25}, {"x": 35, "y": 25, "width": 20, "height": 70}, {"x": 65, "y": 45, "width": 20, "height": 50}]
        }),
        _ => unreachable!("covered chart alias"),
    };
    serde_json::from_value(json!({
        "version": "1",
        "id": "chart-alias-behavior",
        "root": {
            "id": "chart",
            "type": kind,
            "props": props
        }
    }))
    .expect("valid chart alias screen")
}

fn render<'a>(kind: &str, cx: &'a mut TestAppContext) -> &'a mut gpui::VisualTestContext {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(kind), window, cx).unwrap())
    });
    vcx.run_until_parked();
    vcx
}

#[gpui::test]
fn chart_aliases_dispatch_to_their_real_ely_geometry(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    for kind in ["charts/DonutChart", "charts/LineChart", "charts/BubbleChart", "charts/BarChart", "charts/StackedArea"] {
        let chart = render(kind, cx);
        let selector = match kind {
            "charts/DonutChart" => "chart-pie",
            "charts/BubbleChart" => "chart-scatter",
            "charts/BarChart" => "chart-bar",
            "charts/StackedArea" => "chart-area",
            "charts/LineChart" => "chart-line",
            _ => unreachable!("covered chart alias"),
        };
        let geometry = chart.debug_bounds(selector).unwrap_or_else(|| panic!("{kind} must render selector {selector}"));
        assert!(geometry.size.width > px(1.) && geometry.size.height > px(1.), "{kind} has visible chart geometry");
        if kind == "charts/LineChart" {
            assert!(chart.debug_bounds("chart-caption").is_some(), "declared captions remain visible");
        }
    }
}
