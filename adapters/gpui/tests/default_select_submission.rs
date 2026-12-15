use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

#[gpui::test]
fn rendered_single_selects_submit_only_enabled_declared_values(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "default-select-submit",
        "root": {
            "id": "form", "type": "form",
            "event": { "on": "submit", "action": "save", "target": "result" },
            "children": [
                {
                    "id": "basic", "type": "basic/select",
                    "props": {
                        "name": "basic",
                        "options": [
                            { "label": "Unavailable", "value": "unavailable", "disabled": true },
                            { "label": "Enabled", "value": "enabled" }
                        ]
                    }
                },
                {
                    "id": "selected", "type": "forms/Select",
                    "props": {
                        "name": "selected",
                        "options": [
                            { "label": "First", "value": "first" },
                            { "label": "Selected", "value": "selected", "selected": true }
                        ]
                    }
                },
                {
                    "id": "timezone", "type": "forms/TimezoneSelect",
                    "props": {
                        "name": "timezone",
                        "options": [
                            { "label": "Unavailable time zone", "value": "unavailable", "disabled": true },
                            { "label": "Seoul", "value": "asia-seoul" }
                        ]
                    }
                },
                {
                    "id": "unknown", "type": "forms/Select",
                    "props": {
                        "name": "unknown", "value": "not-declared",
                        "options": [{ "label": "Known", "value": "known" }]
                    }
                },
                {
                    "id": "disabled", "type": "forms/Select",
                    "props": {
                        "name": "disabled", "value": "retired",
                        "options": [
                            { "label": "Active", "value": "active" },
                            { "label": "Retired", "value": "retired", "disabled": true }
                        ]
                    }
                },
                { "id": "core-select", "type": "select", "props": {
                    "name": "coreSelect", "label": "Core select", "value": "unknown",
                    "options": [{"label": "Known", "value": "known"}]
                }},
                { "id": "submit", "type": "basic/button", "props": { "type": "submit", "label": "Save" } },
                { "id": "result", "type": "region" }
            ]
        }
    }))
    .expect("valid screen");

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("timezone"), Some(&json!("asia-seoul")));
    });
    let submit = vcx
        .debug_bounds("cat-btn-submit")
        .expect("rendered submit button");
    vcx.simulate_click(submit.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.update(|_, cx| {
        view.update(cx, |view, _| {
            let request = view.drain_actions().pop().expect("submit action");
            assert_eq!(request.fields["basic"], vec![json!("enabled")]);
            assert_eq!(request.fields["selected"], vec![json!("selected")]);
            assert_eq!(request.fields["timezone"], vec![json!("asia-seoul")]);
            assert!(!request.fields.contains_key("coreSelect"));
            assert!(!request.fields.contains_key("unknown"));
            assert!(!request.fields.contains_key("disabled"));
        })
    });
}
