use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

#[gpui::test]
fn empty_multiselect_does_not_invent_a_selectable_default_option(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, cx) = cx.add_window_view(|_, _| CatalogueView::new());
    let screen: Screen = serde_json::from_value(json!({"version":"1","id":"empty-choices","root":{
        "id":"empty","type":"forms/MultiSelect","props":{"name":"audience","options":[]}
    }}))
    .unwrap();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    cx.run_until_parked();
    let root = cx
        .debug_bounds("multi-select-root")
        .expect("empty control remains visible");
    cx.simulate_click(root.center(), Modifiers::none());
    cx.run_until_parked();
    assert!(cx.debug_bounds("option-list").is_none());
    cx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty());
        assert!(view.value("audience").is_none());
    });
}

#[gpui::test]
fn empty_declared_choice_arrays_render_neutral_hosts_without_state_or_events(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, cx) = cx.add_window_view(|_, _| CatalogueView::new());
    let screen: Screen = serde_json::from_value(json!({"version":"1","id":"empty-controls","root":{"id":"root","type":"layout/Stack","children":[
        {"id":"radio","type":"forms/RadioGroup","props":{"options":[]}},
        {"id":"list","type":"forms/ListBox","props":{"options":[]}},
        {"id":"chips","type":"forms/ChoiceChips","props":{"options":[]}},
        {"id":"segment","type":"buttons/SegmentedControl","props":{"items":[]}},
        {"id":"toggle","type":"buttons/ToggleGroup","props":{"items":[]}},
        {"id":"steps","type":"navigation/Steps","props":{"items":[]}},
        {"id":"tree-absent","type":"lists/TreeSelect","props":{}},
        {"id":"tree-empty","type":"lists/TreeSelect","props":{"items":[]}}
    ]}})).unwrap();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    cx.run_until_parked();
    for selector in [
        "empty-choice-radio", "empty-choice-list", "empty-choice-chips",
        "empty-choice-segment", "empty-choice-toggle", "empty-choice-steps",
        "empty-choice-tree-absent", "empty-choice-tree-empty",
    ] {
        assert!(cx.debug_bounds(selector).is_some());
    }
    cx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty());
        for id in [
            "radio",
            "list",
            "chips",
            "segment",
            "toggle",
            "steps",
            "tree-absent",
            "tree-empty",
        ] {
            assert!(view.value(id).is_none());
        }
    });
}
