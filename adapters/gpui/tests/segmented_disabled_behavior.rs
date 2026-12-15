use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::{Value, json};

#[gpui::test]
fn disabled_segmented_control_rejects_pointer_and_keyboard_selection(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "segmented-disabled",
        "root": {
            "id": "period", "type": "buttons/SegmentedControl",
            "props": {
                "disabled": true, "value": "day",
                "items": [
                    {"label": "Day", "value": "day"},
                    {"label": "Month", "value": "month"}
                ]
            }
        }
    }))
    .expect("valid disabled segmented screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();

    let month = vcx
        .debug_bounds("segment month")
        .expect("disabled month segment is rendered");
    vcx.simulate_click(month.center(), Modifiers::none());
    let focused = vcx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    assert!(focused.is_none(), "disabled segments are not tab stops");
    vcx.simulate_keystrokes("space enter right");
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("period"), Some(&json!("day")));
        assert!(view.events().is_empty());
    });

    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("run with GPUI_A11Y_ACTIVE=1")
    }))
    .expect("valid accessibility tree");
    let mut radios: Vec<_> = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter_map(|node| {
            let label = node["aria"]["label"].as_str()?;
            (label == "Day" || label == "Month")
                .then(|| (label, node["aria"]["disabled"].as_bool()))
        })
        .collect();
    radios.sort_unstable();
    assert_eq!(radios, vec![("Day", Some(true)), ("Month", Some(true))]);
}
