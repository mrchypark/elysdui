use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "todo-task-disabled",
        "root": {"id": "root", "type": "basic/stack", "props": {"horizontal": false}, "children": [
            {"id": "todos", "type": "documents/TodoItem", "props": {
                "disabled": disabled,
                "todos": [
                    {"id": "todo-a", "text": "Draft release notes", "checked": false},
                    {"id": "todo-b", "text": "Review accessibility", "checked": true}
                ]
            }},
            {"id": "todo-single", "type": "documents/TodoItem", "props": {
                "disabled": disabled, "title": "Single caller todo"
            }},
            {"id": "tasks", "type": "project/TaskItem", "props": {
                "disabled": disabled,
                "items": [
                    {"value": "task-a", "title": "Ship candidate", "done": false, "priority": "high"},
                    {"value": "task-b", "title": "Verify metadata", "done": true, "priority": "low"}
                ]
            }},
            {"id": "task-single", "type": "project/TaskItem", "props": {
                "disabled": disabled, "title": "Single caller task", "status": "open", "priority": "medium"
            }}
        ]}
    }))
    .expect("valid TodoItem and TaskItem disabled screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    disabled: bool,
) {
    load_screen(view, vcx, screen(disabled));
}

fn load_screen(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    screen: Screen,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn live_click_nodes(vcx: &mut gpui::VisualTestContext) -> Vec<(u64, bool, Vec<String>)> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter(|node| !node["aria"]["toggled"].is_null())
        .map(|node| {
            (
                node["accesskit_id"]
                    .as_str()
                    .expect("live accesskit ID")
                    .parse::<u64>()
                    .expect("numeric accesskit ID"),
                node["aria"]["disabled"]
                    .as_bool()
                    .expect("serialized disabled state"),
                node["aria"]["on_action"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect(),
            )
        })
        .collect()
}

fn toggled_states(vcx: &mut gpui::VisualTestContext) -> Vec<String> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    }))
    .expect("valid accessibility JSON");
    let mut states: Vec<_> = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter_map(|node| node["aria"]["toggled"].as_str().map(ToOwned::to_owned))
        .collect();
    states.sort();
    states
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

#[gpui::test]
fn disabled_todo_and_task_items_block_live_ax_and_pointer_changes_then_reenable(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(844.)));

    load(&view, vcx, true);
    let nodes = live_click_nodes(vcx);
    assert_eq!(nodes.len(), 6, "two list items and one singleton for each family expose live checkboxes");
    assert!(nodes.iter().all(|(_, disabled, actions)| {
        *disabled && !actions.iter().any(|action| action == "Click" || action == "Focus")
    }), "root disabled propagates to every TodoItem and TaskItem checkbox and removes its AX Click/Focus actions: {nodes:?}");
    let before_values = vcx.read_entity(&view, |view, _| view.values().clone());
    let before_toggles = toggled_states(vcx);
    for (accesskit_id, _, _) in nodes {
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
    }
    click(vcx, "todo-box Draft release notes");
    click(vcx, "task-box task-a");
    vcx.simulate_keystrokes("tab space enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty(), "disabled live AX, pointer, and keyboard input emit no changes");
        assert_eq!(view.values(), &before_values, "disabled input retains seeded caller values");
    });
    assert_eq!(toggled_states(vcx), before_toggles, "disabled AX actions retain each caller checked value");

    let mut aria_disabled = screen(true);
    for child in &mut aria_disabled.root.children {
        child.props.insert("disabled".into(), json!(false));
        child.props.insert("ariaDisabled".into(), json!(true));
    }
    let error = vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(aria_disabled, window, cx))
            .expect_err("TodoItem and TaskItem reject unsupported ariaDisabled")
    });
    assert!(error.message.contains("unknown property 'ariaDisabled'"));

    load(&view, vcx, false);
    let nodes = live_click_nodes(vcx);
    assert_eq!(nodes.len(), 6);
    assert!(nodes.iter().all(|(_, disabled, _)| !disabled));
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "todo-box Draft release notes");
    click(vcx, "task-box task-a");
    vcx.read_entity(&view, |view, _| {
        let events = &view.events()[before..];
        assert_eq!(events.len(), 2, "enabled controls emit exactly one change each");
        assert_eq!(events[0].node_id, "todo-a");
        assert_eq!(events[0].event, "change");
        assert_eq!(events[0].value, json!(true));
        assert_eq!(events[1].node_id, "task-a");
        assert_eq!(events[1].event, "change");
        assert_eq!(events[1].value, json!(true));
    });
}
