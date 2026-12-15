use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn load<'a>(cx: &'a mut TestAppContext, child: serde_json::Value) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({"version":"1","id":"button-items","root":{"id":"root","type":"layout/Stack","children":[child]}})).unwrap();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn button_groups_override_fallback_items_and_preserve_item_values(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, json!({"id":"group","type":"buttons/ButtonGroup","props":{"items":[{"label":"Fallback","value":"fallback"}],"groups":[{"items":[{"label":"Day","value":"day"},{"label":"Week","value":"week","disabled":true}]}]}}));
    let day = vcx.debug_bounds("cat-btn-group-0").unwrap();
    vcx.simulate_click(day.center(), Modifiers::none()); vcx.run_until_parked();
    let disabled = vcx.debug_bounds("cat-btn-group-1").unwrap();
    vcx.simulate_click(disabled.center(), Modifiers::none()); vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| { assert_eq!(view.events().len(), 1); assert_eq!(view.events()[0].value, json!("day")); });
}

#[gpui::test]
fn button_and_copy_item_specimens_emit_raw_values_and_respect_disabled(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, json!({"id":"buttons","type":"buttons/Button","props":{"groups":[{"items":[{"label":"Primary","value":"raw-primary"},{"label":"Off","value":"off","disabled":true}]}]}}));
    let primary = vcx.debug_bounds("cat-btn-buttons-0-0").unwrap(); vcx.simulate_click(primary.center(), Modifiers::none()); vcx.run_until_parked();
    let off = vcx.debug_bounds("cat-btn-buttons-0-1").unwrap(); vcx.simulate_click(off.center(), Modifiers::none()); vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| { assert_eq!(view.events().len(), 1); assert_eq!(view.events()[0].value, json!("raw-primary")); });
}

#[gpui::test]
fn copy_family_aliases_keep_each_declared_item_value(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, json!({"id":"share","type":"buttons/ShareButton","props":{"items":[{"label":"Copy","value":"copy-url"},{"label":"Share","value":"share-url"}]}}));
    let share = vcx.debug_bounds("cat-btn-share-1").unwrap();
    vcx.simulate_click(share.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1);
        assert_eq!(view.events()[0].component_type, "buttons/ShareButton");
        assert_eq!(
            view.events()[0].value,
            json!({"action": "click", "value": "share-url"})
        );
    });
}

#[gpui::test]
fn disabled_scalar_confirmation_does_not_arm_or_emit(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, json!({
        "id":"confirm", "type":"buttons/ConfirmButton",
        "props":{"label":"Delete caller item", "disabled":true}
    }));
    let button = vcx.debug_bounds("confirm-button").expect("disabled confirmation remains visible");
    for _ in 0..2 {
        vcx.simulate_click(button.center(), Modifiers::none());
        vcx.run_until_parked();
    }
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
