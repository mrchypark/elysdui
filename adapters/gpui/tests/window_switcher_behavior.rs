use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn screen(items: Option<serde_json::Value>, disabled: bool) -> Screen {
    let mut props = json!({
        "label": "Documents", "title": "Choose a document", "description": "Open work",
        "actionLabel": "Switch document", "hideHeader": false, "rtl": true, "disabled": disabled
    });
    if let Some(items) = items { props["items"] = items; }
    serde_json::from_value(json!({
        "version": "1", "id": "window-switcher",
        "root": { "id": "root", "type": "layout/Stack", "children": [{
            "id": "switcher", "type": "shell/WindowSwitcher", "props": props
        }]}
    })).expect("WindowSwitcher contract")
}

fn open(view: &gpui::Entity<CatalogueView>, cx: &mut gpui::VisualTestContext) {
    let trigger = cx.debug_bounds("window-switcher-open-switcher").expect("caller action-label trigger");
    cx.simulate_click(trigger.center(), Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn declared_window_switcher_item_emits_raw_id_and_closes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen(Some(json!([
        {"value":"doc-17","label":"Caller document","content":"Edited","action":"open-document"}
    ])), false), window, cx).unwrap()));
    vcx.run_until_parked();
    open(&view, &mut vcx);
    let choice = vcx.debug_bounds("window-switcher-row-0").expect("declared switcher choice");
    vcx.simulate_click(choice.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("window-switcher-panel").is_none(), "choice closes switcher");
    vcx.read_entity(&view, |view, _| {
        let event = view.events().iter().find(|event| event.node_id == "switcher" && event.event == "ely:action").expect("declared action event");
        assert_eq!(event.value, json!("doc-17"));
    });
}

#[gpui::test]
fn explicit_empty_or_disabled_window_switcher_never_invents_or_opens_choices(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen(Some(json!([])), false), window, cx).unwrap()));
    vcx.run_until_parked();
    open(&view, &mut vcx);
    assert!(vcx.debug_bounds("window-switcher-row-0").is_none(), "explicit empty items does not enumerate host windows");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen(Some(json!([{"value":"doc-17","label":"Caller document"}])), true), window, cx).unwrap()));
    vcx.run_until_parked();
    let trigger = vcx.debug_bounds("window-switcher-open-switcher").expect("disabled trigger remains visible");
    vcx.simulate_click(trigger.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("window-switcher-panel").is_none(), "disabled trigger does not open");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
