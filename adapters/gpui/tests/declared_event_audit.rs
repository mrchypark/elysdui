//! Exercises declared component events through the accessibility action surface.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, TestAppContext, VisualTestContext, accesskit::{Action, ActionRequest, NodeId, TreeId},
    size,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Target {
    name: String,
    #[serde(default)]
    props: BTreeMap<String, Value>,
}

fn actions(vcx: &mut VisualTestContext) -> Vec<(u64, Vec<String>)> {
    let Some(raw) = vcx.update(|window, _| window.debug_a11y_tree_json()) else {
        return Vec::new();
    };
    let Ok(tree) = serde_json::from_str::<Value>(&raw) else {
        return Vec::new();
    };
    let Some(nodes) = tree.get("nodes").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for node in nodes.values() {
        let Some(id) = node
            .get("accesskit_id")
            .and_then(Value::as_str)
            .and_then(|value| value.parse::<u64>().ok())
        else {
            continue;
        };
        let Some(aria) = node.get("aria") else {
            continue;
        };
        if aria.get("disabled").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let names = aria
            .get("on_action")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|action| matches!(*action, "Click" | "Focus"))
            .map(ToOwned::to_owned)
            .collect::<Vec<_>>();
        if !names.is_empty() {
            result.push((id, names));
        }
    }
    result
}

#[gpui::test]
#[ignore = "Run with SDUI_EVENT_TARGETS and SDUI_EVENT_A11Y_REPORT"]
fn declared_events_fire_from_accessible_actions(cx: &mut TestAppContext) {
    let targets_path = std::env::var("SDUI_EVENT_TARGETS").expect("targets JSON path");
    let report_path = std::env::var("SDUI_EVENT_A11Y_REPORT").expect("event report path");
    let targets: Vec<Target> =
        serde_json::from_slice(&fs::read(&targets_path).expect("read event targets"))
            .expect("decode event targets");
    cx.update(ely_gpui_component::init_for_tests);
    cx.update(gpui_kit::init);
    let mut report = String::new();
    for (index, target) in targets.into_iter().enumerate() {
        let screen: Screen = serde_json::from_value(json!({
            "version": "1",
            "id": format!("event-audit-{index}"),
            "root": {
                "id": "audit-root",
                "type": "basic/stack",
                "children": [{
                    "id": "fixture",
                    "type": target.name,
                    "props": target.props
                }]
            }
        }))
        .expect("event audit screen");
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(gpui::px(390.), gpui::px(844.)));
        if let Err(error) = vcx.update(|window, cx| {
            view.update(cx, |view, cx| view.load_screen(screen, window, cx))
        }) {
            eprintln!("event audit load failed for {}: {}", target.name, error.message);
            continue;
        }
        vcx.run_until_parked();
        let mut clicked = BTreeSet::new();
        for _ in 0..24 {
            let candidate = actions(vcx)
                .into_iter()
                .find(|(id, _)| clicked.insert(*id));
            let Some((id, names)) = candidate else {
                break;
            };
            let action = if names.iter().any(|name| name == "Click") {
                Action::Click
            } else {
                Action::Focus
            };
            vcx.update(|window, cx| {
                window.simulate_a11y_action(
                    ActionRequest {
                        action,
                        target_tree: TreeId::ROOT,
                        target_node: NodeId(id),
                        data: None,
                    },
                    cx,
                );
            });
            vcx.run_until_parked();
        }
        let events = vcx.read_entity(&view, |view, _| {
            view.events()
                .iter()
                .filter(|event| event.component_type == target.name)
                .map(|event| {
                    json!({
                        "component_type": event.component_type,
                        "event": event.event,
                        "value": event.value
                    })
                })
                .collect::<Vec<_>>()
        });
        if !events.is_empty() {
            report.push_str(
                &(serde_json::to_string(&json!({"contract": target.name, "events": events}))
                    .expect("encode event report")
                    + "\n"),
            );
        }
    }
    fs::write(PathBuf::from(report_path), report).expect("write accessibility event report");
}
