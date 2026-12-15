use ely_gpui_component::init_for_tests;
use elysdui_gpui::{
    catalogue::{CatalogueContract, CatalogueRegistry, CatalogueView},
    dashboard::{Screen, ScreenNode},
    runtime::{self, ActionRequest},
};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::{Value, json};

fn screen(value: Value) -> Screen {
    serde_json::from_value(value).expect("valid screen")
}

fn action_screen() -> Screen {
    screen(json!({
        "version": "1",
        "id": "runtime",
        "root": {
            "id": "root",
            "type": "layout/Stack",
            "children": [
                { "id": "outside", "type": "forms/Input", "props": { "name": "outside", "value": "before" } },
                {
                    "id": "target",
                    "type": "region",
                    "children": [
                        { "id": "inside", "type": "forms/Input", "props": { "name": "inside", "value": "old" } },
                        {
                            "id": "save",
                            "type": "basic/button",
                            "props": { "label": "Save", "value": "save" },
                            "events": [
                                { "on": "click", "action": "save", "target": "target", "payload": { "source": { "path": "/action", "type": "string" } } },
                                { "on": "ely:action", "action": "save-source", "target": "target", "sourceAction": "save", "payload": { "source": { "path": "/action", "type": "string" } } }
                            ]
                        }
                    ]
                }
            ]
        }
    }))
}

fn data_action_screen() -> Screen {
    let mut source = action_screen();
    let inside = &mut source.root.children[1].children[0];
    inside.props.remove("value");
    inside
        .bindings
        .insert("value".into(), "/server/inside".into());
    source
}

fn replacement_region(value: &str) -> ScreenNode {
    serde_json::from_value(json!({
        "id": "target",
        "type": "region",
        "children": [
            { "id": "inside", "type": "forms/Input", "props": { "name": "inside", "value": value } }
        ]
    }))
    .expect("valid replacement region")
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect("click target rendered");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

#[gpui::test]
fn loads_bindings_conditions_repeats_templates_and_drains_on_reload(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let source = screen(json!({
        "version": "1",
        "id": "composition",
        "templates": {
            "line": {
                "params": { "label": { "type": "string", "required": true } },
                "root": { "id": "line", "type": "forms/Input", "props": { "name": "line" }, "bindings": { "value": "/@params/label" } }
            }
        },
        "root": {
            "id": "root",
            "type": "layout/Stack",
            "children": [
                { "id": "bound", "type": "forms/Input", "bindings": { "value": "/name" } },
                { "id": "shown", "type": "text", "props": { "text": "visible" }, "when": { "op": "eq", "path": "/show", "value": true } },
                { "id": "row", "use": "line", "repeat": { "items": "/rows", "as": "row", "key": "/id" }, "paramBindings": { "label": "/@vars/row/label" } }
            ]
        }
    }));

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen_with_data(
                source.clone(),
                json!({"name": "Ada", "show": true, "rows": [{"id": "a", "label": "A"}, {"id": "b", "label": "B"}]}),
                window,
                cx,
            )
            .expect("load composed screen");
            view.set_text("bound", "Grace", cx);
            assert_eq!(view.drain_events().len(), 1);
            view.load_screen_with_data(source, json!({"name": "Ada", "show": true, "rows": []}), window, cx)
                .expect("reload clears queues");
            assert!(view.drain_events().is_empty());
            assert!(view.drain_actions().is_empty());
        });
    });
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("bound"), Some(&json!("Ada")))
    });
}

#[gpui::test]
fn clicks_match_source_action_and_keep_repeated_control_ids_independent(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(action_screen(), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    click(&mut vcx, "cat-btn-save");

    vcx.update(|_, cx| {
        view.update(cx, |view, _cx| {
            let actions = view.drain_actions();
            assert_eq!(actions.len(), 1);
            assert_eq!(actions[0].action, "save");
            assert_eq!(actions[0].payload["source"], json!("save"));
            view.trigger_event("save", "basic/button", "ely:action", json!("other"), _cx);
            assert!(view.drain_actions().is_empty());
            view.trigger_event("save", "basic/button", "ely:action", json!("save"), _cx);
            let source_action = view.drain_actions();
            assert_eq!(source_action.len(), 1);
            assert_eq!(source_action[0].action, "save-source");
            assert_eq!(source_action[0].payload["source"], json!("save"));
        });
    });
}

#[gpui::test]
fn form_submit_includes_submitter_and_omits_disabled_or_unchecked_controls(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let form = screen(json!({
        "version": "1", "id": "form-screen",
        "root": {
            "id": "form", "type": "form",
            "event": { "on": "submit", "action": "submit", "target": "target", "payload": { "submitter": { "path": "/submitter/value", "type": "string" } } },
            "children": [
                { "id": "first", "type": "forms/Input", "props": { "name": "tag", "value": "a" } },
                { "id": "second", "type": "forms/Input", "props": { "name": "tag", "value": "b" } },
                { "id": "off", "type": "checkbox", "props": { "name": "off", "label": "Off", "checked": false } },
                { "id": "disabled", "type": "forms/Input", "props": { "name": "disabled", "value": "no", "disabled": true } },
                { "id": "submit", "type": "basic/button", "props": { "type": "submit", "name": "intent", "value": "save", "label": "Save" } },
                { "id": "target", "type": "region" }
            ]
        }
    }));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(form, window, cx).unwrap())
    });
    vcx.run_until_parked();
    vcx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.set_text("first", "first-edit", cx);
            view.set_text("second", "second-edit", cx);
            assert_eq!(view.value("first"), Some(&json!("first-edit")));
            assert_eq!(view.value("second"), Some(&json!("second-edit")));
        });
    });
    click(&mut vcx, "cat-btn-submit");
    vcx.update(|_, cx| {
        view.update(cx, |view, _| {
            let request = view.drain_actions().pop().expect("submit action");
            assert_eq!(request.action, "submit");
            assert_eq!(request.payload["submitter"], json!("save"));
            assert_eq!(
                request.fields["tag"],
                vec![json!("first-edit"), json!("second-edit")]
            );
            assert_eq!(request.fields["intent"], vec![json!("save")]);
            assert!(!request.fields.contains_key("off"));
            assert!(!request.fields.contains_key("disabled"));
        })
    });
}

#[gpui::test]
fn action_responses_replace_only_the_target_and_reject_stale_or_invalid_updates(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(action_screen(), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    vcx.update(|_, cx| view.update(cx, |view, cx| view.set_text("outside", "draft", cx)));
    click(&mut vcx, "cat-btn-save");
    click(&mut vcx, "cat-btn-save");

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let actions = view.drain_actions();
            assert_eq!(actions.len(), 2);
            let superseded = &actions[0];
            let request = &actions[1];
            assert!(
                !view
                    .apply_action_response(superseded, replacement_region("superseded"), window, cx)
                    .unwrap()
            );
            let mut stale: ActionRequest = request.clone();
            stale.generation += 1;
            assert!(
                !view
                    .apply_action_response(&stale, replacement_region("stale"), window, cx)
                    .unwrap()
            );

            let before = view.screen().cloned();
            assert!(
                view.apply_action_response(
                    request,
                    serde_json::from_value(json!({"id":"wrong","type":"region"})).unwrap(),
                    window,
                    cx
                )
                .is_err()
            );
            assert_eq!(view.screen(), before.as_ref());
            assert!(
                view.apply_action_response(request, replacement_region("new"), window, cx)
                    .unwrap()
            );
            assert_eq!(view.value("outside"), Some(&json!("draft")));
            assert_eq!(view.value("inside"), Some(&json!("new")));
        })
    });
}

#[gpui::test]
fn parent_response_invalidates_pending_descendant_response(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let source = screen(json!({
        "version": "1", "id": "nested-actions",
        "root": {
            "id": "root", "type": "layout/Stack", "children": [{
                "id": "parent", "type": "region", "children": [
                    {
                        "id": "child", "type": "region", "children": [{
                            "id": "child-action", "type": "basic/button", "props": { "label": "Child" },
                            "events": [{ "on": "click", "action": "child", "target": "child" }]
                        }]
                    },
                    {
                        "id": "parent-action", "type": "basic/button", "props": { "label": "Parent" },
                        "events": [{ "on": "click", "action": "parent", "target": "parent" }]
                    }
                ]
            }]
        }
    }));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
    });
    vcx.run_until_parked();
    click(&mut vcx, "cat-btn-child-action");
    click(&mut vcx, "cat-btn-parent-action");

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let actions = view.drain_actions();
            let child = &actions[0];
            let parent = &actions[1];
            let parent_replacement: ScreenNode = serde_json::from_value(json!({
                "id": "parent", "type": "region", "children": [{
                    "id": "child", "type": "region", "children": [{
                        "id": "fresh", "type": "text", "props": { "text": "fresh" }
                    }]
                }]
            }))
            .unwrap();
            let child_replacement: ScreenNode = serde_json::from_value(json!({
                "id": "child", "type": "region", "children": [{
                    "id": "stale", "type": "text", "props": { "text": "stale" }
                }]
            }))
            .unwrap();

            assert!(view
                .apply_action_response(parent, parent_replacement, window, cx)
                .unwrap());
            assert!(!view
                .apply_action_response(child, child_replacement, window, cx)
                .unwrap());
            assert!(runtime::find_node(&view.screen().unwrap().root, "fresh").is_some());
            assert!(runtime::find_node(&view.screen().unwrap().root, "stale").is_none());
        })
    });
}

#[gpui::test]
fn action_data_resolves_and_replaces_the_declared_region(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen_with_data(
                data_action_screen(),
                json!({"server": {"inside": "before"}}),
                window,
                cx,
            )
            .unwrap();
            view.set_text("outside", "draft", cx);
        });
    });
    vcx.run_until_parked();
    click(&mut vcx, "cat-btn-save");
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let request = view.drain_actions().pop().expect("save action");
            assert!(
                view.apply_action_data(
                    &request,
                    json!({"server": {"inside": "from-data"}}),
                    window,
                    cx
                )
                .unwrap()
            );
            assert_eq!(view.value("outside"), Some(&json!("draft")));
            assert_eq!(view.value("inside"), Some(&json!("from-data")));
        });
    });
}

#[gpui::test]
fn trusted_contract_slots_render_children(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let mut registry = CatalogueRegistry::global().clone();
    registry
        .register(
            serde_json::from_value::<CatalogueContract>(json!({
                "name": "trusted/Card", "container": "stack", "slots": { "header": {} }
            }))
            .unwrap(),
        )
        .unwrap();
    let (view, vcx) = cx.add_window_view(move |_, _| CatalogueView::with_registry(registry));
    let custom = screen(json!({
        "version": "1", "id": "slots",
        "root": { "id": "card", "type": "trusted/Card", "slots": {
            "header": [{ "id": "slot-button", "type": "basic/button", "props": { "label": "Slot" } }]
        }}
    }));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(custom, window, cx).unwrap())
    });
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("cat-btn-slot-button").is_some());
}

#[gpui::test]
fn generic_radio_uses_radio_control_and_submits_only_the_selected_peer(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let source = screen(json!({"version":"1","id":"radios","root":{
    "id":"form","type":"form","event":{"on":"submit","action":"save","target":"target"},
    "children":[
        {"id":"first","type":"forms/Input","props":{"type":"radio","name":"choice","label":"One","value":"one","checked":true}},
        {"id":"second","type":"forms/Input","props":{"type":"radio","name":"choice","label":"Two","value":"two","checked":false}},
        {"id":"submit","type":"basic/button","props":{"label":"Save","type":"submit"}},
            {"id":"target","type":"region"}
    ]}}));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let bounds = vcx
        .debug_bounds("radio-choice-Name(\"cat-node-1-0-second\")")
        .expect("actual Radio control rendered");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.update(|_, cx| {
        view.update(cx, |view, _| {
            assert_eq!(view.value("first"), Some(&json!(false)));
            assert_eq!(view.value("second"), Some(&json!(true)));
        })
    });
    click(&mut vcx, "cat-btn-submit");
    vcx.update(|_, cx| {
        view.update(cx, |view, _| {
            assert_eq!(
                view.drain_actions().pop().unwrap().fields["choice"],
                vec!["two"]
            );
        })
    });
}
