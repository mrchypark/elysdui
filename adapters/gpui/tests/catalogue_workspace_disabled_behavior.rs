use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "workspace-disabled",
        "root": {"id": "search", "type": "files/FileSearch", "props": {
            "disabled": disabled, "query": "Brief",
            "foundFiles": [{"name": "Brief.md", "folder": "Docs"}]
        }}
    })).expect("valid FileSearch screen")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, disabled: bool) {
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen(disabled), window, cx).unwrap()));
    vcx.run_until_parked();
}

#[gpui::test]
fn workspace_root_disabled_keeps_file_search_value_and_blocks_selection_then_reenables(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, true);
    let field = vcx.debug_bounds("file-search").expect("disabled search remains visible");
    vcx.simulate_click(field.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a backspace");
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("file-search").is_some(), "disabled clear cannot replace the held query result");
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())).unwrap();
    assert!(tree["nodes"].as_object().unwrap().values().any(|node| node["aria"]["disabled"] == true));
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    load(&view, vcx, false);
    let row = vcx.debug_bounds("list-item-Brief.md").expect("enabled result");
    vcx.simulate_event(gpui::MouseDownEvent {
        button: gpui::MouseButton::Left,
        position: row.center(),
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    vcx.simulate_event(gpui::MouseUpEvent {
        button: gpui::MouseButton::Left,
        position: row.center(),
        modifiers: Modifiers::none(),
        click_count: 2,
    });
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1);
        assert_eq!(view.events()[0].event, "ely:action");
        assert_eq!(view.events()[0].value, json!({"name":"Brief.md","folder":"Docs"}));
    });
}
