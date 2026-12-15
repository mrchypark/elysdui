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
        "version":"1", "id":"account-billing-variants",
        "root":{"id":"billing","type":kind,"props":props}
    }))
    .expect("valid billing variant screen");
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
fn payment_method_form_keeps_fields_and_submits_the_declared_action(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/PaymentMethodForm",
        json!({
            "compact": true,
            "now": "2026-10-01",
            "action": "save-caller-card",
            "actionLabel": "Store card",
            "fields": [
                {"name":"card_number", "label":"Card number", "value":"4242 4242 4242 4242"},
                {"name":"expiry", "label":"Expiry", "value":"10/27"},
                {"name":"cvc", "label":"Security code", "value":"123", "type":"password"},
                {"name":"name", "label":"Name on card", "value":"Ada Lovelace"},
                {"name":"receipt", "label":"Receipt email", "value":"ada@example.test", "readonly":true},
                {"name":"internal_note", "label":"Internal note", "value":"omit", "disabled":true}
            ]
        }),
    );
    assert!(vcx.debug_bounds("account-payment-method-form").is_some());
    assert!(vcx.debug_bounds("account-payment-method-field-0").is_some());
    assert!(vcx.debug_bounds("account-payment-method-field-5").is_some());
    click(vcx, "account-payment-method-submit");
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("payment submission");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["action"], "save-caller-card");
        assert_eq!(
            event.value["formData"]["card_number"],
            "4242 4242 4242 4242"
        );
        assert_eq!(event.value["formData"]["expiry"], "10/27");
        assert_eq!(event.value["formData"]["cvc"], "123");
        assert_eq!(event.value["formData"]["receipt"], "ada@example.test");
        assert!(event.value["formData"].get("internal_note").is_none());
        assert_eq!(
            event.value["values"],
            json!([
                {"name":"card_number","value":"4242 4242 4242 4242"},
                {"name":"expiry","value":"10/27"},
                {"name":"cvc","value":"123"},
                {"name":"name","value":"Ada Lovelace"},
                {"name":"receipt","value":"ada@example.test"}
            ])
        );
    });
}

#[gpui::test]
fn payment_method_form_rejects_invalid_card_and_expired_month(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    {
        let (view, vcx) = load(
            cx,
            "account/PaymentMethodForm",
            json!({
                "now":"2026-10-01",
                "fields":[
                    {"name":"card_number", "value":"4242"},
                    {"name":"expiry", "value":"09/26"},
                    {"name":"cvc", "value":"123"},
                    {"name":"name", "value":"Ada Lovelace"}
                ]
            }),
        );
        click(vcx, "account-payment-method-submit");
        assert!(
            vcx.debug_bounds("account-editor-validation-error")
                .is_some()
        );
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    }

    let (view, vcx) = load(
        cx,
        "account/PaymentMethodForm",
        json!({
            "now":"2026-10-01",
            "fields":[
                {"name":"card_number", "value":"4242424242424242"},
                {"name":"expiry", "value":"09/26"},
                {"name":"cvc", "value":"123"},
                {"name":"name", "value":"Ada Lovelace"}
            ]
        }),
    );
    click(vcx, "account-payment-method-submit");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn payment_method_form_root_disabled_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/PaymentMethodForm",
        json!({"disabled":true, "fields":[{"name":"card_number", "label":"Card number"}]}),
    );
    click(vcx, "account-payment-method-submit");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn usage_quota_is_quota_only_and_keeps_caller_text_and_resets(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    {
        let (view, vcx) = load(
            cx,
            "account/UsageQuota",
            json!({
                "items":[{"label":"Caller quota", "text":"7 of 11 caller units", "value":7, "max":11}],
                "resets":"Caller reset copy"
            }),
        );
        for selector in [
            "account-usage-quota",
            "account-usage-quota-item-0",
            "account-usage-quota-resets",
        ] {
            assert!(vcx.debug_bounds(selector).is_some(), "{selector}");
        }
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    }

    let (_, empty_vcx) = load(cx, "account/UsageQuota", json!({"items":[]}));
    assert!(empty_vcx.debug_bounds("account-usage-quota").is_some());
    assert!(
        empty_vcx
            .debug_bounds("account-usage-quota-item-0")
            .is_none()
    );
}
