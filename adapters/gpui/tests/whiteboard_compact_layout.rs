use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Bounds, Modifiers, Pixels, TestAppContext, ScrollEvent, ScrollDelta, ScrollSource, TouchDragEvent, TouchPhase, point, px, size};
use serde_json::{Value, json};

const TOOLS: [&str; 10] = [
    "toggle Select",
    "toggle Hand",
    "toggle Note",
    "toggle Rectangle",
    "toggle Ellipse",
    "toggle Arrow",
    "toggle Connector",
    "toggle Text",
    "toggle Pen",
    "toggle Brush",
];

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "whiteboard-compact-layout",
        "root": {"id": "whiteboard", "type": "canvas/Whiteboard", "props": {
            "canvasScene": {"height": 340}, "canvasLabel": "Caller canvas", "shapes": []
        }}
    }))
    .expect("valid Whiteboard compact-layout screen")
}

fn contains(outer: Bounds<Pixels>, inner: Bounds<Pixels>, name: &str) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{name} must fit: {inner:?} in {outer:?}"
    );
}

fn labelled<'a>(tree: &'a Value, label: &str) -> Vec<&'a Value> {
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter(|node| node["aria"]["label"] == label)
        .collect()
}

#[gpui::test]
fn touch_whiteboard_flows_palette_canvas_and_zoom_without_clipping(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem) in [(402., 16.), (402., 16. * 53. / 17.), (820., 16.), (820., 16. * 53. / 17.)] {
        let (view, vcx) = cx.add_window_view(move |window, _| {
            window.set_rem_size(px(rem));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(2_000.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
        });
        vcx.run_until_parked();

        let surface = vcx.debug_bounds("whiteboard-surface").expect("whiteboard surface");
        let palette = vcx.debug_bounds("whiteboard-palette").expect("tool palette");
        let canvas = vcx.debug_bounds("whiteboard-canvas").expect("canvas container");
        let plane = vcx.debug_bounds("whiteboard-plane").expect("canvas plane");
        let zoom = vcx.debug_bounds("whiteboard-zoom").expect("zoom controls");
        for (name, bounds) in [("palette", palette), ("canvas", canvas), ("plane", plane), ("zoom", zoom)] {
            contains(surface, bounds, name);
            assert!(bounds.left() >= px(0.) && bounds.right() <= px(width), "{name} must fit the {width}px viewport: {bounds:?}");
        }
        assert_eq!(canvas.size.height, px(340.), "the default canvas height remains 340 pixels");
        assert_eq!(plane, canvas, "the interactive plane fills only the measured canvas");
        assert!(palette.bottom() <= canvas.top(), "palette must not cover the canvas: {palette:?}, {canvas:?}");
        assert!(canvas.bottom() <= zoom.top(), "zoom must not cover the canvas: {canvas:?}, {zoom:?}");

        for selector in TOOLS {
            assert!(vcx.debug_bounds(selector).is_some(), "{selector} must remain reachable");
        }
        vcx.simulate_event(ScrollEvent {
            position: palette.center(), delta: ScrollDelta::Pixels(point(px(0.), px(-10_000.))),
            modifiers: Modifiers::none(), source: ScrollSource::Touch, touch_phase: TouchPhase::Moved,
        });
        vcx.run_until_parked();
        let brush = vcx.debug_bounds("toggle Brush").expect("last palette tool after scroll");
        contains(palette, brush, "last palette tool after scroll");
        vcx.simulate_click(brush.center(), Modifiers::none());
        vcx.run_until_parked();

        for selector in ["whiteboard-zoom-out", "whiteboard-zoom-in", "whiteboard-zoom-fit"] {
            let control = vcx.debug_bounds(selector).expect("visible zoom control");
            contains(zoom, control, selector);
            assert!(control.left() >= px(0.) && control.right() <= px(width), "{selector} must stay in the viewport: {control:?}");
        }
    }
}

#[gpui::test]
fn enabled_whiteboard_note_draw_and_zoom_report_the_real_canvas_state(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16.));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(402.), px(1_400.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
    });
    vcx.run_until_parked();

    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("Whiteboard accessibility tree")
    }))
    .expect("valid accessibility JSON");
    assert!(!labelled(&tree, "Whiteboard").is_empty(), "root Whiteboard label remains available");
    assert!(!labelled(&tree, "Caller canvas").is_empty(), "caller canvasLabel labels the plane container");

    let note = vcx.debug_bounds("toggle Note").expect("Note tool");
    vcx.simulate_click(note.center(), Modifiers::none());
    let canvas = vcx.debug_bounds("whiteboard-canvas").expect("actual canvas container");
    let start = canvas.center();
    let end = start + point(px(24.), px(16.));
    for (phase, position) in [
        (TouchPhase::Started, start),
        (TouchPhase::Moved, end),
        (TouchPhase::Ended, end),
    ] {
        vcx.simulate_event(TouchDragEvent { phase, start_position: start, position });
    }
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 2, "drawing emits the web-equivalent action and change");
        let action = &view.events()[0];
        assert_eq!(action.event, "ely:action");
        assert_eq!(action.value["action"], "change-canvas");
        assert_eq!(action.value["scene"]["shapes"].as_array().map(Vec::len), Some(1));
        assert_eq!(action.value["scene"]["shapes"][0]["type"], "note");
        let event = &view.events()[1];
        assert_eq!(event.node_id, "whiteboard");
        assert_eq!(event.component_type, "canvas/Whiteboard");
        assert_eq!(event.event, "change");
        assert_eq!(event.value["shapes"].as_array().map(Vec::len), Some(1));
        assert_eq!(event.value["links"], json!([]));
        assert!(view.events().iter().all(|event| event.value["action"] != "change-viewport"), "a Note touch gesture must not pan the canvas");
    });

    let zoom_in = vcx.debug_bounds("whiteboard-zoom-in").expect("zoom in");
    vcx.simulate_click(zoom_in.center(), Modifiers::none());
    vcx.run_until_parked();
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("Whiteboard accessibility tree after zoom")
    }))
    .expect("valid accessibility JSON");
    assert!(!labelled(&tree, "150%").is_empty(), "zoom in exposes 150% in accessibility state");
}
