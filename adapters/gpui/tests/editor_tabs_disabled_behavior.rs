use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "editor-tabs-disabled",
        "root": {"id": "tabs", "type": "navigation/EditorTabs", "props": {
            "disabled": disabled, "value": "one",
            "items": [
                {"label": "one.rs", "value": "one", "closable": true},
                {"label": "two.rs", "value": "two", "closable": true}
            ]
        }}
    }))
    .expect("valid EditorTabs screen")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, disabled: bool) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

#[gpui::test]
fn disabled_editor_tabs_are_inert_and_enabled_tabs_emit_once(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, true);
    click(vcx, "editor-tab-two");
    click(vcx, "editor-close-one");
    vcx.simulate_keystrokes("tab enter space left right");
    vcx.run_until_parked();
    assert!(
        vcx.update(|window, cx| {
            window.focus_next(cx);
            window.focused(cx)
        })
        .is_none()
    );
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("active accessibility tree")
    }))
    .expect("valid accessibility tree");
    for label in ["one.rs", "two.rs"] {
        assert!(
            tree["nodes"]
                .as_object()
                .expect("accessibility nodes")
                .values()
                .any(|node| { node["aria"]["label"] == label && node["aria"]["disabled"] == true })
        );
    }

    load(&view, vcx, false);
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "editor-tab-two");
    vcx.read_entity(&view, |view, _| {
        let events = &view.events()[before..];
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].node_id, "tabs");
        assert_eq!(events[0].event, "ely:change");
        assert_eq!(
            events[0].value,
            json!({"name":"tab", "value":"two", "selected":true})
        );
    });

    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "editor-close-one");
    vcx.read_entity(&view, |view, _| {
        let events = &view.events()[before..];
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].node_id, "tabs");
        assert_eq!(events[0].event, "ely:change");
        assert_eq!(
            events[0].value,
            json!({"name":"editor-tab", "value":"one", "closed":true})
        );
    });
}

#[gpui::test]
fn per_item_disabled_editor_tab_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    let per_item: Screen = serde_json::from_value(json!({
        "version":"1", "id":"editor-tabs-item-disabled",
        "root":{"id":"tabs", "type":"navigation/EditorTabs", "props":{
            "value":"one", "items":[
                {"label":"one.rs", "value":"one", "closable":true},
                {"label":"two.rs", "value":"two", "disabled":true, "closable":true, "pinnable":true}
            ]
        }}
    }))
    .expect("valid per-item disabled EditorTabs screen");
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(per_item, window, cx).unwrap()
        })
    });
    vcx.run_until_parked();

    click(vcx, "editor-tab-two");
    click(vcx, "editor-close-two");
    click(vcx, "editor-pin-two");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
