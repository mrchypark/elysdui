use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

#[gpui::test]
fn disabled_api_request_builder_marks_visible_controls_disabled(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "disabled-request",
        "root": {"id": "request", "type": "devtools/ApiRequestBuilder", "props": {
            "disabled": true, "endpoint": "https://api.example.test/items", "method": "GET",
            "devtools": {"requests": [{"key": "request", "method": "GET", "url": "https://api.example.test/items"}]}
        }}
    }))
    .expect("manifest-valid disabled ApiRequestBuilder screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen.clone(), window, cx).unwrap()));
    vcx.run_until_parked();
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    }))
    .expect("valid accessibility JSON");
    let actionable: Vec<&Value> = tree["nodes"].as_object().expect("nodes").values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["on_action"].as_array().is_some_and(|actions| !actions.is_empty()))
        .collect();
    assert!(!actionable.is_empty(), "request controls remain visible");
    assert!(actionable.iter().all(|aria| aria["disabled"] == true), "disabled request controls: {actionable:?}");
    let send = vcx.debug_bounds("api-request-send").unwrap();
    vcx.simulate_click(send.center(), Modifiers::none());
    vcx.simulate_keystrokes("tab space enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none(), "disabled request controls cannot receive keyboard focus");

    let mut enabled = screen;
    enabled.root.props.insert("disabled".into(), json!(false));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(enabled, window, cx).unwrap()));
    vcx.run_until_parked();
    let send = vcx.debug_bounds("api-request-send").unwrap();
    vcx.simulate_click(send.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let events: Vec<_> = view.events().iter().filter(|event| event.event == "ely:action").collect();
        assert_eq!(events.len(), 1, "reenabled Send emits exactly once");
        assert_eq!(events[0].value["url"], "https://api.example.test/items");
    });
}
