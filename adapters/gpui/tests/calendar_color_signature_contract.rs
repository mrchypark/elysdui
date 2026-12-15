use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "calendar-color-signature-contract",
        "root": {
            "id": "root", "type": "layout/Stack",
            "children": [
                {
                    "id": "calendar", "type": "forms/Calendar",
                    "event": { "on": "change", "action": "calendar-change", "target": "result" },
                    "props": { "name": "day", "value": "2026-10-14", "disabled": disabled }
                },
                {
                    "id": "color", "type": "forms/ColorPicker",
                    "event": { "on": "change", "action": "color-change", "target": "result" },
                    "props": { "name": "accent", "value": "#ff0000", "disabled": disabled }
                },
                {
                    "id": "signature", "type": "forms/SignaturePad",
                    "event": { "on": "change", "action": "signature-change", "target": "result" },
                    "props": { "name": "signature", "value": "Typed Ada", "disabled": disabled }
                },
                { "id": "result", "type": "region" }
            ]
        }
    }))
    .expect("valid calendar, color, and signature screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    disabled: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn documented_initial_values_redraw_actual_calendar_color_and_signature_elements(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, false);

    let selected_before = vcx
        .debug_bounds("calendar-selected")
        .expect("initial calendar value is rendered");
    let thumb_before = vcx
        .debug_bounds("color-picker-hue-thumb")
        .expect("initial color value is rendered");
    assert!(
        vcx.debug_bounds("signature-pad-typed-input").is_some(),
        "the Go SignaturePad typed input is rendered"
    );

    vcx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.set_value("calendar", json!("2026-10-15"), cx);
            view.set_value("color", json!("#00ff00"), cx);
            view.set_value("signature", json!(""), cx);
        })
    });
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();

    assert_ne!(
        vcx.debug_bounds("calendar-selected"),
        Some(selected_before),
        "runtime calendar value moves the rendered selected day"
    );
    assert_ne!(
        vcx.debug_bounds("color-picker-hue-thumb"),
        Some(thumb_before),
        "runtime color value moves the rendered color thumb"
    );
    assert!(
        vcx.debug_bounds("signature-pad-typed-input").is_some(),
        "an empty runtime signature value keeps the editable typed input"
    );
}

#[gpui::test]
fn disabled_calendar_color_and_signature_are_rendered_but_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, true);
    for selector in [
        "calendar-selected",
        "color-picker-plane",
        "signature-pad-surface",
    ] {
        let bounds = vcx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("disabled control is rendered: {selector}"));
        vcx.simulate_click(bounds.center(), Modifiers::none());
        vcx.run_until_parked();
    }
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().is_empty(),
            "disabled roots must not emit changes"
        );
        assert_eq!(view.value("calendar"), Some(&json!("2026-10-14")));
        assert_eq!(view.value("color"), Some(&json!("#ff0000")));
        assert_eq!(view.value("signature"), Some(&json!("Typed Ada")));
    });
}
