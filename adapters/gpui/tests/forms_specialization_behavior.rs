use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen, runtime};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    id: &str,
    child: serde_json::Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":id,
        "root":{"id":"root","type":"layout/Stack","children":[child]}
    }))
    .expect("valid specialization screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn clearable_input_alias_clears_the_model_and_is_inert_when_disabled_or_readonly(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let node = |disabled, readonly| {
        json!({
            "id":"query", "type":"forms/ClearableInput",
            "props":{"name":"query", "label":"Query", "value":"seed", "disabled":disabled, "readonly":readonly}
        })
    };
    let (view, vcx) = load(cx, "clearable-enabled", node(false, false));
    let input = vcx.debug_bounds("input-root").expect("clearable input");
    vcx.simulate_click(
        gpui::point(input.right() - px(24.), input.center().y),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("query"), Some(&json!("")));
        let changes: Vec<_> = view
            .events()
            .iter()
            .filter(|event| event.node_id == "query")
            .collect();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].component_type, "forms/ClearableInput");
        assert_eq!(changes[0].value, json!(""));
    });

    for (id, disabled, readonly) in [
        ("clearable-disabled", true, false),
        ("clearable-readonly", false, true),
    ] {
        let (view, vcx) = load(cx, id, node(disabled, readonly));
        if let Some(input) = vcx.debug_bounds("input-root") {
            vcx.simulate_click(
                gpui::point(input.right() - px(24.), input.center().y),
                Modifiers::none(),
            );
            vcx.run_until_parked();
        }
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.value("query"), Some(&json!("seed")), "{id}");
            assert!(view.events().is_empty(), "{id}");
        });
    }
}

#[gpui::test]
fn autocomplete_alias_forces_free_values_without_losing_option_labels(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let node = json!({
        "id":"city", "type":"forms/Autocomplete",
        "props":{"name":"city", "value":"ber", "options":[
            {"label":"Berlin", "value":"ber"}, {"label":"Lisbon", "value":"lis"}
        ]}
    });
    let (view, vcx) = load(cx, "autocomplete", node);
    let input = vcx.debug_bounds("input-root").expect("autocomplete input");
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a secondary-c");
    vcx.run_until_parked();
    assert_eq!(
        vcx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("Berlin"),
        "the selected raw value must retain its option label"
    );
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("oslo");
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("city"), Some(&json!("oslo")));
        let changes: Vec<_> = view
            .events()
            .iter()
            .filter(|event| event.node_id == "city")
            .collect();
        assert_eq!(
            changes.last().expect("free change").component_type,
            "forms/Autocomplete"
        );
        assert_eq!(changes.last().expect("free change").value, json!("oslo"));
    });
}

#[gpui::test]
fn vertical_slider_alias_uses_tall_bottom_to_top_pointer_and_keyboard_behavior(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let node = json!({
        "id":"volume", "type":"forms/VerticalSlider",
        "props":{"name":"volume", "value":"0", "min":"0", "max":100, "step":"25"}
    });
    let (view, vcx) = load(cx, "vertical-slider", node);
    let track = vcx
        .debug_bounds("slider-track")
        .expect("vertical slider track");
    assert!(
        track.size.height > track.size.width * 2.,
        "vertical track must be tall"
    );
    vcx.simulate_click(
        gpui::point(track.center().x, track.top() + px(1.)),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    vcx.simulate_keystrokes("down");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("volume"), Some(&json!(75.0)));
        let changes: Vec<_> = view
            .events()
            .iter()
            .filter(|event| event.node_id == "volume")
            .collect();
        assert_eq!(
            changes.last().expect("vertical changes").component_type,
            "forms/VerticalSlider"
        );
    });
}

#[gpui::test]
fn date_range_keeps_raw_partial_values_and_submits_go_named_controls(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let node = json!({
        "id":"trip", "type":"forms/DateRangePicker",
        "props":{"name":"trip", "label":"Trip", "value":"not-a-date", "end":"2026-07-01"}
    });
    let (view, vcx) = load(cx, "date-range", node);
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("trip"), Some(&json!("not-a-date")));
        assert_eq!(view.values().get("trip:end"), Some(&json!("2026-07-01")));
        assert_eq!(
            runtime::successful_controls(&view.screen().expect("screen").root, view.values()),
            std::collections::BTreeMap::from([
                ("trip".into(), vec![json!("not-a-date")]),
                ("trip_end".into(), vec![json!("2026-07-01")]),
            ])
        );
    });
    vcx.update(|_, cx| view.update(cx, |view, cx| view.submit("root", cx)));
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.validation_error()
                .expect("invalid start")
                .contains("Trip")
        );
        assert!(view.events().is_empty());
    });

    vcx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.set_value("trip", json!("2026-07-10"), cx);
            view.set_value("trip:end", json!("2026-07-09"), cx);
            view.submit("root", cx);
        })
    });
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.validation_error(),
            Some("End must not be before start.")
        );
        assert_eq!(view.value("trip"), Some(&json!("2026-07-10")));
        assert_eq!(view.values().get("trip:end"), Some(&json!("2026-07-09")));
    });

    vcx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.set_value("trip:end", json!("2026-07-12"), cx);
            view.submit("root", cx);
        })
    });
    vcx.read_entity(&view, |view, _| {
        assert!(view.validation_error().is_none());
        assert_eq!(view.events().last().expect("submit").event, "submit");
    });
}

#[gpui::test]
fn date_range_missing_and_disabled_controls_do_not_fabricate_or_submit_values(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for (id, disabled) in [("date-range-missing", false), ("date-range-disabled", true)] {
        let node = json!({
            "id":"trip", "type":"forms/DateRangePicker",
            "props":{"name":"trip", "disabled":disabled, "min":"2026-07-01"}
        });
        let (view, vcx) = load(cx, id, node);
        vcx.read_entity(&view, |view, _| {
            assert!(view.value("trip").is_none(), "{id}");
            assert!(view.values().get("trip:end").is_none(), "{id}");
            let fields =
                runtime::successful_controls(&view.screen().expect("screen").root, view.values());
            if disabled {
                assert!(fields.is_empty(), "{id}");
            } else {
                assert_eq!(fields["trip"], vec![json!("")], "{id}");
                assert_eq!(fields["trip_end"], vec![json!("")], "{id}");
            }
        });
    }
}

#[gpui::test]
fn date_range_rejects_null_and_string_max_outside_the_declared_contract(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    for props in [
        json!({"value":null}),
        json!({"end":null}),
        json!({"max":"2026-07-31"}),
    ] {
        let source: Screen = serde_json::from_value(json!({"version":"1","id":"invalid-range", "root":{"id":"trip","type":"forms/DateRangePicker","props":props}})).unwrap();
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                assert!(
                    view.load_screen(source, window, cx).is_err(),
                    "invalid typed values must not be silently coerced"
                )
            })
        });
    }
}

#[gpui::test]
fn enter_respects_the_first_submit_button(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for disabled in [true, false] {
        let (view, vcx) = load(
            cx,
            "enter",
            json!({
                "id":"form","type":"form","children":[
                    {"id":"query","type":"input","props":{"name":"query","label":"Query"}},
                    {"id":"send","type":"button","props":{"type":"submit","label":"Send","disabled":disabled}},
                    {"id":"second","type":"button","props":{"type":"submit","label":"Other"}}
                ]
            }),
        );
        let input = vcx.debug_bounds("input-root").unwrap();
        vcx.simulate_click(input.center(), Modifiers::none());
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert_eq!(
                view.events().iter().filter(|e| e.event == "submit").count(),
                usize::from(!disabled)
            );
        });
    }
}

#[gpui::test]
fn submit_event_omits_disabled_drafts_without_erasing_them(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "draft-screen",
        json!({
            "id":"form","type":"form","children":[
                {"id":"draft","type":"input","props":{"name":"draft","label":"Draft","value":"private","disabled":true}},
                {"id":"keep","type":"input","props":{"name":"keep","label":"Keep","value":"public","readonly":true}}
            ]
        }),
    );
    vcx.update(|_, cx| view.update(cx, |view, cx| view.submit("form", cx)));
    vcx.read_entity(&view, |view, _| {
        let event = view.events().iter().find(|e| e.event == "submit").unwrap();
        assert!(event.value.get("draft").is_none());
        assert_eq!(event.value["keep"], "public");
        assert_eq!(view.value("draft"), Some(&json!("private")));
    });
}

#[gpui::test]
fn disabled_group_prevents_text_edits_and_enter(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "disabled-group",
        json!({
            "id":"form","type":"form","children":[
                {"id":"group","type":"layout/Card","props":{"disabled":true},"children":[
                    {"id":"query","type":"input","props":{"name":"query","label":"Query","value":"seed"}}
                ]},
                {"id":"send","type":"button","props":{"type":"submit","label":"Send"}}
            ]
        }),
    );
    let input = vcx.debug_bounds("input-root").unwrap();
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_keystrokes("a enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("query"), Some(&json!("seed")));
        assert!(!view.events().iter().any(|e| e.event == "submit"));
    });
}
