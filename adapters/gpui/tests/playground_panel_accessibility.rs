use std::{fs, io::Read, path::PathBuf};

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use flate2::read::GzDecoder;
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::{Value, json};

#[gpui::test]
fn playground_fixture_pair_has_distinct_accessibility_scopes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let fixture_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("gohtmx")
        .join("testdata")
        .join("catalogue_fixtures.json.gz");
    let fixture_bytes = fs::read(fixture_path).expect("read catalogue fixtures");
    let mut decoder = GzDecoder::new(&fixture_bytes[..]);
    let mut fixture_json = Vec::new();
    decoder
        .read_to_end(&mut fixture_json)
        .expect("decompress catalogue fixtures");
    let fixtures: Vec<Value> = serde_json::from_slice(&fixture_json).expect("parse catalogue fixtures");
    let props: Vec<Value> = fixtures
        .into_iter()
        .filter(|fixture| fixture["name"] == "tooling/PlaygroundPanel")
        .map(|fixture| fixture["props"].clone())
        .collect();
    assert_eq!(props.len(), 2, "expected two tooling/PlaygroundPanel fixtures");
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "playground-fixture-pair",
        "root": {
            "id": "stack-root",
            "type": "basic/stack",
            "props": {"horizontal": false},
            "children": [
                {"id": "item-26-23", "type": "tooling/PlaygroundPanel", "props": props[0]},
                {"id": "item-26-24", "type": "tooling/PlaygroundPanel", "props": props[1]}
            ]
        }
    }))
    .expect("valid PlaygroundPanel fixture-pair screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let tree = vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("run with GPUI_A11Y_ACTIVE=1")
    });
    assert_eq!(tree.matches("Playground panel").count(), 2);
}
