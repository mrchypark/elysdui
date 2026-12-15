use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext};
use serde_json::json;

#[gpui::test]
fn trigger_event_preserves_structured_detail_payloads(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "structured-event-detail",
        "root": {"id":"target","type":"region","children":[{
            "id": "editor-tabs",
            "type": "navigation/EditorTabs",
            "props": {
                "items": [{ "label": "Settings", "value": "settings" }]
            },
            "events": [{
                "on": "ely:change",
                "action": "update-tab",
                "target": "target",
                "payload": {
                    "name": { "path": "/name", "type": "string" },
                    "value": { "path": "/value", "type": "string" },
                    "selected": { "path": "/selected", "type": "boolean" }
                }
            }]
        }]}
    }))
    .expect("valid screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap());
    });
    vcx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.trigger_event(
                "editor-tabs",
                "navigation/EditorTabs",
                "ely:change",
                json!({"name": "activeTab", "value": "settings", "selected": true}),
                cx,
            );
            let actions = view.drain_actions();
            assert_eq!(actions.len(), 1);
            assert_eq!(actions[0].action, "update-tab");
            assert_eq!(actions[0].payload["name"], json!("activeTab"));
            assert_eq!(actions[0].payload["value"], json!("settings"));
            assert_eq!(actions[0].payload["selected"], json!(true));
        });
    });
}
