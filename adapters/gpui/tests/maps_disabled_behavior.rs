use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, point, px, size};
use serde_json::{Value, json};

fn screen(kind: &str, disabled: bool) -> Screen {
    let props = match kind {
        "maps/ChoroplethMap" => json!({
            "disabled": disabled,
            "center": {"latitude": 46.0, "longitude": 5.0},
            "zoom": 3.2,
            "points": [{"label": "west", "value": "540"}],
            "geoJSON": "{\"type\":\"FeatureCollection\",\"features\":[{\"type\":\"Feature\",\"properties\":{\"region\":\"west\"},\"geometry\":{\"type\":\"Polygon\",\"coordinates\":[[[0,0],[1,0],[1,1],[0,0]]]}}]}"
        }),
        "maps/RouteLine" => json!({
            "disabled": disabled,
            "center": {"latitude": 46.0, "longitude": 5.0},
            "zoom": 3.2,
            "routes": [{"points": [
                {"latitude": 46.0, "longitude": 5.0},
                {"latitude": 47.0, "longitude": 6.0}
            ]}]
        }),
        "maps/MapCluster" => json!({
            "disabled": disabled,
            "center": {"latitude": 46.0, "longitude": 5.0},
            "zoom": 3,
            "points": [{"key": "marker-one", "label": "Marker one", "latitude": 46.0, "longitude": 5.0}]
        }),
        _ => unreachable!("covered map fixtures"),
    };
    serde_json::from_value(json!({
        "version": "1", "id": "maps-disabled",
        "root": {"id": "map", "type": kind, "props": props}
    }))
    .expect("valid map fixture")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    kind: &str,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(kind, disabled), window, cx)
                .expect("load map fixture")
        })
    });
    vcx.run_until_parked();
}

fn actions(vcx: &mut gpui::VisualTestContext, label: &str) -> (u64, Option<bool>, Vec<String>) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("map accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find_map(|node| {
            let aria = &node["aria"];
            (aria["label"] == label).then(|| {
                (
                    node["accesskit_id"]
                        .as_str()
                        .expect("map accesskit ID")
                        .parse()
                        .expect("numeric map accesskit ID"),
                    aria["disabled"].as_bool(),
                    aria["on_action"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect(),
                )
            })
        })
        .unwrap_or_else(|| panic!("accessible {label:?} map control"))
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

#[gpui::test]
fn map_zoom_controls_honor_root_disabled_then_reenable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in ["maps/ChoroplethMap", "maps/RouteLine", "maps/MapCluster"] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));

        load(&view, vcx, kind, true);
        for label in ["Zoom in", "Zoom out"] {
            let (accesskit_id, disabled, actions) = actions(vcx, label);
            assert_eq!(
                disabled,
                Some(true),
                "disabled {kind} {label} reports disabled"
            );
            assert!(
                !actions
                    .iter()
                    .any(|action| action == "Click" || action == "Focus"),
                "disabled {kind} {label} exposes no Click or Focus: {actions:?}"
            );
            ax_click(vcx, accesskit_id);
        }
        vcx.simulate_click(point(px(8.), px(8.)), Modifiers::none());
        vcx.simulate_keystrokes("tab enter + right");
        vcx.run_until_parked();
        for label in ["Zoom in", "Zoom out"] {
            let (_, disabled, actions) = actions(vcx, label);
            assert_eq!(
                disabled,
                Some(true),
                "disabled {kind} {label} stays disabled after AX, pointer, and key input"
            );
            assert!(
                !actions
                    .iter()
                    .any(|action| action == "Click" || action == "Focus"),
                "disabled {kind} {label} stays non-actionable: {actions:?}"
            );
        }

        load(&view, vcx, kind, false);
        for label in ["Zoom in", "Zoom out"] {
            let (_, disabled, actions) = actions(vcx, label);
            assert_eq!(
                disabled,
                Some(false),
                "enabled {kind} {label} clears disabled"
            );
            assert!(
                actions.iter().any(|action| action == "Click")
                    && actions.iter().any(|action| action == "Focus"),
                "enabled {kind} {label} restores Click and Focus: {actions:?}"
            );
        }
        for _ in 0..32 {
            let (accesskit_id, disabled, _) = actions(vcx, "Zoom in");
            if disabled == Some(true) {
                break;
            }
            ax_click(vcx, accesskit_id);
        }
        assert_eq!(
            actions(vcx, "Zoom in").1,
            Some(true),
            "enabled {kind} Zoom in reaches the observable native zoom limit"
        );
        let (zoom_out, _, _) = actions(vcx, "Zoom out");
        ax_click(vcx, zoom_out);
        assert_eq!(
            actions(vcx, "Zoom in").1,
            Some(false),
            "enabled {kind} Zoom out re-enables Zoom in"
        );
        assert!(
            vcx.update(|window, cx| {
                window.activate_window();
                window.focus_next(cx);
                window.focused(cx).is_some()
            }),
            "enabled {kind} restores map focus"
        );
        vcx.simulate_keystrokes("+");
        vcx.run_until_parked();
    }
}
