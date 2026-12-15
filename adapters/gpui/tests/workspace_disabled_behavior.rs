use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "workspace-disabled",
        "root": {"id": "workspace", "type": "layout/Workspace", "props": {
            "disabled": disabled, "saveLabel": "Save caller layout", "restoreLabel": "Restore caller layout"
        }}
    }))
    .expect("valid Workspace screen")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, disabled: bool) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(disabled), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn tree(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    }))
    .expect("valid accessibility JSON")
}

fn action_node(tree: &Value, label: &str) -> u64 {
    tree["nodes"]
        .as_object()
        .expect("nodes")
        .values()
        .find(|node| node["aria"]["label"] == label)
        .and_then(|node| node["accesskit_id"].as_str())
        .expect("actionable accessibility node")
        .parse()
        .expect("numeric accessibility node ID")
}

fn pane_control_semantics(tree: &Value) -> Vec<Value> {
    let mut controls = tree["nodes"]
        .as_object()
        .expect("nodes")
        .values()
        .filter_map(|node| {
            let aria = node["aria"].as_object()?;
            let label = aria.get("label")?.clone();
            Some(json!({
                "role": aria.get("role"),
                "label": label,
                "disabled": aria.get("disabled"),
                "description": aria.get("description"),
                "actions": aria.get("on_action"),
            }))
        })
        .collect::<Vec<_>>();
    controls.sort_by_key(|control| control.to_string());
    controls
}

#[gpui::test]
fn disabled_workspace_keeps_read_only_content_and_hides_pane_mutations(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, true);
    let before = tree(vcx);
    let before_controls = pane_control_semantics(&before);
    for label in ["Save caller layout", "Restore caller layout"] {
        assert!(
            before["nodes"].as_object().expect("nodes").values().any(|node| {
                node["aria"]["label"] == label && node["aria"]["disabled"] == true
            }),
            "disabled Workspace exposes {label} as disabled"
        );
    }
    for label in ["panel-right", "panel-bottom"] {
        assert!(
            before["nodes"].as_object().expect("nodes").values().any(|node| {
                node["aria"]["label"] == label && node["aria"]["disabled"] == true
            }),
            "disabled Workspace exposes {label} as disabled"
        );
    }
    let disabled_split = action_node(&before, "panel-right");
    vcx.update(|window, cx| {
        window.simulate_a11y_action(
            gpui::accesskit::ActionRequest {
                action: gpui::AccessibleAction::Click,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: gpui::accesskit::NodeId(disabled_split),
                data: None,
            },
            cx,
        );
    });
    vcx.simulate_click(gpui::point(px(20.), px(110.)), Modifiers::none());
    vcx.simulate_keystrokes("tab enter space");
    vcx.run_until_parked();
    assert_eq!(
        pane_control_semantics(&tree(vcx)),
        before_controls,
        "disabled AX, pointer, and keyboard input retain the pane controls and their semantics"
    );
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    load(&view, vcx, false);
    let enabled_tree = tree(vcx);
    let split = action_node(&enabled_tree, "panel-right");
    vcx.update(|window, cx| {
        window.simulate_a11y_action(
            gpui::accesskit::ActionRequest {
                action: gpui::AccessibleAction::Click,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: gpui::accesskit::NodeId(split),
                data: None,
            },
            cx,
        );
    });
    vcx.run_until_parked();
    assert!(
        tree(vcx)["nodes"]
            .as_object()
            .expect("nodes")
            .values()
            .filter(|node| node["aria"]["label"] == "panel-right")
            .count()
            >= 2,
        "enabled split-right creates a second pane with its own control"
    );
}
