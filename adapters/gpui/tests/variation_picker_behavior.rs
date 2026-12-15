use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px};
use serde_json::json;

#[gpui::test]
fn variation_picker_keeps_all_options_and_emits_their_raw_values(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "variation-picker",
        "root": {"id":"variation","type":"generative/VariationPicker","props":{
            "url":"https://example.test/hero.png",
            "options": (0..6).map(|index| json!({
                "value":format!("raw-{index}"), "label":format!("Variation {index}"),
                "url":format!("https://example.test/{index}.png"), "selected":index == 2
            })).collect::<Vec<_>>()
        }}
    }))
    .expect("valid variation picker screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();

    let selected = vcx
        .debug_bounds("variation-choice-2")
        .expect("declared selected variation");
    vcx.simulate_click(selected.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty(), "declared selected option remains selected")
    });
    let last = vcx
        .debug_bounds("variation-choice-5")
        .expect("sixth declared variation is reachable at phone width");
    vcx.simulate_click(last.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("variation"), Some(&json!("raw-5")));
        assert_eq!(
            view.events()
                .iter()
                .map(|event| (event.event.as_str(), event.value.clone()))
                .collect::<Vec<_>>(),
            vec![("click", json!("raw-5")), ("change", json!("raw-5"))]
        );
    });
}

#[gpui::test]
fn variation_picker_accepts_empty_options_without_a_placeholder_choice(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"empty-variation",
        "root":{"id":"variation","type":"generative/VariationPicker","props":{
            "url":"https://example.test/hero.png", "options":[]
        }}
    }))
    .expect("valid empty variation picker screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("variation-hero").is_some(), "declared hero remains visible");
    assert!(vcx.debug_bounds("variation-choice-0").is_none(), "empty options add no choice");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
