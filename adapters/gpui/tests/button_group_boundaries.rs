use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

#[gpui::test]
fn button_groups_accept_zero_and_one_buttons_and_render_declared_groups(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "button-group-boundaries",
        "root": { "id": "root", "type": "layout/Stack", "children": [
            { "id": "zero", "type": "buttons/ButtonGroup", "props": { "items": [] } },
            { "id": "one", "type": "buttons/ButtonGroup", "props": {
                "items": [{ "label": "Solo", "value": "solo" }]
            }},
            { "id": "grouped", "type": "buttons/ButtonGroup", "props": {
                "groups": [
                    { "label": "Primary", "items": [
                        { "label": "Run", "value": "run" },
                        { "label": "Disabled", "value": "disabled", "disabled": true }
                    ]},
                    { "label": "Secondary", "items": [
                        { "label": "Archive", "value": "archive" }
                    ]}
                ]
            }}
        ]}
    }))
    .expect("valid button-group screen");

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();

    let disabled = vcx
        .debug_bounds("cat-btn-grouped-1")
        .expect("disabled grouped button");
    vcx.simulate_click(disabled.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    for (selector, expected) in [
        ("cat-btn-one-0", "solo"),
        ("cat-btn-grouped-0", "run"),
        ("cat-btn-grouped-2", "archive"),
    ] {
        let button = vcx.debug_bounds(selector).expect("rendered button");
        vcx.simulate_click(button.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            let event = view.events().last().expect("button click event");
            assert_eq!(event.event, "click");
            assert_eq!(event.value, json!(expected));
        });
    }

    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events()
                .iter()
                .map(|event| event.value.clone())
                .collect::<Vec<_>>(),
            vec![json!("solo"), json!("run"), json!("archive")]
        );
    });
}

#[gpui::test]
fn core_button_sizes_follow_ely_control_heights(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let mut heights = Vec::new();
    for size in ["xs", "sm", "default", "lg"] {
        let screen: Screen = serde_json::from_value(json!({
            "version":"1", "id":"sizes", "root":{
                "id":"save", "type":"button", "props":{"label":"Save","size":size}
            }
        })).unwrap();
        vcx.update(|window, cx| view.update(cx, |view, cx| {
            view.load_screen(screen, window, cx).unwrap();
        }));
        vcx.run_until_parked();
        heights.push(vcx.debug_bounds("cat-btn-save").unwrap().size.height);
    }
    assert_eq!(heights[0], heights[1]);
    assert!(heights[1] < heights[2] && heights[2] < heights[3], "{heights:?}");
}
