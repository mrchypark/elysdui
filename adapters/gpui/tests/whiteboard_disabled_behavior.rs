use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "whiteboard-disabled",
        "root": {"id": "whiteboard", "type": "canvas/Whiteboard", "props": {
            "disabled": disabled,
            "shapes": [{"id": "note", "label": "Caller note", "type": "note", "x": 40, "y": 40, "width": 120, "height": 80}]
        }}
    }))
    .expect("valid Whiteboard screen")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, disabled: bool) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(disabled), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn a11y(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("Whiteboard accessibility tree")
    }))
    .expect("valid accessibility JSON")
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
fn whiteboard_root_disabled_blocks_tools_and_board_events_then_reenables(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, true);
    assert!(vcx.debug_bounds("whiteboard-plane").is_some(), "disabled board remains readable");
    assert!(vcx.debug_bounds("whiteboard-palette").is_some(), "disabled tools remain visible");
    assert!(vcx.debug_bounds("whiteboard-zoom").is_some(), "disabled zoom controls remain visible");
    let tree = a11y(vcx);
    assert_eq!(labelled(&tree, "Whiteboard")[0]["aria"]["disabled"], true);
    for label in ["Select", "Hand", "Note", "Zoom in", "Zoom out", "100%"] {
        let nodes = labelled(&tree, label);
        assert!(
            !nodes.is_empty(),
            "disabled {label} control must remain in the accessibility tree"
        );
        assert!(
            nodes.iter().all(|node| node["aria"]["disabled"] == true),
            "disabled {label} tool must expose disabled accessibility state"
        );
    }
    let note = vcx.debug_bounds("toggle Note").expect("disabled Note tool");
    let plane = vcx.debug_bounds("whiteboard-plane").expect("disabled board plane");
    vcx.simulate_click(note.center(), Modifiers::none());
    vcx.simulate_click(plane.center(), Modifiers::none());
    let zoom_in = vcx.debug_bounds("whiteboard-zoom-in").expect("disabled zoom in");
    vcx.simulate_click(zoom_in.center(), Modifiers::none());
    vcx.simulate_keystrokes("tab space enter delete");
    vcx.run_until_parked();
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty(), "disabled board is inert"));
    let tree = a11y(vcx);
    assert!(!labelled(&tree, "100%").is_empty(), "disabled zoom level must not change");

    load(&view, vcx, false);
    let note = vcx.debug_bounds("toggle Note").expect("enabled Note tool");
    vcx.simulate_click(note.center(), Modifiers::none());
    vcx.run_until_parked();
    let tree = a11y(vcx);
    assert!(
        labelled(&tree, "Note").iter().any(|node| node["aria"]["toggled"] == "True"),
        "enabled tool palette changes selection"
    );
    assert!(vcx.debug_bounds("whiteboard-zoom").is_some(), "enabled zoom controls return");
    let zoom_in = vcx.debug_bounds("whiteboard-zoom-in").expect("enabled zoom in");
    vcx.simulate_click(zoom_in.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(!labelled(&a11y(vcx), "150%").is_empty(), "enabled zoom changes state");
}
