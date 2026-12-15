use std::{fs, io::Read, path::PathBuf};

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use flate2::read::GzDecoder;
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../gohtmx/testdata/catalogue_fixtures.json.gz");
    let compressed = fs::read(path).unwrap();
    let mut bytes = Vec::new();
    GzDecoder::new(&compressed[..]).read_to_end(&mut bytes).unwrap();
    let fixtures: Vec<Value> = serde_json::from_slice(&bytes).unwrap();
    let mut props = fixtures.iter().find(|fixture| {
        fixture["name"] == "devtools/GraphQLExplorer"
    }).unwrap()["props"].clone();
    props["disabled"] = json!(disabled);
    serde_json::from_value(json!({
        "version":"1", "id":"graphql-disabled-response",
        "root":{"id":"control","type":"devtools/GraphQLExplorer","props":props}
    })).unwrap()
}

fn response_root(vcx: &mut gpui::VisualTestContext) -> Value {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().unwrap()
    })).unwrap();
    tree["nodes"].as_object().unwrap().values()
        .find(|node| node["aria"]["role"] == "TreeItem" && node["aria"]["label"] == "$")
        .expect("the response remains readable").clone()
}

#[gpui::test]
fn graphql_response_tree_expansion_is_disabled_and_reenables(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(1180.)));
    for disabled in [false, true, false] {
        vcx.update(|window, cx| view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx).unwrap();
        }));
        vcx.run_until_parked();
        let before = response_root(vcx);
        let actions: Vec<_> = before["aria"]["on_action"].as_array()
            .into_iter().flatten().filter_map(Value::as_str).collect();
        assert_eq!(actions.contains(&"Click"), !disabled);
        let id = before["accesskit_id"].as_str().unwrap().parse::<u64>().unwrap();
        vcx.update(|window, cx| window.simulate_a11y_action(gpui::accesskit::ActionRequest {
            action: gpui::AccessibleAction::Click,
            target_tree: gpui::accesskit::TreeId::ROOT,
            target_node: gpui::accesskit::NodeId(id), data: None,
        }, cx));
        vcx.run_until_parked();
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        let after = response_root(vcx);
        let expanded = before["aria"]["expanded"].as_bool().expect("response root is a branch");
        assert_eq!(after["aria"]["expanded"], if disabled { expanded } else { !expanded },
            "enabled response branch activation toggles expansion; disabled activation is inert");
        if disabled {
            assert!(!actions.contains(&"Focus"));
        }
    }
}
