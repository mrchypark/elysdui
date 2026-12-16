use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px};
use serde_json::{Value, json};

fn screen(kind: &str, props: Value) -> Screen {
    serde_json::from_value(
        json!({"version":"1","id":"native","root":{"id":"widget","type":kind,"props":props}}),
    )
    .unwrap()
}

#[gpui::test]
fn native_charts_render_accepted_data(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let items =
        json!({"items":[{"label":"a","value":2},{"label":"b","value":4},{"label":"c","value":1}]});
    let points = json!({"points":[{"x":0,"y":1},{"x":1,"y":2},{"x":2,"y":1}]});
    let slices = json!({"slices":[{"label":"One","value":3},{"label":"Two","value":1}]});
    for (kind, props) in [
        ("AdvancedChart", items.clone()),
        ("HorizonChart", items.clone()),
        ("RadialLineChart", items),
        (
            "DifferenceChart",
            json!({"items":[{"label":"a","value":2,"baseline":1},{"label":"b","value":1,"baseline":3}]}),
        ),
        ("ContourChart", points.clone()),
        ("HexbinChart", points),
        (
            "GeoChart",
            json!({"points":[{"label":"Seoul","lon":127,"lat":37,"value":4}]}),
        ),
        ("PolarChart", slices.clone()),
        ("CirclePacking", slices.clone()),
        ("TreeChart", slices),
        (
            "RidgelineChart",
            json!({"groups":[{"label":"a","values":[2,4,1]}]}),
        ),
        ("SurfaceChart", json!({"grid":[[1,3],[2,4]]})),
        (
            "ParallelSetsChart",
            json!({"dimensions":["a","b"],"ribbons":[{"path":["x","y"],"count":3}]}),
        ),
    ] {
        let kind = format!("charts/{kind}");
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(gpui::size(px(390.), px(844.)));
        vcx.update(|w, cx| {
            view.update(cx, |v, cx| {
                v.load_screen(screen(&kind, props), w, cx).unwrap()
            })
        });
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("native-chart").is_some(), "{kind}");
    }
}

#[gpui::test]
fn native_click_updates_selection_and_emits_exact_value(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind, props, selector, expected) in [
        (
            "navigation/BottomNavBar",
            json!({"value":"a","items":[{"value":"a","label":"First"},{"value":"b","label":"Next"}]}),
            "bottom-nav-b",
            json!("b"),
        ),
        (
            "media/TranscriptView",
            json!({"turns":[{"role":"me","label":"Me","words":[{"text":"Hello","startMs":1250,"endMs":1800}]}]}),
            "transcript-word-0-0",
            json!(1250),
        ),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|w, cx| {
            view.update(cx, |v, cx| {
                v.load_screen(screen(kind, props), w, cx).unwrap()
            })
        });
        vcx.run_until_parked();
        let center = vcx.debug_bounds(selector).unwrap().center();
        vcx.simulate_click(center, Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |v, _| {
            assert_eq!(v.value("widget"), Some(&expected));
            assert_eq!(v.events().len(), 1);
            assert_eq!(v.events()[0].event, "change");
            assert_eq!(v.events()[0].value, expected);
        });
    }
}

#[gpui::test]
fn native_contracts_render_without_fallback(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);
    for (kind, props) in [
        ("kit/LiveRegion", json!({"text":"Ready","assertive":true})),
        ("kit/Dot", json!({"x":15,"y":10})),
        (
            "kit/CrossLine",
            json!({"x":15,"y":10,"width":60,"height":60}),
        ),
        ("kit/Marker", json!({"text":"Read"})),
        ("kit/AppMenuBar", json!({})),
        ("kit/WindowBorder", json!({})),
        ("kit/DatePickerState", json!({"value":"2026-12-16"})),
        (
            "canvas/ToolLayer",
            json!({"zoom":8,"shapes":[{"key":"r","name":"Rect","kind":"rect","x":0,"y":0,"width":20,"height":30}]}),
        ),
        ("primitives/Raised", json!({"priority":2})),
        (
            "dashboard/HealthCheck",
            json!({"label":"API","state":"passing","durationMs":50}),
        ),
        ("primitives/Disclosure", json!({"open":true})),
        ("shell/Vibrancy", json!({})),
        ("messaging/MentionText", json!({"text":"Hello @sam"})),
        ("overlays/DeleteMessageDialog", json!({"busy":true})),
        (
            "interaction/RovingFocus",
            json!({"items":[{"value":"a","label":"Alpha"}]}),
        ),
        (
            "interaction/TouchMenu",
            json!({"label":"Open","items":[{"value":"a","label":"Alpha"}]}),
        ),
        (
            "settings/FeatureFlags",
            json!({"items":[{"key":"abc","name":"ABC","on":true}]}),
        ),
        (
            "finance/DomLadder",
            json!({"tick":1,"last":10,"bids":[{"price":9,"size":1}],"asks":[{"price":11,"size":1}]}),
        ),
        (
            "finance/PointFigureChart",
            json!({"candles":[{"open":10,"high":12,"low":9,"close":11}],"size":1,"reversal":3}),
        ),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|w, cx| {
            view.update(cx, |v, cx| {
                v.load_screen(screen(kind, props), w, cx).unwrap()
            })
        });
        vcx.run_until_parked();
        vcx.read_entity(&view, |v, _| {
            assert!(v.events().is_empty(), "{kind}");
            #[cfg(feature = "diagnostics")]
            assert!(!v.used_family_renderer(), "{kind}");
        });
    }
}
#[gpui::test]
fn host_tabs_keep_separate_views(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);
    let (first, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|w, cx| {
        let other = cx.new(|_| CatalogueView::new());
        let dock = elysdui_gpui::catalogue::host::dock_tabs(
            "screens",
            ("One".into(), first.clone()),
            [("Two".into(), other)],
            w,
            cx,
        );
        assert_eq!(dock.read(cx).dump(cx).center.children[0].children.len(), 2);
        #[cfg(debug_assertions)]
        let _inspector = elysdui_gpui::catalogue::host::inspector(w, cx);
    });
}

#[test]
fn rejects_inconsistent_native_values() {
    let registry = elysdui_gpui::catalogue::CatalogueRegistry::global();
    for (kind, props) in [
        ("canvas/ToolLayer", json!({"zoom":10,"shapes":[]})),
        ("canvas/ToolLayer", json!({"zoom":0.09,"shapes":[]})),
        ("kit/DatePickerState", json!({"value":"2026-02-29"})),
        ("charts/SurfaceChart", json!({"grid":[[1,2],[3]]})),
        (
            "charts/ParallelSetsChart",
            json!({"dimensions":["a","b"],"ribbons":[{"path":["a"],"count":1}]}),
        ),
        (
            "media/TranscriptView",
            json!({"turns":[{"role":"me","label":"Me","words":[{"text":"x","startMs":100,"endMs":99}]}]}),
        ),
        (
            "navigation/BottomNavBar",
            json!({"items":[{"label":"A","value":"a"},{"label":"B","value":"a"}]}),
        ),
        (
            "finance/DomLadder",
            json!({"tick":0,"last":1,"asks":[],"bids":[]}),
        ),
        (
            "finance/PointFigureChart",
            json!({"candles":[{"open":3,"close":4,"low":2,"high":1}],"size":1,"reversal":1}),
        ),
    ] {
        assert!(
            registry.validate_node(&screen(kind, props).root).is_err(),
            "{kind}"
        );
    }
}

#[gpui::test]
fn mention_action_keeps_handle_and_does_not_change_value(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|w, cx| {
        view.update(cx, |v, cx| {
            v.load_screen(
                screen("messaging/MentionText", json!({"text":"Hello @sam"})),
                w,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();
    let at = vcx.debug_bounds("mention-pill sam").unwrap().center();
    vcx.simulate_click(at, Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |v, _| {
        assert_eq!(v.events().len(), 1);
        assert_eq!(v.events()[0].event, "ely:action");
        assert_eq!(
            v.events()[0].value,
            json!({"action":"mention","value":"sam"})
        );
        assert!(v.value("widget").is_none());
    });
}

#[gpui::test]
fn native_advanced_chart_tap_emits_change(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(
                    "charts/AdvancedChart",
                    json!({
                        "items": [
                            {"label": "A", "value": 2},
                            {"label": "B", "value": 4},
                            {"label": "C", "value": 1}
                        ],
                        "showLegend": true,
                        "showHover": true,
                        "selectedX": 1,
                        "revision": 1,
                        "resetToken": 0
                    }),
                ),
                window,
                cx,
            )
            .expect("native advanced chart screen");
        });
    });
    vcx.run_until_parked();
    let bounds = vcx
        .debug_bounds("native-chart")
        .expect("native advanced chart bounds");
    let target = gpui::point(
        bounds.left() + bounds.size.width * 0.84,
        bounds.top() + px(110.),
    );
    vcx.simulate_click(target, Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view
            .events()
            .iter()
            .rev()
            .find(|event| {
                event.component_type == "charts/AdvancedChart" && event.event == "change"
            })
            .expect("chart tap must emit change");
        assert!(
            event.value.is_number(),
            "chart selection must be numeric: {}",
            event.value
        );
    });
}

#[gpui::test]
fn ladder_and_dialog_emit_scope_and_payload(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind, props, selector, expected) in [
        (
            "finance/DomLadder",
            json!({"tick":0.25,"last":10,"bids":[{"price":9.75,"size":10}],"asks":[]}),
            "ladder-cell-8-Buy",
            vec![json!({"action":"trade","price":9.75,"side":"buy"})],
        ),
        (
            "finance/DomLadder",
            json!({"tick":0.25,"last":10,"bids":[],"asks":[{"price":10.25,"size":10}]}),
            "ladder-cell-6-Sell",
            vec![json!({"action":"trade","price":10.25,"side":"sell"})],
        ),
        (
            "overlays/DeleteMessageDialog",
            json!({"busy":false}),
            "delete-message-for-me",
            vec![json!("close"), json!("delete-for-me")],
        ),
        (
            "overlays/DeleteMessageDialog",
            json!({}),
            "delete-message-for-everyone",
            vec![json!("close"), json!("delete-for-everyone")],
        ),
        (
            "overlays/DeleteMessageDialog",
            json!({"busy":true}),
            "delete-message-for-everyone",
            vec![],
        ),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(gpui::size(px(390.), px(844.)));
        vcx.update(|w, cx| {
            view.update(cx, |v, cx| {
                v.load_screen(screen(kind, props), w, cx).unwrap()
            })
        });
        vcx.run_until_parked();
        let at = vcx.debug_bounds(selector).unwrap().center();
        vcx.simulate_click(at, Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |v, _| {
            let values = v
                .events()
                .iter()
                .map(|e| {
                    assert_eq!(e.event, "ely:action");
                    e.value.clone()
                })
                .collect::<Vec<_>>();
            assert_eq!(values, expected, "{selector}");
        });
    }
}
