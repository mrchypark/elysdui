use ely_gpui_component::init_for_tests;
use elysdui_gpui::{
    catalogue::CatalogueView,
    dashboard::Screen,
    runtime,
};
use gpui::{AppContext, TestAppContext};
use serde_json::{Value, json};

fn screen(kind: &str, props: Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "pin-required-form",
        "root": {
            "id": "auth-form",
            "type": "form",
            "children": [
                {
                    "id": "pin-stack",
                    "type": "layout/Stack",
                    "children": [{"id": "pin", "type": kind, "props": props}]
                },
                {"id": "submit", "type": "basic/button", "props": {"type": "submit", "label": "Verify"}}
            ]
        }
    }))
    .expect("valid nested PIN form screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(kind, props), window, cx)
                .expect("PIN form loads")
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn submit(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext) {
    vcx.update(|_, cx| view.update(cx, |view, cx| view.submit("submit", cx)));
    vcx.run_until_parked();
}

#[gpui::test]
fn required_pin_submit_requires_all_effective_slots_but_exempts_disabled_and_raw_zero_slots(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load(cx, "forms/PinInput", json!({"name": "code", "required": true}));
    submit(&view, vcx);
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.validation_error(), Some("Enter every PIN digit."));
        assert!(view.events().is_empty(), "empty PIN must not submit");
    });

    vcx.update(|_, cx| view.update(cx, |view, cx| view.set_value("pin", json!("12"), cx)));
    submit(&view, vcx);
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.validation_error(), Some("Enter every PIN digit."));
        assert!(view.events().is_empty(), "partial PIN must not submit");
    });

    vcx.update(|_, cx| view.update(cx, |view, cx| view.set_value("pin", json!("1234"), cx)));
    submit(&view, vcx);
    vcx.read_entity(&view, |view, _| {
        assert!(view.validation_error().is_none());
        assert_eq!(view.events().last().expect("submit").event, "submit");
        assert_eq!(
            runtime::successful_controls(&view.screen().expect("screen").root, view.values()),
            std::collections::BTreeMap::from([("code".into(), vec![json!("1234")])]),
            "successful form data uses the normalized current PIN"
        );
    });

    let (disabled, disabled_vcx) = load(
        cx,
        "forms/PinInput",
        json!({"name": "code", "required": true, "disabled": true}),
    );
    submit(&disabled, disabled_vcx);
    disabled_vcx.read_entity(&disabled, |view, _| {
        assert!(view.validation_error().is_none());
        assert_eq!(view.events().last().expect("submit").event, "submit");
        assert!(runtime::successful_controls(&view.screen().expect("screen").root, view.values()).is_empty());
    });

    let (raw, raw_vcx) = load(
        cx,
        "basic/pin-input",
        json!({"name": "code", "required": true, "items": []}),
    );
    submit(&raw, raw_vcx);
    raw_vcx.read_entity(&raw, |view, _| {
        assert!(view.validation_error().is_none());
        assert_eq!(view.events().last().expect("submit").event, "submit");
        assert_eq!(
            runtime::successful_controls(&view.screen().expect("screen").root, view.values()),
            std::collections::BTreeMap::from([("code".into(), vec![json!("")])]),
            "raw zero-slot PIN follows the web template and remains a successful empty control"
        );
    });
}

#[gpui::test]
fn otp_alias_normalizes_initial_value_and_rejects_partial_required_code(cx:&mut TestAppContext) {
    let (view,vcx)=load(cx,"forms/OTPInput",json!({"name":"code","label":"Caller OTP","required":true,"value":"a1b2"}));
    assert!(vcx.debug_bounds("pin-visible-label").is_some());
    assert!(vcx.debug_bounds("pin-cell-3").is_some());
    vcx.read_entity(&view,|view,_|assert_eq!(view.value("pin"),Some(&json!("12"))));
    submit(&view,vcx);
    vcx.read_entity(&view,|view,_|{assert_eq!(view.validation_error(),Some("Enter every PIN digit."));assert!(view.events().is_empty());});
    vcx.update(|_,cx|view.update(cx,|view,cx|view.set_value("pin",json!("1234"),cx)));
    submit(&view,vcx);
    vcx.read_entity(&view,|view,_|{assert!(view.validation_error().is_none());assert_eq!(view.events().last().unwrap().event,"submit");});
}
