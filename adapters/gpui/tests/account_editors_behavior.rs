use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"account-editors",
        "root":{"id":"account-editor","type":kind,"props":props}
    }))
    .expect("valid account editor screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    eprintln!("account click {selector}: {bounds:?}");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

#[gpui::test]
fn profile_editor_edits_saves_and_discards_declared_fields(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/ProfileEditor",
        json!({
            "action":"save-caller",
            "fields":[
                {"name":"name", "label":"Name", "value":"Ada", "required":true},
                {"name":"bio", "label":"Bio", "type":"textarea", "value":"Notes"}
            ]
        }),
    );
    assert!(vcx.debug_bounds("account-profile-editor-field-0").is_some());
    assert!(vcx.debug_bounds("account-profile-editor-field-1").is_some());
    click(vcx, "account-profile-editor-field-0");
    vcx.simulate_input(" Lovelace");
    vcx.run_until_parked();
    click(vcx, "account-profile-editor-save");
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("save event");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["action"], "save-caller");
        assert_eq!(event.value["formData"]["name"], "Ada Lovelace");
        assert_eq!(event.value["formData"]["bio"], "Notes");
    });
    click(vcx, "account-profile-editor-discard");
    click(vcx, "account-profile-editor-save");
    vcx.read_entity(&view, |view, _| {
        let events = view.events();
        let changes: Vec<_> = events
            .iter()
            .filter(|event| event.event == "ely:change")
            .map(|event| event.value.clone())
            .collect();
        assert_eq!(
            changes,
            vec![
                json!({"name":"name","value":"Ada ","checked":false,"type":"text"}),
                json!({"name":"name","value":"Ada L","checked":false,"type":"text"}),
                json!({"name":"name","value":"Ada Lo","checked":false,"type":"text"}),
                json!({"name":"name","value":"Ada Lov","checked":false,"type":"text"}),
                json!({"name":"name","value":"Ada Love","checked":false,"type":"text"}),
                json!({"name":"name","value":"Ada Lovel","checked":false,"type":"text"}),
                json!({"name":"name","value":"Ada Lovela","checked":false,"type":"text"}),
                json!({"name":"name","value":"Ada Lovelac","checked":false,"type":"text"}),
                json!({"name":"name","value":"Ada Lovelace","checked":false,"type":"text"})
            ],
            "each text input event emits once; discard emits none"
        );
        let actions: Vec<_> = events
            .iter()
            .filter(|event| event.event == "ely:action")
            .collect();
        assert_eq!(
            actions.len(),
            2,
            "save is the only action source"
        );
        assert_eq!(events.len(), changes.len() + actions.len());
        assert_eq!(actions[1].value["formData"]["name"], "Ada");
    });
}

#[gpui::test]
fn api_key_manager_creates_revokes_copies_and_completes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/ApiKeyManager",
        json!({
            "createAction":"create-caller", "secret":"ely_live_test",
            "apiKeyFields":[{"name":"name", "label":"Key name", "value":"Deploy"}],
            "apiKeys":[{"value":"key-7", "label":"Caller key", "hint":"…7", "time":"Today", "text":"Never"}]
        }),
    );
    for selector in [
        "account-api-key-field-0",
        "account-api-key-create",
        "account-api-key-secret",
        "account-api-key-row-0",
    ] {
        assert!(vcx.debug_bounds(selector).is_some(), "{selector}");
    }
    click(vcx, "account-api-key-create");
    click(vcx, "account-api-key-revoke-0");
    click(vcx, "account-api-key-copy");
    let copied = vcx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("ely_live_test"));
    click(vcx, "account-api-key-done");
    assert!(
        vcx.debug_bounds("account-api-key-secret").is_none(),
        "Done hides the secret"
    );
    vcx.read_entity(&view, |view, _| {
        let actions: Vec<_> = view
            .events()
            .iter()
            .map(|event| event.value["action"].clone())
            .collect();
        assert_eq!(
            actions,
            vec![json!("create-caller"), json!("revoke-api-key")]
        );
        assert_eq!(view.events()[0].value["formData"]["name"], "Deploy");
        assert_eq!(view.events()[1].value["value"], "key-7");
    });
}

#[gpui::test]
fn account_editors_are_inert_when_disabled_and_api_keys_keep_empty_boundary(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for kind in ["account/ProfileEditor", "account/ApiKeyManager"] {
        let (view, vcx) = load(
            cx,
            kind,
            json!({"disabled":true, "fields":[{"name":"name", "label":"Name"}]}),
        );
        let target = if kind == "account/ProfileEditor" {
            "account-profile-editor-save"
        } else {
            "account-api-key-create"
        };
        click(vcx, target);
        vcx.read_entity(&view, |view, _| {
            assert!(view.events().is_empty(), "{kind} emitted while disabled")
        });
    }
    let (_, vcx) = load(
        cx,
        "account/ApiKeyManager",
        json!({"apiKeyFields":[], "apiKeys":[]}),
    );
    assert!(vcx.debug_bounds("account-api-key-empty").is_some());
}

#[gpui::test]
fn profile_typed_fields_validate_and_submit_successful_controls(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/ProfileEditor",
        json!({
            "fields":[
                {"name":"role", "label":"Role", "type":"select", "value":"viewer", "options":[{"label":"Viewer","value":"viewer"},{"label":"Editor","value":"editor"}]},
                {"name":"consent", "label":"Consent", "type":"checkbox", "value":"yes", "required":true},
                {"name":"password", "label":"Password", "type":"password"},
                {"name":"fixed", "label":"Fixed", "value":"readonly value", "readonly":true},
                {"name":"ignored", "label":"Ignored", "value":"disabled value", "disabled":true}
            ]
        }),
    );
    click(vcx, "account-profile-editor-save");
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().is_empty(),
            "required unchecked consent blocks save"
        )
    });
    assert!(
        vcx.debug_bounds("account-editor-validation-error")
            .is_some()
    );
    click(vcx, "account-profile-editor-field-0");
    vcx.simulate_keystrokes("end enter");
    vcx.run_until_parked();
    click(vcx, "account-profile-editor-field-1");
    click(vcx, "account-profile-editor-field-2");
    vcx.simulate_input("test-secret");
    vcx.run_until_parked();
    vcx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("sentinel".into())));
    vcx.simulate_keystrokes("secondary-a secondary-c");
    vcx.run_until_parked();
    assert_eq!(
        vcx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("sentinel"),
        "password control does not copy its secret"
    );
    click(vcx, "account-profile-editor-save");
    vcx.read_entity(&view, |view, _| {
        let payload = &view.events().last().expect("successful save").value;
        assert_eq!(payload["formData"]["role"], "editor");
        assert_eq!(payload["formData"]["consent"], "yes");
        assert_eq!(payload["formData"]["password"], "test-secret");
        assert_eq!(payload["formData"]["fixed"], "readonly value");
        assert!(payload["formData"].get("ignored").is_none());
    });
    click(vcx, "account-profile-editor-discard");
    click(vcx, "account-profile-editor-save");
    vcx.read_entity(&view, |view, _| {
        let events = view.events();
        let changes: Vec<_> = events
            .iter()
            .filter(|event| event.event == "ely:change")
            .map(|event| event.value.clone())
            .collect();
        let mut expected = vec![
            json!({"name":"role","value":"editor","type":"select-one"}),
            json!({"name":"consent","value":"yes","checked":true,"type":"checkbox"}),
        ];
        expected.extend("test-secret".chars().scan(String::new(), |value, ch| {
            value.push(ch);
            Some(json!({"name":"password","value":value.clone(),"checked":false,"type":"password"}))
        }));
        assert_eq!(changes, expected, "each accepted edit emits once; discard emits none");
        assert_eq!(events.iter().filter(|event| event.event == "ely:action").count(), 1);
        assert_eq!(events.len(), changes.len() + 1);
    });
}

#[gpui::test]
fn profile_fields_keep_duplicate_names_in_document_order(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/ProfileEditor",
        json!({
            "fields":[{"name":"tag","label":"First tag","value":"alpha"},{"name":"tag","label":"Second tag","value":"beta"}]
        }),
    );
    click(vcx, "account-profile-editor-save");
    vcx.read_entity(&view, |view, _| {
        let payload = &view.events().last().expect("save").value;
        assert_eq!(payload["formData"]["tag"], json!(["alpha", "beta"]));
        assert_eq!(
            payload["values"],
            json!([{"name":"tag","value":"alpha"},{"name":"tag","value":"beta"}])
        );
    });
}

#[gpui::test]
fn current_api_keys_cannot_revoke_and_required_or_disabled_fields_do_not_submit(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/ApiKeyManager",
        json!({
            "apiKeyFields":[
                {"name":"required", "label":"Required", "required":true},
                {"name":"hidden", "label":"Disabled", "value":"omit", "disabled":true}
            ],
            "apiKeys":[{"value":"current", "label":"Current", "current":true}]
        }),
    );
    click(vcx, "account-api-key-create");
    click(vcx, "account-api-key-revoke-0");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
