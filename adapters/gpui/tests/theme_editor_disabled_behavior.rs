use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

#[gpui::test]
fn disabled_theme_editor_is_inert_and_enabled_rerender_changes_once(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "disabled-theme", "root": {
            "id": "theme", "type": "theme/ThemeEditor", "props": {"disabled": true}
        }
    })).expect("valid theme screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(600.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    let density = vcx.debug_bounds("segment Compact").expect("disabled density segment");
    vcx.simulate_click(density.center(), Modifiers::none());
    vcx.simulate_keystrokes("space enter right");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())).unwrap();
    assert!(tree["nodes"].as_object().unwrap().values().any(|node| node["aria"]["disabled"] == true), "disabled theme controls expose disabled accessibility state");

    let enabled: Screen = serde_json::from_value(json!({
        "version": "1", "id": "enabled-theme", "root": {
            "id": "theme", "type": "theme/ThemeEditor", "props": {"disabled": false}
        }
    })).unwrap();
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(enabled, window, cx).unwrap()));
    vcx.run_until_parked();
    let density = vcx.debug_bounds("segment Compact").expect("enabled density segment");
    vcx.simulate_click(density.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let events: Vec<_> = view.events().iter().filter(|event| event.event == "change").collect();
        assert_eq!(events.len(), 1);
        assert!(events[0].value.get("fontScale").is_some());
        assert!(events[0].value.get("radiusScale").is_some());
    });
}
