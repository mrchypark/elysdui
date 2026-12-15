use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn load<'a>(
    cx: &'a mut TestAppContext,
    id: &str,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": id,
        "root": {"id": "duration", "type": "forms/DurationPicker", "props": props}
    }))
    .expect("valid duration screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(640.), px(480.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn a11y(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
        .expect("valid accessibility JSON")
}

fn role_count(tree: &Value, role: &str) -> usize {
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter(|node| node["aria"]["role"] == role)
        .count()
}

fn edit_first_number(vcx: &mut gpui::VisualTestContext, text: &str) {
    let bounds = vcx
        .debug_bounds("number-root")
        .expect("duration number field");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input(text);
    vcx.run_until_parked();
}

#[gpui::test]
fn duration_parts_win_over_scalar_values_and_emit_caller_named_fields(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "duration-parts",
        json!({
            "label": "duration 90 min",
            "value": "30",
            "unit": "minutes",
            "options": [{"label": "Minutes", "value": "minutes"}],
            "durationParts": [
                {"name": "hours", "label": "h", "value": "1", "max": "9999"},
                {"name": "minutes", "label": "m", "value": "30", "max": "59"}
            ],
            "disabled": false
        }),
    );

    let tree = a11y(vcx);
    assert_eq!(
        role_count(&tree, "TextInput"),
        2,
        "each caller duration part renders its own number field"
    );
    assert!(
        !tree.to_string().contains("Minutes"),
        "the scalar unit selector is not rendered beside duration parts"
    );

    edit_first_number(vcx, "5");
    vcx.read_entity(&view, |view, _| {
        let value = view
            .value("duration")
            .expect("duration state")
            .as_object()
            .expect("duration state object");
        assert_eq!(
            value.keys().map(String::as_str).collect::<Vec<_>>(),
            vec!["hours", "minutes"],
            "a part change keeps both raw caller part names"
        );
        let edited = if value["hours"] == 5.0 { "hours" } else { "minutes" };
        let kept = if edited == "hours" { "minutes" } else { "hours" };
        let expected_kept = if kept == "hours" { json!(1.0) } else { json!(30.0) };
        assert_eq!(value[kept], expected_kept, "the other caller part keeps its value");
        let event = view.events().last().expect("duration change");
        assert_eq!(event.node_id, "duration");
        assert_eq!(event.component_type, "forms/DurationPicker");
        assert_eq!(event.event, "change");
        assert_eq!(
            event.value,
            json!({"hours": value["hours"], "minutes": value["minutes"]}),
            "the event carries the same caller-named compound value"
        );
    });
}

#[gpui::test]
fn duration_scalar_without_parts_emits_value_and_unit_together(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "duration-scalar",
        json!({
            "label": "duration 30 min",
            "value": "30",
            "unit": "minutes",
            "options": [
                {"label": "Minutes", "value": "minutes"},
                {"label": "Hours", "value": "hours"}
            ],
            "disabled": false
        }),
    );

    let tree = a11y(vcx);
    assert_eq!(
        role_count(&tree, "TextInput"),
        1,
        "a scalar duration renders one number field"
    );

    edit_first_number(vcx, "45");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.value("duration"),
            Some(&json!({"value": 45.0, "unit": "minutes"})),
            "a scalar change keeps the caller unit"
        );
    });
}

#[gpui::test]
fn disabled_duration_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "duration-disabled",
        json!({
            "label": "duration 30 min",
            "durationParts": [{"name": "minutes", "label": "m", "value": "30", "max": "59"}],
            "disabled": true
        }),
    );

    edit_first_number(vcx, "44");
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().is_empty(),
            "a disabled duration field emits no caller change"
        );
        assert_eq!(view.value("duration"), None, "disabled state stays controlled");
    });
}
