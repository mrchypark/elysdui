use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::{Value, json};

fn screen(value: Value) -> Screen {
    serde_json::from_value(value).expect("valid screen")
}

fn range_slider_screen(disabled: bool) -> Screen {
    screen(json!({
        "version": "1", "id": "range-slider-behavior",
        "root": { "id": "root", "type": "layout/Stack", "children": [{
            "id": "range", "type": "forms/RangeSlider",
            "props": {
                "name": "range", "min": "0", "max": 100,
                "step": "25", "value": "25", "end": "75", "disabled": disabled
            }
        }]}
    }))
}

fn multi_select_screen(
    disabled: bool,
    value: Option<&str>,
    members_selected: bool,
    guests_selected: bool,
) -> Screen {
    let mut source = screen(json!({
        "version": "1", "id": "multi-select-behavior",
        "root": { "id": "root", "type": "layout/Stack", "children": [{
            "id": "audiences", "type": "forms/MultiSelect",
            "props": {
                "name": "audiences", "disabled": disabled,
                "options": [
                    { "label": "Members", "value": "members", "selected": members_selected },
                    { "label": "Guests", "value": "guests", "selected": guests_selected }
                ]
            }
        }]}
    }));
    if let Some(value) = value {
        source.root.children[0]
            .props
            .insert("value".into(), json!(value));
    }
    source
}

#[gpui::test]
fn select_choice_updates_state_and_emits_its_selected_value(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let source = screen(json!({
        "version": "1", "id": "select-behavior",
        "root": { "id": "root", "type": "layout/Stack", "children": [{
            "id": "plan", "type": "forms/Select",
            "props": {
                "name": "plan", "label": "Plan", "value": "starter",
                "options": [
                    { "label": "Starter", "value": "starter" },
                    { "label": "Pro", "value": "pro" }
                ]
            }
        }]}
    }));

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let trigger = vcx.debug_bounds("field-root").expect("select trigger");
    vcx.simulate_click(trigger.center(), Modifiers::none());
    vcx.run_until_parked();
    let choice = vcx
        .debug_bounds("option-row-option-1")
        .expect("second select option");
    vcx.simulate_click(choice.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("plan"), Some(&json!("pro")));
        let changes: Vec<_> = view
            .events()
            .iter()
            .filter(|event| event.node_id == "plan" && event.event == "change")
            .collect();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].component_type, "forms/Select");
        assert_eq!(changes[0].value, json!("pro"));
    });
}

#[gpui::test]
fn slider_track_click_updates_state_and_emits_the_stepped_maximum(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let source = screen(json!({
        "version": "1", "id": "slider-behavior",
        "root": { "id": "root", "type": "layout/Stack", "children": [{
            "id": "volume", "type": "forms/Slider",
            "props": {
                "name": "volume", "min": "10", "max": 30,
                "step": "5", "value": "10"
            }
        }]}
    }));

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let track = vcx.debug_bounds("slider-track").expect("slider track");
    let maximum = gpui::point(track.right() - gpui::px(1.0), track.center().y);
    vcx.simulate_click(maximum, Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("volume"), Some(&json!(30.0)));
        let changes: Vec<_> = view
            .events()
            .iter()
            .filter(|event| event.node_id == "volume" && event.event == "change")
            .collect();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].component_type, "forms/Slider");
        assert_eq!(changes[0].value, json!(30.0));
    });
}

#[gpui::test]
fn range_slider_updates_the_nearest_thumb_and_disabled_instance_stays_inert(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(range_slider_screen(false), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    let track = vcx
        .debug_bounds("slider-track")
        .expect("range slider track");
    vcx.simulate_click(
        gpui::point(track.right() - gpui::px(1.0), track.center().y),
        Modifiers::none(),
    );
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("range"), Some(&json!([25.0, 100.0])));
        let changes: Vec<_> = view
            .events()
            .iter()
            .filter(|event| event.node_id == "range" && event.event == "change")
            .collect();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].component_type, "forms/RangeSlider");
        assert_eq!(changes[0].value, json!([25.0, 100.0]));
    });

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(range_slider_screen(true), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    let disabled_track = vcx
        .debug_bounds("slider-track")
        .expect("disabled range slider track");
    vcx.simulate_click(
        gpui::point(
            disabled_track.right() - gpui::px(1.0),
            disabled_track.center().y,
        ),
        Modifiers::none(),
    );
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("range"), Some(&json!("25")));
        assert!(view.events().is_empty());
    });
}

#[gpui::test]
fn multi_select_retains_choices_and_disabled_instance_stays_closed(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(multi_select_screen(false, None, true, false), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("multi-chip-0").is_some());
    assert!(vcx.debug_bounds("multi-chip-1").is_none());
    let enabled = vcx
        .debug_bounds("multi-select-root")
        .expect("enabled multi-select");
    vcx.simulate_click(enabled.center(), Modifiers::none());
    vcx.run_until_parked();
    let guest = vcx
        .debug_bounds("option-row-option-1")
        .expect("second multi-select option");
    vcx.simulate_click(guest.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("audiences"), Some(&json!(["members", "guests"])));
        let changes: Vec<_> = view
            .events()
            .iter()
            .filter(|event| event.node_id == "audiences" && event.event == "change")
            .collect();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].component_type, "forms/MultiSelect");
        assert_eq!(changes[0].value, json!(["members", "guests"]));
    });
    assert!(vcx.debug_bounds("multi-chip-0").is_some());
    assert!(vcx.debug_bounds("multi-chip-1").is_some());

    if vcx.debug_bounds("option-list").is_none() {
        let enabled = vcx
            .debug_bounds("multi-select-root")
            .expect("multi-select reopens after selection");
        vcx.simulate_click(enabled.center(), Modifiers::none());
        vcx.run_until_parked();
    }
    let guest = vcx
        .debug_bounds("option-row-option-1")
        .expect("selected guest option");
    vcx.simulate_click(guest.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("audiences"), Some(&json!(["members"])));
        assert_eq!(
            view.events()
                .iter()
                .filter(|event| event.node_id == "audiences" && event.event == "change")
                .last()
                .expect("second multi-select change")
                .value,
            json!(["members"])
        );
    });
    assert!(vcx.debug_bounds("multi-chip-0").is_some());
    assert!(vcx.debug_bounds("multi-chip-1").is_none());

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                multi_select_screen(false, Some("guests"), true, false),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("multi-chip-0").is_none());
    assert!(vcx.debug_bounds("multi-chip-1").is_some());

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(multi_select_screen(true, None, true, true), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    let disabled = vcx
        .debug_bounds("multi-select-root")
        .expect("disabled multi-select");
    vcx.simulate_click(disabled.center(), Modifiers::none());
    vcx.run_until_parked();

    assert!(vcx.debug_bounds("option-list").is_none());
    assert!(vcx.debug_bounds("multi-chip-0").is_some());
    assert!(vcx.debug_bounds("multi-chip-1").is_some());
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("audiences"), Some(&json!(["members", "guests"])));
        assert!(view.events().is_empty());
    });
}
