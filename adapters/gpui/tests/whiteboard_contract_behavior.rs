use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, MouseButton, TestAppContext, point, px, size};
use serde_json::json;

#[gpui::test]
fn whiteboard_seeds_scene_view_and_emits_viewport_action(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"whiteboard-contract", "root": {
            "id":"board", "type":"canvas/Whiteboard", "props": {
                "canvasLabel":"Caller canvas",
                "canvasScene":{"width":620,"height":340,"tools":["select","hand","note","brush"],"view":{"x":12,"y":-8,"zoom":0.5},"shapes":[{"id":"seed","name":"Seed","type":"note","text":"Caller seed","x":24,"y":20,"w":120,"h":80,"hue":2,"hidden":true,"locked":true},{"id":"caller-line","name":"Caller line","type":"line","x":120,"y":60,"w":140,"h":80,"hue":4,"points":[{"x":8,"y":12},{"x":70,"y":44},{"x":132,"y":16}]}],"links":[]}
            }
        }
    })).expect("valid Whiteboard fixture");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(402.), px(844.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    let canvas = vcx.debug_bounds("whiteboard-canvas").expect("canvas plane");
    let center = (f32::from(canvas.size.width) / 2., f32::from(canvas.size.height) / 2.);
    let held_world = (12. + center.0 / 0.5, -8. + center.1 / 0.5);
    assert!(vcx.debug_bounds("whiteboard-zoom-level").is_some(), "seeded viewport renders zoom controls");
    let zoom = vcx.debug_bounds("whiteboard-zoom-in").expect("zoom in");
    vcx.simulate_click(zoom.center(), Modifiers::none());
    vcx.run_until_parked();
    let after_zoom = vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("viewport action");
        assert_eq!(event.node_id, "board");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["action"], "change-viewport");
        assert_eq!(event.value["view"]["zoom"], json!(0.75));
        let x = event.value["view"]["x"].as_f64().expect("viewport x") as f32;
        let y = event.value["view"]["y"].as_f64().expect("viewport y") as f32;
        assert!((x + center.0 / 0.75 - held_world.0).abs() < 0.01, "zoom keeps the center world x");
        assert!((y + center.1 / 0.75 - held_world.1).abs() < 0.01, "zoom keeps the center world y");
        (x, y)
    });

    let start = canvas.center();
    let end = point(start.x - px(24.), start.y - px(16.));
    let hand = vcx.debug_bounds("toggle Hand").expect("caller-offered hand tool");
    vcx.simulate_click(hand.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.simulate_mouse_move(start, None, Modifiers::none());
    vcx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(point(start.x - px(12.), start.y - px(8.)), Some(MouseButton::Left), Modifiers::none());
    vcx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::none());
    vcx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();
    let after_pan = vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("pan viewport action");
        assert_eq!(event.node_id, "board");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["action"], "change-viewport");
        let x = event.value["view"]["x"].as_f64().expect("pan x") as f32;
        let y = event.value["view"]["y"].as_f64().expect("pan y") as f32;
        assert_ne!((x, y), after_zoom, "real canvas pan updates the viewport");
        (x, y)
    });

    let note = vcx.debug_bounds("toggle Note").expect("note tool");
    vcx.simulate_click(note.center(), Modifiers::none());
    vcx.simulate_click(canvas.center(), Modifiers::none());
    vcx.run_until_parked();
    let brush = vcx.debug_bounds("toggle Brush").expect("caller-offered brush tool");
    vcx.simulate_click(brush.center(), Modifiers::none());
    let stroke_start = point(canvas.left() + px(160.), canvas.top() + px(180.));
    let stroke_middle = point(canvas.left() + px(182.), canvas.top() + px(192.));
    let stroke_end = point(canvas.left() + px(208.), canvas.top() + px(205.));
    vcx.simulate_mouse_move(stroke_start, None, Modifiers::none());
    vcx.simulate_mouse_down(stroke_start, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(stroke_middle, Some(MouseButton::Left), Modifiers::none());
    vcx.simulate_mouse_move(stroke_end, Some(MouseButton::Left), Modifiers::none());
    vcx.simulate_mouse_up(stroke_end, MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();
    let emitted_scene = vcx.read_entity(&view, |view, _| {
        let event = view.events().iter().rev().find(|event| event.value["action"] == "change-canvas").expect("draw action");
        assert_eq!(event.node_id, "board");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["scene"]["width"], 620);
        assert_eq!(event.value["scene"]["height"], 340);
        assert_eq!(event.value["scene"]["tools"], json!(["select", "hand", "note", "brush"]));
        assert_eq!(event.value["scene"]["shapes"][0]["hue"], 2);
        assert_eq!(event.value["scene"]["shapes"][0]["hidden"], true);
        assert_eq!(event.value["scene"]["shapes"][0]["locked"], true);
        assert_eq!(event.value["scene"]["view"]["x"], json!(after_pan.0));
        assert_eq!(event.value["scene"]["view"]["y"], json!(after_pan.1));
        assert_eq!(event.value["scene"]["view"]["zoom"], json!(0.75));
        assert!(event.value["scene"].as_object().expect("scene object").keys().all(|key| {
            ["height", "links", "shapes", "tools", "view", "width"].contains(&key.as_str())
        }), "full scene has only declared CanvasScene fields");
        assert!(event.value["scene"]["shapes"].as_array().expect("scene shapes").iter().all(|shape| {
            shape.as_object().expect("shape object").keys().all(|key| {
            ["h", "hidden", "hue", "id", "locked", "name", "points", "stroke", "text", "type", "w", "x", "y"].contains(&key.as_str())
            })
        }), "full scene has only declared shape fields");
        let stroke = event.value["scene"]["shapes"].as_array().expect("scene shapes").last().expect("drawn brush shape");
        assert_eq!(stroke["type"], "path");
        assert_eq!(stroke["stroke"], 4.0);
        assert!(stroke["points"].as_array().expect("path points").len() >= 2, "brush path keeps normalized local geometry");
        let line = event.value["scene"]["shapes"].as_array().expect("scene shapes").iter()
            .find(|shape| shape["id"] == "caller-line").expect("caller line");
        assert_eq!(line["points"], json!([{"x":8.0,"y":12.0},{"x":70.0,"y":44.0},{"x":132.0,"y":16.0}]));
        event.value["scene"].clone()
    });

    let round_trip: Screen = serde_json::from_value(json!({
        "version":"1", "id":"whiteboard-round-trip", "root": {
            "id":"round-trip", "type":"canvas/Whiteboard", "props": {"canvasScene":emitted_scene}
        }
    })).expect("emitted full scene remains a valid screen payload");
    let (round_trip_view, round_trip_cx) = vcx.cx.add_window_view(|_, _| CatalogueView::new());
    round_trip_cx.simulate_resize(size(px(402.), px(844.)));
    round_trip_cx.update(|window, cx| {
        round_trip_view.update(cx, |view, cx| view.load_screen(round_trip, window, cx).unwrap())
    });
    round_trip_cx.run_until_parked();
    assert!(round_trip_cx.debug_bounds("whiteboard-canvas").is_some(), "emitted scene reloads through the native screen contract");

    let reloaded: Screen = serde_json::from_value(json!({
        "version":"1", "id":"whiteboard-reload", "root": {
            "id":"board", "type":"canvas/Whiteboard", "props": {
                "canvasScene":{"height":340,"tools":["select"],"view":{"x":30,"y":-20,"zoom":0.75},"shapes":[],"links":[]}
            }
        }
    })).expect("valid same-ID reload");
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(reloaded, window, cx).unwrap()));
    vcx.run_until_parked();
    let reload_zoom = vcx.debug_bounds("whiteboard-zoom-in").expect("reloaded zoom in");
    vcx.simulate_click(reload_zoom.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("reloaded viewport action");
        assert_eq!(event.value["view"]["zoom"], 1.0, "generation-qualified reload seeds the new caller view");
    });
}

#[gpui::test]
fn whiteboard_honors_scene_tools_subset_and_explicit_empty(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen = |tools| serde_json::from_value(json!({
        "version":"1", "id":"whiteboard-tools", "root": {
            "id":"board", "type":"canvas/Whiteboard", "props": {
                "canvasScene":{"height":340,"tools":tools,"shapes":[],"links":[]}
            }
        }
    })).expect("valid Whiteboard tools fixture");
    let (subset, subset_cx) = cx.add_window_view(|_, _| CatalogueView::new());
    subset_cx.simulate_resize(size(px(402.), px(844.)));
    subset_cx.update(|window, cx| subset.update(cx, |view, cx| {
        view.load_screen(screen(json!(["select", "note"])), window, cx).unwrap()
    }));
    subset_cx.run_until_parked();
    assert!(subset_cx.debug_bounds("toggle Select").is_some());
    assert!(subset_cx.debug_bounds("toggle Note").is_some());
    assert!(subset_cx.debug_bounds("toggle Brush").is_none());
    assert!(subset_cx.debug_bounds("toggle Arrow").is_none());

    let note_only: Screen = serde_json::from_value(json!({
        "version":"1", "id":"whiteboard-note-only", "root": {
            "id":"note-only", "type":"canvas/Whiteboard", "props": {
                "canvasScene":{"height":340,"tools":["note"],"shapes":[],"links":[]}
            }
        }
    })).expect("valid note-only tools fixture");
    let (note_only_view, note_only_cx) = cx.add_window_view(|_, _| CatalogueView::new());
    note_only_cx.simulate_resize(size(px(402.), px(844.)));
    note_only_cx.update(|window, cx| note_only_view.update(cx, |view, cx| {
        view.load_screen(note_only, window, cx).unwrap()
    }));
    note_only_cx.run_until_parked();
    assert!(note_only_cx.debug_bounds("toggle Select").is_none());
    let note_canvas = note_only_cx.debug_bounds("whiteboard-canvas").expect("note-only canvas");
    note_only_cx.simulate_click(note_canvas.center(), Modifiers::none());
    note_only_cx.run_until_parked();
    note_only_cx.read_entity(&note_only_view, |view, _| {
        let event = view.events().iter().find(|event| event.value["action"] == "change-canvas").expect("default offered Note draws");
        assert_eq!(event.value["scene"]["shapes"][0]["type"], "note");
    });

    let (empty, empty_cx) = cx.add_window_view(|_, _| CatalogueView::new());
    empty_cx.simulate_resize(size(px(402.), px(844.)));
    empty_cx.update(|window, cx| empty.update(cx, |view, cx| {
        view.load_screen(screen(json!([])), window, cx).unwrap()
    }));
    empty_cx.run_until_parked();
    assert!(empty_cx.debug_bounds("toggle Select").is_none(), "explicit empty tools renders no palette buttons");
    assert!(empty_cx.debug_bounds("whiteboard-canvas").is_some(), "explicit empty tools leaves the canvas visible");
}

#[gpui::test]
fn whiteboard_scene_reports_the_actual_clamped_zoom_at_boundaries(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (zoom, expected) in [(0., ely_gpui_component::canvas::Viewport::ZOOMS.0), (-1., ely_gpui_component::canvas::Viewport::ZOOMS.0), (1000., ely_gpui_component::canvas::Viewport::ZOOMS.1)] {
        let screen: Screen = serde_json::from_value(json!({"version":"1", "id":"zoom-boundary", "root":{
            "id":"board", "type":"canvas/Whiteboard", "props":{"canvasScene":{
                "tools":["note"], "shapes":[], "view":{"x":12,"y":-8,"zoom":zoom}
            }}
        }})).unwrap();
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(402.), px(844.)));
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
        vcx.run_until_parked();
        let canvas = vcx.debug_bounds("whiteboard-canvas").unwrap();
        vcx.simulate_click(canvas.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            let event = view.events().iter().find(|event| event.value["action"] == "change-canvas").expect("note draw");
            assert_eq!(event.value["scene"]["view"], json!({"x":12.,"y":-8.,"zoom":expected}), "serialized scene must match the rendered viewport at zoom={zoom}");
        });
    }
}
