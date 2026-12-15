use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(kind: &str, props: Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "caller-tooling-navigation",
        "root": {"id": "caller", "type": kind, "props": props}
    }))
    .expect("valid caller screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(1180.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(kind, props), window, cx).unwrap();
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn a11y(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    }))
    .expect("valid accessibility JSON")
}

#[gpui::test]
fn event_logger_consumes_caller_label_value_placeholder_and_disabled(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (_, vcx) = load(
        cx,
        "tooling/EventLogger",
        json!({
            "content": "Caller watches this box",
            "label": "Caller event field",
            "value": "caller initial",
            "placeholder": "Caller placeholder",
            "disabled": true
        }),
    );

    let tree = a11y(vcx);
    let field = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find(|node| node["aria"]["label"] == "Caller event field")
        .expect("caller EventLogger input");
    assert_eq!(field["aria"]["role"], "TextInput");
    assert_eq!(field["aria"]["disabled"], true);
    assert_eq!(field["aria"]["value"], "caller initial");

    let (_, vcx) = load(
        cx,
        "tooling/EventLogger",
        json!({"placeholder": "Caller placeholder"}),
    );
    let tree = a11y(vcx);
    assert!(tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .any(|node| node["aria"]["label"] == "Caller placeholder"));
}

#[gpui::test]
fn quick_open_is_closed_until_triggered_then_uses_caller_item_and_action(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "navigation/QuickOpen",
        json!({"label":"Caller open", "items":[{
            "label":"caller.rs", "value":"src/caller.rs", "selected":true
        }]}),
    );

    let trigger = vcx
        .debug_bounds("catalogue-palette-open-caller")
        .expect("closed QuickOpen exposes only its caller trigger");
    assert!(vcx.debug_bounds("palette-row-0").is_none());
    vcx.simulate_click(trigger.center(), Modifiers::none());
    vcx.run_until_parked();

    let item = vcx
        .debug_bounds("palette-row-0")
        .expect("opening QuickOpen renders the caller item");
    vcx.simulate_click(item.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "ely:action" && event.value == json!("src/caller.rs")
        }));
    });
}
