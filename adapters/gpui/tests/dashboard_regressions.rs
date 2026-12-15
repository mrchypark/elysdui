use std::collections::BTreeMap;

use ely_gpui_component::dashboard::Tile;
use elysdui_gpui::dashboard::{
    DashboardRenderer, DashboardSpec, PersesDocument, Screen, ScreenNode,
};
use serde_json::{Value, json};

fn node(id: &str) -> ScreenNode {
    ScreenNode {
        id: id.into(),
        node_type: "data/StatSummary".into(),
        props: BTreeMap::new(),
        bindings: BTreeMap::new(),
        children: Vec::new(),
        event: None,
        events: Vec::new(),
        use_template: None,
        params: BTreeMap::new(),
        param_bindings: BTreeMap::new(),
        slots: BTreeMap::new(),
        when: None,
        repeat: None,
    }
}

fn dashboard(children: Vec<ScreenNode>) -> Screen {
    Screen {
        version: "1".into(),
        id: "dashboard-test".into(),
        loader: None,
        templates: BTreeMap::new(),
        root: ScreenNode {
            id: "dashboard-grid".into(),
            node_type: "dashboard/DashboardGrid".into(),
            props: BTreeMap::new(),
            bindings: BTreeMap::new(),
            children,
            event: None,
            events: Vec::new(),
            use_template: None,
            params: BTreeMap::new(),
            param_bindings: BTreeMap::new(),
            slots: BTreeMap::new(),
            when: None,
            repeat: None,
        },
    }
}

#[test]
fn rejects_zero_tiles_and_child_tile_key_mismatches() {
    let screen = dashboard(vec![node("widget-stat")]);

    let err = DashboardRenderer::validate_grid(
        &screen,
        &[Tile {
            key: "stat".into(),
            x: 0,
            y: 0,
            w: 0,
            h: 1,
        }],
    )
    .expect_err("zero-width tiles must not reach DashboardGrid");
    assert!(err.message.contains("non-zero"));

    let err = DashboardRenderer::validate_grid(&screen, &[Tile::new("other", (0, 0), (1, 1))])
        .expect_err("children without tiles must be reported");
    assert_eq!(err.message, "Missing dashboard tile for child 'stat'.");

    let err = DashboardRenderer::validate_grid(
        &screen,
        &[
            Tile::new("stat", (0, 0), (1, 1)),
            Tile::new("stat", (1, 0), (1, 1)),
        ],
    )
    .expect_err("duplicate tiles must be reported");
    assert_eq!(err.message, "Duplicate dashboard tile key 'stat'.");

    let err = DashboardRenderer::validate_grid(
        &screen,
        &[
            Tile::new("stat", (0, 0), (1, 1)),
            Tile::new("extra", (1, 0), (1, 1)),
        ],
    )
    .expect_err("tiles without children must be reported");
    assert_eq!(err.message, "Missing dashboard child for tile 'extra'.");

    let err = DashboardRenderer::validate_grid(
        &dashboard(vec![node("widget-stat"), node("stat")]),
        &[Tile::new("stat", (0, 0), (1, 1))],
    )
    .expect_err("duplicate child keys must be reported");
    assert_eq!(err.message, "Duplicate dashboard child key 'stat'.");
}

#[test]
fn perses_extensions_and_escaped_panel_refs_round_trip() {
    let source = json!({
        "kind": "Dashboard",
        "metadata": { "name": "ops", "metadataExtension": true },
        "topLevelExtension": { "retained": true },
        "spec": {
            "display": { "name": "Ops", "displayExtension": 1 },
            "bodyExtension": [1, 2],
            "panels": {
                "cpu/main~prod": {
                    "kind": "Panel",
                    "panelExtension": "keep",
                    "spec": {
                        "display": { "name": "CPU" },
                        "plugin": { "kind": "StatChart", "spec": { "metrics": [] } }
                    }
                }
            },
            "layouts": [{
                "kind": "Grid",
                "spec": {
                    "columns": 12,
                    "items": [{
                        "x": 0, "y": 0, "width": 3, "height": 2,
                        "content": { "$ref": "#/spec/panels/cpu~1main~0prod" }
                    }]
                }
            }],
            "duration": "1h",
            "timezone": "UTC"
        }
    });

    assert!(DashboardSpec::from_perses_json(&source.to_string()).is_err());
    let mut document =
        PersesDocument::from_perses_json(&source.to_string()).expect("valid Perses spec");
    assert_eq!(
        document.dashboard.tiles(false)[0].key.to_string(),
        "cpu/main~prod"
    );
    let round_trip: Value = serde_json::from_str(&document.to_perses_json().unwrap()).unwrap();
    assert_eq!(round_trip, source);
    let screen = document.dashboard.to_elysdui_screen("ops");
    elysdui_gpui::dashboard::validate_screen(&screen).unwrap();
    assert_eq!(
        DashboardRenderer::tile_key(&screen.root.children[0]),
        "cpu/main~prod"
    );

    document.dashboard.spec.layouts[0].spec.items[0].width = 4;
    let edited: Value = serde_json::from_str(&document.to_perses_json().unwrap()).unwrap();
    assert_eq!(edited["metadata"]["metadataExtension"], json!(true));
    assert_eq!(
        edited["spec"]["layouts"][0]["spec"]["items"][0]["width"],
        json!(4)
    );
}

#[test]
fn rejects_non_grid_layouts_and_zero_sized_perses_items() {
    let base = json!({
        "kind": "Dashboard",
        "metadata": { "name": "ops" },
        "spec": {
            "display": { "name": "Ops" },
            "panels": { "stat": { "kind": "Panel", "spec": { "display": { "name": "Stat" }, "plugin": { "kind": "StatChart", "spec": {} } } } },
            "layouts": [{ "kind": "Grid", "spec": { "columns": 12, "items": [{ "x": 0, "y": 0, "width": 1, "height": 1, "content": { "$ref": "#/spec/panels/stat" } }] } }],
            "duration": "1h",
            "timezone": "UTC"
        }
    });

    let mut non_grid = base.clone();
    non_grid["spec"]["layouts"][0]["kind"] = json!("Tabs");
    assert!(
        DashboardSpec::from_perses_json(&non_grid.to_string())
            .unwrap_err()
            .message
            .contains("Unsupported layout kind")
    );

    let mut zero_size = base;
    zero_size["spec"]["layouts"][0]["spec"]["items"][0]["height"] = json!(0);
    assert!(
        DashboardSpec::from_perses_json(&zero_size.to_string())
            .unwrap_err()
            .message
            .contains("non-zero")
    );
}
