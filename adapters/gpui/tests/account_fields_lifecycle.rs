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
        "version":"1", "id":"account-fields-lifecycle",
        "root":{"id":"account-editor","type":kind,"props":props}
    }))
    .unwrap();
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
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

#[gpui::test]
fn account_field_edits_emit_named_outer_changes_and_keep_submit_data(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/ProfileEditor",
        json!({"fields":[
            {"name":"display_name","label":"Display name","value":"Ada"}
        ]}),
    );
    click(vcx, "account-profile-editor-field-0");
    vcx.simulate_input(" Lovelace");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("outer field change");
        assert_eq!(event.node_id, "account-editor");
        assert_eq!(event.event, "ely:change");
        assert_eq!(
            event.value,
            json!({
                "name":"display_name",
                "value":"Ada Lovelace",
                "checked":false,
                "type":"text"
            })
        );
        assert_eq!(view.value("account-editor"), Some(&event.value));
    });
    click(vcx, "account-profile-editor-save");
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("save action");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["formData"]["display_name"], "Ada Lovelace");
    });
}

#[gpui::test]
fn readonly_and_disabled_account_fields_do_not_emit_changes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/ProfileEditor",
        json!({"fields":[
            {"name":"note","label":"Note","type":"textarea","value":"Read only","readonly":true,"rows":4},
            {"name":"token","label":"Token","type":"password","value":"secret","readonly":true},
            {"name":"private","label":"Private","value":"Disabled","disabled":true}
        ]}),
    );
    click(vcx, "account-profile-editor-field-0");
    vcx.simulate_keystrokes("secondary-a secondary-c");
    vcx.run_until_parked();
    assert_eq!(
        vcx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("Read only"),
        "readonly text remains focusable and copyable"
    );
    vcx.simulate_input(" changed");
    vcx.simulate_keystrokes("secondary-a secondary-x secondary-v secondary-z secondary-shift-z");
    vcx.run_until_parked();
    vcx.update(|_, cx| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string("sentinel".into()))
    });
    click(vcx, "account-profile-editor-field-1");
    vcx.simulate_keystrokes("secondary-a secondary-c");
    vcx.run_until_parked();
    assert_eq!(
        vcx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("sentinel"),
        "readonly password retains secure copy behavior"
    );
    vcx.simulate_input(" changed");
    click(vcx, "account-profile-editor-field-2");
    vcx.simulate_input("9");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap_or_default());
    assert!(tree.contains("Read only"), "readonly input remains exposed to accessibility");
    click(vcx, "account-profile-editor-save");
    vcx.read_entity(&view, |view, _| {
        let payload = &view.events().last().expect("save action").value;
        assert_eq!(payload["formData"]["note"], "Read only");
        assert_eq!(payload["formData"]["token"], "secret");
        assert!(payload["formData"].get("private").is_none());
    });
}

#[gpui::test]
fn account_choice_edits_emit_outer_change(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/ApiKeyManager",
        json!({"apiKeyFields":[{
            "name":"scope","label":"Scope","type":"select","value":"read",
            "options":[{"label":"Read","value":"read"},{"label":"Write","value":"write"}]
        }]}),
    );
    click(vcx, "account-api-key-field-0");
    vcx.simulate_keystrokes("end enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("outer choice change");
        assert_eq!(event.event, "ely:change");
        assert_eq!(
            event.value,
            json!({"name":"scope","value":"write","type":"select-one"})
        );
    });
}

#[gpui::test]
fn discard_does_not_emit_queued_reset_changes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/ProfileEditor",
        json!({"fields":[
            {"name":"name","label":"Name","value":"Ada"},
            {"name":"bio","label":"Bio","type":"textarea","value":"Notes"},
            {"name":"password","label":"Password","type":"password","value":""}
        ]}),
    );
    click(vcx, "account-profile-editor-field-0");
    vcx.simulate_input("x");
    vcx.run_until_parked();
    let before_discard = vcx.read_entity(&view, |view, _| view.events().len());

    click(vcx, "account-profile-editor-discard");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), before_discard, "discard must not emit reset values");
    });

    click(vcx, "account-profile-editor-field-0");
    vcx.simulate_input("y");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), before_discard + 1);
        assert_eq!(
            view.events().last().unwrap().value,
            json!({"name":"name","value":"Aday","checked":false,"type":"text"})
        );
    });
}
