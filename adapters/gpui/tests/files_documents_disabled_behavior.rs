use std::{collections::BTreeMap, io::Read};

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use flate2::read::GzDecoder;
use gpui::{AppContext, KeyUpEvent, Keystroke, Modifiers, TestAppContext, px, size};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Fixture { name: String, props: BTreeMap<String, Value> }

fn fixture(name: &str) -> BTreeMap<String, Value> {
    let mut decoder = GzDecoder::new(&include_bytes!("../../gohtmx/testdata/catalogue_fixtures.json.gz")[..]);
    let mut raw = Vec::new();
    decoder.read_to_end(&mut raw).expect("decompress generated fixtures");
    serde_json::from_slice::<Vec<Fixture>>(&raw).expect("parse generated fixtures")
        .into_iter().find(|fixture| fixture.name == name).expect("fixture exists").props
}

fn screen(name: &str, disabled: bool) -> Screen {
    let mut props = fixture(name);
    props.insert("disabled".into(), json!(disabled));
    serde_json::from_value(json!({"version":"1", "id":"files-documents-disabled",
        "root":{"id":"widget", "type":name, "props":props}}))
        .expect("generated fixture remains contract-valid")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, name: &str, disabled: bool) {
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen(name, disabled), window, cx).unwrap()));
    vcx.run_until_parked();
}

fn action_state(vcx: &mut gpui::VisualTestContext, label: &str) -> (u64, bool, Vec<String>) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().expect("accessibility tree"))).expect("valid accessibility JSON");
    tree["nodes"].as_object().expect("accessibility nodes").values()
        .find(|node| node["aria"]["label"].as_str() == Some(label))
        .map(|node| (node["accesskit_id"].as_str().expect("live ID").parse().expect("numeric ID"), node["aria"]["disabled"].as_bool().unwrap_or(false), node["aria"]["on_action"].as_array().into_iter().flatten().filter_map(Value::as_str).map(ToOwned::to_owned).collect()))
        .unwrap_or_else(|| panic!("live control {label:?}"))
}

fn is_present(vcx: &mut gpui::VisualTestContext, label: &str) -> bool {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().expect("accessibility tree"))).expect("valid accessibility JSON");
    tree["nodes"].as_object().expect("accessibility nodes").values()
        .any(|node| node["aria"]["label"].as_str() == Some(label))
}

fn is_a11y_focused(vcx: &mut gpui::VisualTestContext, label: &str) -> bool {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().expect("accessibility tree"))).expect("valid accessibility JSON");
    let node_id = tree["nodes"].as_object().expect("accessibility nodes").iter()
        .find(|(_, node)| node["aria"]["label"].as_str() == Some(label))
        .map(|(id, _)| id.as_str())
        .unwrap_or_else(|| panic!("live control {label:?}"));
    ["gpui_focus", "active_descendant_focus"].into_iter()
        .any(|focus| tree[focus].as_str() == Some(node_id))
}

fn click_ax(vcx: &mut gpui::VisualTestContext, label: &str) {
    let (id, _, _) = action_state(vcx, label);
    vcx.update(|window, cx| window.simulate_a11y_action(gpui::accesskit::ActionRequest {
        action: gpui::AccessibleAction::Click, target_tree: gpui::accesskit::TreeId::ROOT,
        target_node: gpui::accesskit::NodeId(id), data: None,
    }, cx));
    vcx.run_until_parked();
}

fn activate_recent_file(vcx: &mut gpui::VisualTestContext) {
    let file = vcx.debug_bounds("list-item-Brief.md").expect("Brief.md row");
    vcx.simulate_click(file.center(), Modifiers::none());
    vcx.simulate_keystrokes("enter");
    let os = vcx.update(|_, cx| cx.platform_info().os);
    vcx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse_with_os("enter", os).expect("Enter key"),
    });
    vcx.run_until_parked();
}

fn asserts_family_disabled(
    cx: &mut TestAppContext,
    name: &str,
    event_label: &str,
    enabled_labels: &[&str],
    disabled_labels: &[&str],
    disabled_absent: &[&str],
) {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(1180.)));
    load(&view, vcx, name, false);
    for label in enabled_labels {
        let (_, disabled, actions) = action_state(vcx, label);
        assert!(!disabled, "{name} enabled {label} is available");
        assert!(actions.iter().any(|action| action == "Click"), "{name} enabled {label} is clickable");
    }
    click_ax(vcx, event_label);
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), 1, "enabled {name} {event_label} emits once"));
    load(&view, vcx, name, true);
    for label in disabled_labels {
        let (_, disabled, actions) = action_state(vcx, label);
        assert!(disabled, "{name} disabled {label} exposes unavailable semantics");
        assert!(!actions.iter().any(|action| action == "Click" || action == "Focus"), "{name} disabled {label} is not an AX action or tab stop");
    }
    for label in disabled_absent {
        assert!(!is_present(vcx, label), "{name} disabled omits its callback-owned {label} action");
    }
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty(), "disabled {name} preserves an empty event stream"));
    if disabled_labels.contains(&event_label) {
        click_ax(vcx, event_label);
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty(), "disabled {name} emits no events"));
    }
    load(&view, vcx, name, false);
    for label in enabled_labels {
        let (_, disabled, actions) = action_state(vcx, label);
        assert!(!disabled, "{name} reenables {label}");
        assert!(actions.iter().any(|action| action == "Click"), "{name} reenabled {label} is clickable");
    }
}

#[gpui::test]
fn files_and_documents_root_disabled_is_specific_to_each_live_action_family(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    asserts_family_disabled(cx, "files/Favorites", "Remove from favorites", &["Atrium", "Remove from favorites"], &["Atrium", "Remove from favorites"], &[]);
    asserts_family_disabled(cx, "files/DownloadManager", "Clear", &["Clear", "Pause", "Show in folder"], &["Clear"], &["Pause", "Show in folder"]);
    asserts_family_disabled(cx, "files/DuplicateFinder", "Downloads/Atrium.jpg", &["Remove marked", "Downloads/Atrium.jpg"], &["Remove marked", "Downloads/Atrium.jpg"], &[]);
    asserts_family_disabled(cx, "files/FileOperationProgress", "Pause", &["Pause", "Cancel"], &["Pause", "Cancel"], &[]);
    asserts_family_disabled(cx, "files/TransferQueue", "Pause", &["Pause", "Cancel"], &[], &["Pause", "Cancel"]);
    asserts_family_disabled(cx, "documents/PageCover", "Remove", &["Change cover", "Remove"], &["Change cover", "Remove"], &[]);
    asserts_family_disabled(cx, "documents/PrintPreview", "Print", &["Print", "Cancel"], &["Print", "Cancel"], &[]);
}

#[gpui::test]
fn recent_files_opens_only_after_the_declared_selection_and_enter_activation(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(1180.)));

    load(&view, vcx, "files/RecentFiles", false);
    let (_, disabled, actions) = action_state(vcx, "Brief.md");
    assert!(!disabled);
    assert!(actions.iter().any(|action| action == "Click"));
    activate_recent_file(vcx);
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1, "selected recent file activates once on Enter");
        assert_eq!(view.events()[0].value, json!("Brief.md"));
    });

    load(&view, vcx, "files/RecentFiles", true);
    let (_, disabled, actions) = action_state(vcx, "Brief.md");
    assert!(disabled);
    assert!(!actions.iter().any(|action| action == "Click" || action == "Focus"));
    activate_recent_file(vcx);
    assert!(!is_a11y_focused(vcx, "Brief.md"), "disabled recent file never receives AX focus");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty(), "disabled recent file does not open"));

    load(&view, vcx, "files/RecentFiles", false);
    activate_recent_file(vcx);
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), 1, "re-enabled recent file activates once"));
}
