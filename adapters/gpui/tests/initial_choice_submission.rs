use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

#[gpui::test]
fn untouched_declared_choice_selections_submit_their_successful_values(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "initial-choice-submit",
        "root": {
            "id": "form", "type": "form",
            "event": { "on": "submit", "action": "save", "target": "result" },
            "children": [
                {
                    "id": "status", "type": "forms/Select",
                    "props": {
                        "name": "status", "value": "closed",
                        "options": [
                            { "label": "Open", "value": "open", "selected": true },
                            { "label": "Closed", "value": "closed" }
                        ]
                    }
                },
                {
                    "id": "city", "type": "forms/Combobox",
                    "props": {
                        "name": "city",
                        "options": [
                            { "label": "Seoul", "value": "seoul", "selected": true },
                            { "label": "Busan", "value": "busan" }
                        ]
                    }
                },
                {
                    "id": "audiences", "type": "forms/MultiSelect",
                    "props": {
                        "name": "audiences",
                        "options": [
                            { "label": "Members", "value": "members", "selected": true },
                            { "label": "Guests", "value": "guests", "selected": true },
                            { "label": "Archived", "value": "archived", "selected": true, "disabled": true }
                        ]
                    }
                },
                {
                    "id": "empty-audiences", "type": "forms/MultiSelect",
                    "props": {
                        "name": "emptyAudiences",
                        "options": [
                            { "label": "Internal", "value": "internal" },
                            { "label": "External", "value": "external" }
                        ]
                    }
                },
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
    let submit = vcx.debug_bounds("cat-btn-submit").expect("submit button");
    vcx.simulate_click(submit.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.update(|_, cx| {
        view.update(cx, |view, _| {
            let request = view.drain_actions().pop().expect("submit action");
            assert_eq!(request.fields["status"], vec![json!("closed")]);
            assert_eq!(request.fields["city"], vec![json!("seoul")]);
            assert_eq!(
                request.fields["audiences"],
                vec![json!("members"), json!("guests")]
            );
            assert!(!request.fields.contains_key("emptyAudiences"));
            assert!(!request.fields["audiences"].contains(&json!("archived")));
        })
    });
}
