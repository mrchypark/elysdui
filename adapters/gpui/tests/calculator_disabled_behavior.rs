use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, Modifiers, TestAppContext};
use serde_json::{json, Value};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "calculator-disabled",
        "root": {
            "id": "calculator",
            "type": "misc/Calculator",
            "props": {"disabled": disabled}
        }
    }))
    .expect("valid Calculator fixture")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, disabled: bool) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
}

fn key_disabled(vcx: &mut gpui::VisualTestContext, label: &str) -> Option<bool> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("Calculator accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find_map(|node| {
            let aria = &node["aria"];
            (aria["role"] == "Button" && aria["label"] == label)
                .then(|| aria["disabled"].as_bool())
                .flatten()
        })
}

#[gpui::test]
fn calculator_disabled_blocks_pointer_keyboard_and_focus_then_reenables(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, true);
    let one = vcx
        .debug_bounds("key-1")
        .expect("disabled key remains visible");
    vcx.simulate_click(one.center(), Modifiers::none());
    vcx.simulate_keystrokes("1");
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("calculator-0").is_some());
    assert!(vcx.debug_bounds("calculator-1").is_none());
    assert_eq!(key_disabled(vcx, "1"), Some(true));
    assert!(
        vcx.update(|window, cx| {
            window.focus_next(cx);
            window.focused(cx)
        })
        .is_none(),
        "disabled Calculator must not enter the tab order"
    );

    load(&view, vcx, false);
    assert_eq!(key_disabled(vcx, "1"), Some(false));
    let one = vcx.debug_bounds("key-1").expect("enabled key");
    vcx.simulate_click(one.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("calculator-1").is_some());
}
