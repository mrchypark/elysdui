use std::{collections::BTreeMap, io::Read};

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use flate2::read::GzDecoder;
use gpui::{AppContext, TestAppContext, px, size};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Fixture { name: String, props: BTreeMap<String, Value> }

fn screen(name: &str, disabled: bool) -> Screen {
    let mut decoder = GzDecoder::new(&include_bytes!("../../gohtmx/testdata/catalogue_fixtures.json.gz")[..]);
    let mut raw = Vec::new();
    decoder.read_to_end(&mut raw).expect("decompress fixtures");
    let mut props = serde_json::from_slice::<Vec<Fixture>>(&raw).expect("parse fixtures")
        .into_iter().find(|fixture| fixture.name == name).expect("fixture").props;
    props.insert("disabled".into(), json!(disabled));
    serde_json::from_value(json!({"version":"1", "id":"git-disabled", "root":{"id":"git", "type":name, "props":props}}))
        .expect("valid generated git fixture")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, name: &str, disabled: bool) {
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen(name, disabled), window, cx).unwrap()));
    vcx.run_until_parked();
}

fn state(vcx: &mut gpui::VisualTestContext, label: &str) -> (u64, bool, Vec<String>) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())).unwrap();
    let node = tree["nodes"].as_object().unwrap().values()
        .find(|node| node["aria"]["label"].as_str() == Some(label)).unwrap_or_else(|| panic!("{label}"));
    (
        node["accesskit_id"].as_str().expect("live ID").parse().expect("numeric ID"),
        node["aria"]["disabled"].as_bool().unwrap_or(false),
        node["aria"]["on_action"].as_array().into_iter().flatten().filter_map(Value::as_str).map(ToOwned::to_owned).collect(),
    )
}

fn click_ax(vcx: &mut gpui::VisualTestContext, label: &str) {
    let (id, _, _) = state(vcx, label);
    vcx.update(|window, cx| window.simulate_a11y_action(gpui::accesskit::ActionRequest {
        action: gpui::AccessibleAction::Click,
        target_tree: gpui::accesskit::TreeId::ROOT,
        target_node: gpui::accesskit::NodeId(id),
        data: None,
    }, cx));
    vcx.run_until_parked();
}

fn asserts_reenable(
    cx: &mut TestAppContext,
    name: &str,
    event_label: &str,
    expected_value: Value,
    labels: &[&str],
) {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(1180.)));
    load(&view, vcx, name, false);
    for label in labels {
        let (_, disabled, actions) = state(vcx, label);
        assert!(!disabled && actions.iter().any(|action| action == "Click"), "enabled {name} {label}");
    }
    click_ax(vcx, event_label);
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1, "enabled {name} emits once");
        assert_eq!(view.events()[0].event, "change");
        assert_eq!(view.events()[0].value, expected_value);
    });
    load(&view, vcx, name, true);
    for label in labels {
        let (_, disabled, actions) = state(vcx, label);
        assert!(disabled && !actions.iter().any(|action| action == "Click" || action == "Focus"), "disabled {name} {label}");
    }
    let before = vcx.read_entity(&view, |view, _| (view.events().to_vec(), view.values().clone()));
    click_ax(vcx, event_label);
    vcx.simulate_keystrokes("tab enter");
    vcx.run_until_parked();
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none(), "disabled {name} has no tab stop");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events(), before.0.as_slice(), "disabled {name} emits no events");
        assert_eq!(view.values(), &before.1, "disabled {name} retains values");
    });
    load(&view, vcx, name, false);
    for label in labels { assert!(!state(vcx, label).1, "reenabled {name} {label}"); }
    click_ax(vcx, event_label);
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), 1, "reenabled {name} emits once"));
}

#[gpui::test]
fn commit_graph_and_three_way_merge_disable_live_choices_and_reenable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    asserts_reenable(cx, "git/CommitGraph", "Caller parent", json!("commit-parent"), &["Caller parent", "Caller child"]);
    asserts_reenable(cx, "git/ThreeWayMerge", "Take ours", json!({"conflict": 0, "take": "Ours"}), &["Take ours", "Take theirs", "Take both"]);
}
