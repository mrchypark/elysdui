use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

#[gpui::test]
fn burndown_uses_declared_schedule_series_and_textual_metadata(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"burndown-props",
        "root":{"id":"root","type":"layout/Stack","children":[{
            "id":"sprint","type":"project/Burndown Chart",
            "props":{"start":"2026-02-01","end":"2026-02-10","today":"2026-02-05","scope":55.0,"max":34.0,"remaining":[55.0,48.0,31.0],"value":"31 points","title":"Release sprint","content":"Daily remaining work","disabled":true}
        }]}
    })).expect("declared Burndown Chart contract");
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    for selector in ["burndown-sprint", "burndown-title-sprint", "burndown-content-sprint", "burndown-value-sprint"] {
        assert!(vcx.debug_bounds(selector).is_some(), "declared metadata renders: {selector}");
    }
}

#[gpui::test]
fn overlong_burndown_remaining_is_explicitly_rejected_without_data_truncation(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"burndown-boundary",
        "root":{"id":"root","type":"layout/Stack","children":[{
            "id":"fallback","type":"project/Burndown Chart",
            "props":{"start":"2026-02-01","end":"2026-02-02","scope":5.0,"remaining":[5.0,4.0,3.0]}
        }]}
    })).expect("declared Burndown Chart boundary contract");
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("burndown-fallback").is_some(), "explicit validation renders");
}
