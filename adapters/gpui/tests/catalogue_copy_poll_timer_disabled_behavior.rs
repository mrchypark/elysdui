use std::time::Duration;

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(id: &str, kind: &str, props: Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": id,
        "root": {"id": "control", "type": kind, "props": props}
    }))
    .expect("valid catalogue screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    id: &str,
    kind: &str,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(id, kind, props), window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn copy_controls(vcx: &mut gpui::VisualTestContext) -> Vec<(u64, bool, Vec<String>)> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter(|node| {
            node["aria"]["role"]
                .as_str()
                .is_some_and(|role| role.eq_ignore_ascii_case("button"))
                && node["aria"]["label"]
                    .as_str()
                    .is_some_and(|label| label.eq_ignore_ascii_case("copy"))
        })
        .map(|node| {
            let actions = node["aria"]["on_action"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect();
            (
                node["accesskit_id"]
                    .as_str()
                    .expect("copy accesskit ID")
                    .parse()
                    .expect("numeric copy accesskit ID"),
                node["aria"]["disabled"]
                    .as_bool()
                    .expect("serialized copy disabled state"),
                actions,
            )
        })
        .collect()
}

fn accessible(vcx: &mut gpui::VisualTestContext, label: &str) -> (u64, bool) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    }))
    .expect("valid accessibility JSON");
    let node = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find(|node| node["aria"]["label"] == label)
        .unwrap_or_else(|| panic!("accessible {label}: {tree}"));
    (
        node["accesskit_id"]
            .as_str()
            .expect("accesskit ID")
            .parse()
            .expect("numeric accesskit ID"),
        node["aria"]["disabled"]
            .as_bool()
            .expect("serialized disabled state"),
    )
}

fn toggled(vcx: &mut gpui::VisualTestContext, label: &str) -> String {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find(|node| node["aria"]["label"] == label)
        .unwrap_or_else(|| panic!("accessible {label}: {tree}"))["aria"]["toggled"]
        .as_str()
        .expect("serialized toggled state")
        .to_owned()
}

fn ax_click(vcx: &mut gpui::VisualTestContext, accesskit_id: u64) {
    vcx.update(|window, cx| {
        window.simulate_a11y_action(
            gpui::accesskit::ActionRequest {
                action: gpui::AccessibleAction::Click,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: gpui::accesskit::NodeId(accesskit_id),
                data: None,
            },
            cx,
        );
    });
    vcx.run_until_parked();
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn radio_choice_selector(index: usize) -> &'static str {
    Box::leak(
        format!(
            "radio-choice-{:?}",
            gpui::ElementId::from(("radio", index))
        )
        .into_boxed_str(),
    )
}

#[gpui::test]
fn disabled_catalogue_copy_controls_keep_clipboard_and_focus_inert_then_copy_caller_value(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for (id, kind) in [
        ("coordinate", "basic/coordinate-display"),
        ("mapcoordinate", "maps/CoordinateDisplay"),
        ("copytext", "typography/CopyableText"),
        ("clipboard", "primitives/Clipboard"),
    ] {
        let value = format!("caller-{id}");
        let (view, vcx) = load(cx, id, kind, json!({"disabled": true, "value": value.clone()}));
        vcx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("sentinel".into())));
        let copies = copy_controls(vcx);
        let expected = usize::from(kind == "primitives/Clipboard") + 1;
        assert_eq!(copies.len(), expected, "{kind} exposes every native copy button");
        for (copy, disabled, actions) in copies {
            assert!(disabled, "{kind} copy control exposes disabled accessibility state");
            assert!(
                !actions.iter().any(|action| action == "Focus"),
                "disabled {kind} copy control is not an AX focus target: {actions:?}"
            );
            ax_click(vcx, copy);
        }
        click(vcx, "copy-action");
        assert_eq!(
            vcx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("sentinel"),
            "disabled {kind} cannot replace the clipboard"
        );
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

        let (view, vcx) = load(cx, id, kind, json!({"disabled": false, "value": value.clone()}));
        assert!(
            copy_controls(vcx).iter().all(|(_, disabled, _)| !disabled),
            "enabled {kind} copy controls are calibrated"
        );
        click(vcx, "copy-action");
        assert_eq!(
            vcx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some(value.as_str()),
            "enabled {kind} copies its caller value"
        );
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    }
}

#[gpui::test]
fn disabled_poll_keeps_choices_and_vote_inert_then_emits_the_selected_index(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let props = |disabled| json!({
        "disabled": disabled,
        "label": "Caller poll",
        "options": [
            {"value": "first", "label": "First choice"},
            {"value": "second", "label": "Second choice"}
        ]
    });
    let (view, vcx) = load(cx, "poll", "misc/Poll", props(true));
    let (choice, disabled) = accessible(vcx, "First choice");
    assert!(disabled, "disabled poll choice exposes disabled semantics");
    let before = vcx.update(|window, _| {
        let tree: Value = serde_json::from_str(&window.debug_a11y_tree_json().unwrap()).unwrap();
        tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .find(|node| node["aria"]["label"] == "First choice")
            .unwrap()["aria"]["toggled"]
            .clone()
    });
    ax_click(vcx, choice);
    click(vcx, radio_choice_selector(0));
    click(vcx, "poll-action");
    let after = vcx.update(|window, _| {
        let tree: Value = serde_json::from_str(&window.debug_a11y_tree_json().unwrap()).unwrap();
        tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .find(|node| node["aria"]["label"] == "First choice")
            .unwrap()["aria"]["toggled"]
            .clone()
    });
    assert_eq!(after, before, "disabled poll keeps its selected state");
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty());
        assert!(view.values().is_empty());
    });

    let (view, vcx) = load(cx, "poll", "misc/Poll", props(false));
    assert!(!accessible(vcx, "First choice").1);
    assert_eq!(toggled(vcx, "First choice"), "False");
    click(vcx, radio_choice_selector(0));
    assert_eq!(
        toggled(vcx, "First choice"),
        "True",
        "physical Radio-row click selects the Vote target before pressing Vote"
    );
    click(vcx, "poll-action");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1);
        assert_eq!(view.events()[0].node_id, "control");
        assert_eq!(view.events()[0].event, "change");
        assert_eq!(view.events()[0].value, json!(0));
    });
}

#[gpui::test]
fn disabled_stopwatch_stays_at_zero_then_start_and_pause_follow_the_test_clock(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, "stopwatch", "misc/Stopwatch", json!({"disabled": true}));
    let (start, disabled) = accessible(vcx, "Start");
    assert!(disabled, "disabled stopwatch Start exposes disabled semantics");
    ax_click(vcx, start);
    click(vcx, "stopwatch-toggle");
    click(vcx, "stopwatch-side");
    assert!(vcx.debug_bounds("stopwatch-00:00.0").is_some(), "disabled stopwatch remains at zero");
    assert!(vcx.debug_bounds("stopwatch-side").is_some(), "disabled stopwatch never enables Lap or Pause");
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    let (view, vcx) = load(cx, "stopwatch", "misc/Stopwatch", json!({"disabled": false}));
    assert!(!accessible(vcx, "Start").1);
    click(vcx, "stopwatch-toggle");
    assert!(!accessible(vcx, "Pause").1, "Start changes the control to Pause");
    vcx.executor().advance_clock(Duration::from_millis(200));
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("stopwatch-00:00.2").is_some(), "test clock advances the displayed stopwatch");
    click(vcx, "stopwatch-toggle");
    assert!(!accessible(vcx, "Start").1, "Pause returns the control to Start");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
