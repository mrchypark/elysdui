use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, point, px};
use serde_json::json;

fn screen(kind: &str, props: serde_json::Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "navigation-controls",
        "root": {"id": "root", "type": "layout/Stack", "children": [{
            "id": "palette", "type": kind, "props": props
        }]}
    }))
    .expect("valid navigation control screen")
}

fn trigger_point() -> gpui::Point<gpui::Pixels> {
    point(px(16.), px(16.))
}

fn hidden_props(flag: &str) -> serde_json::Value {
    let mut props = json!({"items": [{"label": "One", "value": "one"}]});
    props
        .as_object_mut()
        .expect("object props")
        .insert(flag.into(), json!(true));
    props
}

#[gpui::test]
fn hide_trigger_and_triggerless_omit_only_the_navigation_trigger(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in [
        "navigation/QuickOpen",
        "navigation/QuickSwitcher",
        "navigation/SearchPalette",
    ] {
        for flag in ["hideTrigger", "triggerless"] {
            let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
            vcx.update(|window, cx| {
                view.update(cx, |view, cx| {
                    view.load_screen(screen(kind, hidden_props(flag)), window, cx)
                        .unwrap()
                })
            });
            vcx.run_until_parked();
            assert!(
                vcx.debug_bounds("palette-card").is_none(),
                "{kind} remains closed without an explicit open state"
            );
            vcx.simulate_click(trigger_point(), Modifiers::none());
            vcx.run_until_parked();
            vcx.read_entity(&view, |view, _| {
                assert!(
                    view.events().is_empty(),
                    "{kind} must omit its trigger for {flag}"
                );
            });
        }
    }
}

#[gpui::test]
fn quick_open_respects_disabled_and_emits_open_close_item_events(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(
                    "navigation/QuickOpen",
                    json!({
                        "disabled": true, "items": [{"label": "main.rs", "value": "src/main.rs"}]
                    }),
                ),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();
    vcx.simulate_click(trigger_point(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().is_empty(),
            "disabled trigger must not emit while closed"
        );
    });

    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(
                    "navigation/QuickOpen",
                    json!({"items": [{"label": "main.rs", "value": "src/main.rs"}]}),
                ),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();
    vcx.simulate_click(trigger_point(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events()
                .iter()
                .any(|event| event.event == "change" && event.value == json!(true)),
            "enabled trigger emits an open event"
        );
    });

    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(
                    "navigation/QuickOpen",
                    json!({
                        "hideTrigger": true,
                        "items": [{"label": "main.rs", "value": "src/main.rs", "recent": true}]
                    }),
                ),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.update(|_, cx| {
        view.update(cx, |view, cx| view.set_value("palette", json!(true), cx));
    });
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("palette-card").is_some(),
        "explicit open state mounts the palette"
    );
    let card = vcx
        .debug_bounds("palette-card")
        .expect("quick-open palette");
    vcx.simulate_click(
        point(card.origin.x + px(20.), card.origin.y + px(120.)),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let events = view.events();
        assert!(
            events
                .iter()
                .any(|event| event.event == "change" && event.value == json!(false)),
            "selection closes the palette; card: {card:?}; events: {events:?}"
        );
        assert!(
            events
                .iter()
                .any(|event| event.event == "ely:action" && event.value == json!("src/main.rs")),
            "selection emits the item value; events: {events:?}"
        );
    });
}
