use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{TestAppContext, px};
use serde_json::{Value, json};

fn props(kind: &str) -> Value {
    match kind {
        "charts/RadarChart" => {
            json!({"ariaLabel":"Radar data", "caption":"Coverage", "viewBox":"0 0 100 100", "gridPoints":"50,5 95,40 78,95 22,95 5,40", "points":"50,20 80,42 70,80 30,75 20,45"})
        }
        "charts/FunnelChart" | "charts/SankeyChart" => {
            json!({"ariaLabel":"Funnel data", "caption":"Conversion", "viewBox":"0 0 100 100", "links":[{"path":"M10 20H90V80H10Z"}], "nodes":[{"label":"Visitors", "x":10, "y":20, "width":10, "height":60, "labelY":15}]})
        }
        "charts/Bullet Chart" | "charts/ProgressChart" => {
            json!({"max":100, "value":"72", "target":"85"})
        }
        "charts/WaterfallChart" | "charts/Histogram" | "charts/BoxPlot" | "charts/ViolinPlot" => {
            json!({"ariaLabel":"Distribution", "caption":"Observed bins", "viewBox":"0 0 100 100", "bars":[{"x":10,"y":20,"width":30,"height":40},{"x":50,"y":40,"width":30,"height":60}]})
        }
        "charts/Treemap" | "charts/Sunburst" => {
            json!({"ariaLabel":"Allocation", "caption":"Declared tiles", "viewBox":"0 0 100 100", "items":[{"label":"Alpha", "x":0,"y":0,"width":50,"height":100,"textX":5,"textY":20},{"label":"Beta", "x":50,"y":0,"width":50,"height":100,"textX":55,"textY":20}]})
        }
        _ => unreachable!("covered static chart contract"),
    }
}

fn render<'a>(kind: &str, cx: &'a mut TestAppContext) -> &'a mut gpui::VisualTestContext {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "static-chart-contracts",
        "root": {"id": "chart", "type": kind, "props": props(kind)}
    }))
    .expect("valid static chart screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    vcx
}

#[gpui::test]
fn static_chart_contracts_render_declared_geometry(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    for (kind, selector) in [
        ("charts/RadarChart", "chart-radar"),
        ("charts/FunnelChart", "chart-funnel"),
        ("charts/SankeyChart", "chart-funnel"),
        ("charts/Bullet Chart", "chart-bullet"),
        ("charts/ProgressChart", "chart-bullet"),
        ("charts/WaterfallChart", "chart-waterfall"),
        ("charts/Histogram", "chart-histogram"),
        ("charts/BoxPlot", "chart-histogram"),
        ("charts/ViolinPlot", "chart-histogram"),
        ("charts/Treemap", "chart-treemap"),
        ("charts/Sunburst", "chart-treemap"),
    ] {
        let chart = render(kind, cx);
        let bounds = chart
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{kind} must render declared SVG geometry"));
        assert!(
            bounds.size.width > px(1.) && bounds.size.height > px(1.),
            "{kind} geometry must be visible"
        );
        if !matches!(kind, "charts/Bullet Chart" | "charts/ProgressChart") {
            assert!(
                chart.debug_bounds("chart-caption").is_some(),
                "{kind} keeps its declared caption"
            );
        }
    }
}
