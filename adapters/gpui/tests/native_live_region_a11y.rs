//! Runtime accessibility contract for the native LiveRegion.
use ely_gpui_component::init_for_tests;
use elysdui_gpui::{
    catalogue::CatalogueView,
    dashboard::Screen,
};
use gpui::TestAppContext;
use serde_json::{Value, json};

#[gpui::test]
fn live_region_exposes_status_role_text_and_empty_text(cx: &mut TestAppContext) {
    // GPUI only records its debug accessibility tree when this opt-in is set
    // before the first frame; this test binary contains no other test.
    unsafe { std::env::set_var("GPUI_A11Y_ACTIVE", "1"); }
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);
    for (text, assertive, visible) in [("Ready", true, true), ("Queued", false, true), ("", true, false)] {
        let screen: Screen = serde_json::from_value(json!({
            "version": "1",
            "id": "live-region",
            "root": {"id": "fixture", "type": "kit/LiveRegion",
                     "props": {"text": text, "assertive": assertive}}
        }))
        .unwrap();
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
        });
        vcx.run_until_parked();
        let raw = vcx.update(|window, _| window.debug_a11y_tree_json().expect("accessibility tree"));
        let tree: Value = serde_json::from_str(&raw).unwrap();
        let node = tree["nodes"].as_object().unwrap().values()
            .find(|node| node["aria"]["role"] == "Status")
            .expect("live region must expose the Status role");
        if visible {
            assert_eq!(node["aria"]["label"], text);
            assert_eq!(node["aria"]["value"], text);
        } else {
            assert!(node["aria"].get("label").is_none());
            assert!(node["aria"].get("value").is_none());
        }
    }
}
