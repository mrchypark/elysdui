use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

#[gpui::test]
fn sidebar_and_nav_item_remain_inside_a_max_rem_phone(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "navigation-sidebar-compact-layout",
        "root": {"id": "navigation", "type": "navigation/Sidebar Navigation", "props": {
            "items": [{"label": "A long navigation destination", "value": "files", "selected": true}]
        }}
    }))
    .expect("valid sidebar screen");
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    for width in [240., 402.] {
        vcx.simulate_resize(size(px(width), px(874.)));
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen.clone(), window, cx).unwrap()));
        vcx.run_until_parked();
        for selector in ["sidebar", "nav-item"] {
            let bounds = vcx.debug_bounds(selector).expect(selector);
            assert!(
                bounds.left() >= px(0.) && bounds.right() <= px(width),
                "{selector} must not escape the {width}px max-font viewport: {bounds:?}"
            );
        }
    }
}
