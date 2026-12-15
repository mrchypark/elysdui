use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    node_type: &str,
    props: serde_json::Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "steps-wizard-test",
        "root": {"id": "flow", "type": node_type, "props": props}
    }))
    .expect("valid steps screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn wizard_keeps_selected_stage_skips_disabled_and_finishes_with_raw_value(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "navigation/Wizard",
        json!({
            "actionLabel": "Continue",
            "items": [
                {"label":"Account","value":"account","selected":true,"stageContent":"Account stage"},
                {"label":"Plan","value":"plan","disabled":true,"stageContent":"Plan stage"},
                {"label":"Confirm","value":"confirm","number":"3","stageContent":"Confirm stage"}
            ]
        }),
    );
    vcx.debug_bounds("wizard-stage-flow-account")
        .expect("selected stage content");
    let wizard = vcx
        .debug_bounds("wizard-root-flow")
        .expect("wizard controls");
    vcx.simulate_click(
        gpui::point(wizard.right() - px(16.), wizard.bottom() - px(16.)),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    vcx.debug_bounds("wizard-stage-flow-confirm")
        .expect("stage after disabled item is skipped");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("flow"), Some(&json!("confirm")));
        assert!(
            view.events()
                .iter()
                .any(|event| { event.event == "change" && event.value == json!("confirm") })
        );
    });
    let wizard = vcx
        .debug_bounds("wizard-root-flow")
        .expect("finish control");
    vcx.simulate_click(
        gpui::point(wizard.right() - px(16.), wizard.bottom() - px(16.)),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events()
                .iter()
                .filter(|event| event.event == "change" && event.value == json!("confirm"))
                .count(),
            2,
            "Finish emits the selected raw value"
        );
    });
}

#[gpui::test]
fn disabled_roots_and_items_are_inert_at_phone_width(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "navigation/Steps",
        json!({
            "disabled": true,
            "items": [
                {"label":"Account","value":"account","selected":true},
                {"label":"Confirm","value":"confirm"}
            ]
        }),
    );
    let wizard = vcx
        .debug_bounds("steps-root")
        .expect("visible disabled controls");
    for point in [
        gpui::point(wizard.left() + px(16.), wizard.top() + px(16.)),
        gpui::point(wizard.right() - px(16.), wizard.bottom() - px(16.)),
    ] {
        vcx.simulate_click(point, Modifiers::none());
        vcx.run_until_parked();
    }
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    let (view, vcx) = load(
        cx,
        "navigation/Steps",
        json!({
            "items": [
                {"label":"Account","value":"account","selected":true},
                {"label":"Blocked","value":"blocked","disabled":true},
                {"label":"Confirm","value":"confirm"}
            ]
        }),
    );
    let steps = vcx.debug_bounds("steps-root").expect("disabled stage");
    vcx.simulate_click(
        gpui::point(steps.left() + steps.size.width / 2., steps.top() + px(16.)),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn vertical_steps_have_no_footer_and_select_enabled_raw_value(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "navigation/Steps",
        json!({
            "vertical": true,
            "items": [
                {"label":"Account","value":"account","completed":true,"number":"one"},
                {"label":"Plan","value":"plan","selected":true,"ordinal":"two"}
            ]
        }),
    );
    let steps = vcx
        .debug_bounds("steps-root")
        .expect("vertical first stage");
    assert!(vcx.debug_bounds("wizard-root-flow").is_none());
    vcx.simulate_click(
        gpui::point(steps.left() + px(16.), steps.top() + px(16.)),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("flow"), Some(&json!("account")));
        assert!(
            view.events()
                .iter()
                .any(|event| event.value == json!("account"))
        );
    });
}
