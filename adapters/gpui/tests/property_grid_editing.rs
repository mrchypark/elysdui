use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    title_disabled: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "property-grid-editing",
        "root": {"id": "properties", "type": "data/PropertyGrid", "props": {
            "groups": [{"label": "Layout", "fields": [
                {"name": "title", "label": "Title", "type": "text", "disabled": title_disabled, "value": "Caller \"quoted\" \\ path"},
                {"name": "width", "label": "Width", "type": "number", "min": 0, "max": 999, "step": "1", "value": "240"},
                {"name": "visible", "label": "Visible", "switch": true, "checked": true},
                {"name": "direction", "label": "Direction", "options": [
                    {"value": "row", "label": "Row", "selected": true},
                    {"value": "column", "label": "Column"}
                ]}
            ]}]
        }}
    }))
    .expect("valid PropertyGrid screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn property_grid_emits_browser_shaped_changes_for_declared_editors(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, false);

    let text = vcx
        .debug_bounds("cat-property-properties-0-0")
        .expect("text property");
    vcx.simulate_click(text.center(), Modifiers::none());
    vcx.simulate_keystrokes("end");
    vcx.simulate_input("!");
    vcx.run_until_parked();

    let number = vcx
        .debug_bounds("cat-property-properties-0-1")
        .expect("number property");
    vcx.simulate_click(number.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("320");
    vcx.run_until_parked();

    let checkbox = vcx
        .debug_bounds("cat-property-properties-0-2")
        .expect("checkbox property");
    vcx.simulate_click(checkbox.center(), Modifiers::none());
    vcx.run_until_parked();

    let select = vcx
        .debug_bounds("cat-property-properties-0-3")
        .expect("select property");
    vcx.simulate_click(select.center(), Modifiers::none());
    vcx.run_until_parked();
    let option = vcx
        .debug_bounds("option-row-option-1")
        .expect("second declared option");
    vcx.simulate_click(option.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        let values: Vec<_> = view.events().iter().map(|event| event.value.clone()).collect();
        assert!(values.contains(&json!({"name":"title","value":"Caller \"quoted\" \\ path!","checked":false,"type":"text"})));
        assert!(values.contains(&json!({"name":"width","value":"320","checked":false,"type":"number"})));
        assert!(values.contains(&json!({"name":"visible","value":"on","checked":false,"type":"checkbox"})));
        assert!(values.contains(&json!({"name":"direction","value":"column","type":"select-one"})));
        assert!(view.events().iter().all(|event| {
            event.node_id == "properties" && event.event == "ely:change"
        }));
    });
}

#[gpui::test]
fn disabled_property_grid_field_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, true);
    let text = vcx
        .debug_bounds("cat-property-properties-0-0")
        .expect("text property");
    vcx.simulate_click(text.center(), Modifiers::none());
    vcx.simulate_input("ignored");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    assert!(vcx.debug_bounds("cat-property-properties-0-0").is_some());
}
