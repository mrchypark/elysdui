use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn surface_screen(kind: &str, node_id: &str, props: Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "render-surface-contract",
        "root": {"id": node_id, "type": kind, "props": props}
    }))
    .expect("valid RenderSurface contract fixture")
}

fn ancestor_disabled_screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "render-surface-disabled-ancestor",
        "root": {
            "id": "card", "type": "layout/Card", "props": {"disabled": true},
            "children": [{
                "id": "surface", "type": "rendering/RenderSurface",
                "props": {"field": true, "label": "Disabled source", "position": 0.2}
            }]
        }
    }))
    .expect("valid disabled-ancestor fixture")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, screen: Screen) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen, window, cx)
                .expect("load RenderSurface fixture")
        })
    });
    vcx.run_until_parked();
}

fn surface_selector(node_id: &str, part: &str) -> &'static str {
    assert_eq!(node_id, "surface");
    match part {
        "canvas" => "render-surface-cat-node-1-0-surface-canvas",
        "title" => "render-surface-cat-node-1-0-surface-title",
        "description" => "render-surface-cat-node-1-0-surface-description",
        _ => panic!("unknown surface part {part}"),
    }
}

fn a11y_node(vcx: &mut gpui::VisualTestContext, label: &str) -> Value {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("RenderSurface accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find(|node| node["aria"]["label"].as_str() == Some(label))
        .cloned()
        .unwrap_or_else(|| panic!("accessible node {label:?}: {tree}"))
}

fn ax_increment(vcx: &mut gpui::VisualTestContext, node: &Value) {
    let accesskit_id = node["accesskit_id"]
        .as_str()
        .expect("slider accesskit ID")
        .parse()
        .expect("numeric slider accesskit ID");
    vcx.update(|window, cx| {
        window.simulate_a11y_action(
            gpui::accesskit::ActionRequest {
                action: gpui::AccessibleAction::Increment,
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
fn all_render_surface_aliases_use_the_local_field_canvas(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in [
        "rendering/RenderSurface",
        "rendering/ShaderView",
        "rendering/CameraTexture",
        "rendering/ZeroCopyTexture",
        "rendering/MetalSurface",
    ]
    .into_iter()
    {
        let node_id = "surface";
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.0), px(844.0)));
        load(
            &view,
            vcx,
            surface_screen(
                kind,
                &node_id,
                json!({"field": true, "label": "Contour field", "position": 0.2}),
            ),
        );
        assert!(
            vcx.debug_bounds(surface_selector(&node_id, "canvas"))
                .is_some(),
            "{kind} must resolve to the local RenderSurface canvas"
        );
        let slider = a11y_node(vcx, "Source position");
        assert_eq!(slider["aria"]["role"], "Slider", "{kind} slider role");
        assert_eq!(slider["aria"]["disabled"], false, "{kind} slider enabled");
    }
}

#[gpui::test]
fn field_false_delegates_to_the_host_canvas_without_a_local_slider(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.0), px(844.0)));
    load(
        &view,
        vcx,
        surface_screen(
            "rendering/RenderSurface",
            "surface",
            json!({"field": false, "label": "Host frame", "position": 0.2}),
        ),
    );
    assert!(
        vcx.debug_bounds(surface_selector("surface", "canvas"))
            .is_none(),
        "host mode must not use the local field canvas selector"
    );
    assert!(
        vcx.debug_bounds("slider-thumb-0").is_none(),
        "host mode must not expose the local source-position slider"
    );
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("host RenderSurface accessibility tree")
    }))
    .expect("valid host accessibility JSON");
    assert!(
        tree["nodes"]
            .as_object()
            .expect("accessibility nodes")
            .values()
            .any(|node| node["aria"]["role"] == "Image" && node["aria"]["label"] == "Host frame"),
        "field:false must expose the host image"
    );
}

#[gpui::test]
fn local_field_header_and_width_follow_declared_and_parent_bounds(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (viewport_width, explicit_width, expected_limit) in [
        (390.0, None, 390.0),
        (820.0, None, 720.0),
        (820.0, Some(240), 240.0),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(viewport_width), px(844.0)));
        let mut props = json!({
            "field": true, "label": "Contour field", "title": "Field title",
            "description": "Field description", "position": 0.2
        });
        if let Some(width) = explicit_width {
            props["width"] = json!(width);
        }
        load(
            &view,
            vcx,
            surface_screen("rendering/RenderSurface", "surface", props),
        );
        let title = vcx
            .debug_bounds(surface_selector("surface", "title"))
            .expect("declared title bounds");
        let description = vcx
            .debug_bounds(surface_selector("surface", "description"))
            .expect("declared description bounds");
        let canvas = vcx
            .debug_bounds(surface_selector("surface", "canvas"))
            .expect("local canvas bounds");
        assert!(
            title.bottom() <= description.top(),
            "header title precedes description"
        );
        assert!(
            description.bottom() <= canvas.top(),
            "header precedes canvas"
        );
        assert!(
            canvas.size.width <= px(expected_limit),
            "canvas must obey declared/default width and the {viewport_width}px parent: {canvas:?}"
        );
    }

    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.0), px(844.0)));
    load(
        &view,
        vcx,
        surface_screen(
            "rendering/RenderSurface",
            "surface",
            json!({"field": true, "hideHeader": true, "position": 0.2}),
        ),
    );
    assert!(
        vcx.debug_bounds(surface_selector("surface", "title"))
            .is_none()
    );
    assert!(
        vcx.debug_bounds(surface_selector("surface", "description"))
            .is_none()
    );
    assert!(
        vcx.debug_bounds(surface_selector("surface", "canvas"))
            .is_some()
    );
}

#[gpui::test]
fn local_field_slider_emits_exact_position_and_disabled_paths_are_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.0), px(844.0)));
    load(
        &view,
        vcx,
        surface_screen(
            "rendering/RenderSurface",
            "surface",
            json!({"field": true, "label": "Contour field", "position": 0.2}),
        ),
    );
    let thumb = vcx
        .debug_bounds("slider-thumb-0")
        .expect("local position thumb");
    vcx.simulate_click(thumb.center(), Modifiers::none());
    vcx.simulate_keystrokes("right right right right right right right right right right right");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("slider change event");
        assert_eq!(event.event, "change");
        assert_eq!(event.node_id, "surface");
        assert_eq!(event.value, json!({"position": 0.75}));
    });

    for screen in [
        surface_screen(
            "rendering/RenderSurface",
            "surface",
            json!({"field": true, "disabled": true, "position": 0.2}),
        ),
        ancestor_disabled_screen(),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.0), px(844.0)));
        load(&view, vcx, screen);
        let slider = a11y_node(vcx, "Source position");
        assert_eq!(slider["aria"]["disabled"], true, "disabled slider AX state");
        let actions = slider["aria"]["on_action"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(
            !actions
                .iter()
                .any(|action| matches!(action.as_str(), Some("Focus" | "Increment" | "Decrement"))),
            "disabled slider must expose no focus or value-changing action: {actions:?}"
        );
        ax_increment(vcx, &slider);
        let thumb = vcx
            .debug_bounds("slider-thumb-0")
            .expect("visible disabled thumb");
        vcx.simulate_click(thumb.center(), Modifiers::none());
        vcx.simulate_keystrokes("right");
        vcx.simulate_input("ignored");
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert!(view.events().is_empty(), "disabled slider emits nothing")
        });
    }
}

#[gpui::test]
fn invalid_unicode_field_color_exposes_status_without_panicking(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.0), px(844.0)));
    load(
        &view,
        vcx,
        surface_screen(
            "rendering/RenderSurface",
            "surface",
            json!({"field": true, "ground": "#😀", "ink": "#00ff00"}),
        ),
    );
    assert!(
        vcx.debug_bounds(surface_selector("surface", "canvas"))
            .is_none()
    );
    let status = a11y_node(vcx, "Invalid field colors");
    assert_eq!(status["aria"]["role"], "Status");
}
