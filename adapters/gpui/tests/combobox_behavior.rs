use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

fn screen(free: bool, disabled: bool, selected: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "combobox-behavior",
        "root": { "id": "root", "type": "layout/Stack", "children": [
            {
                "id": "city", "type": "forms/Combobox",
                "props": {
                    "name": "city", "free": free, "disabled": disabled,
                    "placeholder": "Choose a city",
                    "options": [
                        { "label": "Berlin", "value": "ber", "selected": selected },
                        { "label": "Lisbon", "value": "lis" }
                    ]
                }
            }
        ]}
    }))
    .expect("valid combobox screen")
}

fn screen_with_value(value: &str) -> Screen {
    let mut source = screen(false, false, true);
    source.root.children[0]
        .props
        .insert("value".into(), json!(value));
    source
}

fn readonly_screen() -> Screen {
    let mut source = screen(false, false, true);
    source.root.children[0]
        .props
        .insert("readonly".into(), json!(true));
    source
}

#[gpui::test]
fn combobox_selected_option_and_free_property_control_rendered_text(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(false, false, true), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    let bounds = vcx.debug_bounds("input-root").expect("combobox input");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a secondary-c");
    vcx.run_until_parked();
    assert_eq!(
        vcx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("Berlin")
    );
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("city"), Some(&json!("ber")));
    });

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen_with_value("lis"), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    let bounds = vcx
        .debug_bounds("input-root")
        .expect("value combobox input");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a secondary-c");
    vcx.run_until_parked();
    assert_eq!(
        vcx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("Lisbon")
    );
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("city"), Some(&json!("lis")));
    });

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(true, false, true), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    let bounds = vcx.debug_bounds("input-root").expect("free combobox input");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a x");
    vcx.run_until_parked();
    let bounds = vcx.debug_bounds("input-root").expect("free combobox input");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a secondary-c");
    vcx.run_until_parked();
    assert_eq!(
        vcx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("x")
    );
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("city"), Some(&json!("x")));
    });
}

#[gpui::test]
fn disabled_combobox_does_not_edit_or_emit_changes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(false, true, true), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    let (initial_value, initial_events) = vcx.read_entity(&view, |view, _| {
        (view.value("city").cloned(), view.events().len())
    });

    let bounds = vcx
        .debug_bounds("input-root")
        .expect("disabled combobox input");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.simulate_keystrokes("x enter");
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("city").cloned(), initial_value);
        assert_eq!(view.events().len(), initial_events);
    });
}

#[gpui::test]
fn readonly_combobox_shows_selected_label_and_ignores_edits(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(readonly_screen(), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();

    let (initial_value, initial_events) = vcx.read_entity(&view, |view, _| {
        (view.value("city").cloned(), view.events().len())
    });
    let bounds = vcx
        .debug_bounds("cat-combobox-readonly-city")
        .expect("readonly selected label");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a secondary-c x enter");
    vcx.run_until_parked();

    assert_eq!(
        vcx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("Berlin")
    );
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("city").cloned(), initial_value);
        assert_eq!(view.events().len(), initial_events);
    });
}

#[gpui::test]
fn combobox_aliases_keep_empty_values_and_unmatched_values_stable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in ["forms/Combobox", "forms/Autocomplete", "basic/combobox"] {
        for initial in ["alpha", ""] {
            let mut source = screen(false, false, false);
            let node = &mut source.root.children[0];
            node.node_type = kind.into();
            node.props.insert("value".into(), json!(initial));
            node.props.insert(
                "options".into(),
                json!([
                    {"label": "Empty value choice", "value": ""},
                    {"label": "Other choice", "value": "other"}
                ]),
            );
            let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
            vcx.update(|window, cx| {
                view.update(cx, |view, cx| {
                    view.load_screen(source, window, cx).unwrap();
                })
            });
            for _ in 0..4 {
                vcx.run_until_parked();
                vcx.update(|window, _| window.refresh());
            }
            vcx.run_until_parked();
            vcx.read_entity(&view, |view, _| {
                assert_eq!(view.value("city"), Some(&json!(initial)), "{kind}");
                assert!(
                    view.events().is_empty(),
                    "rendering {kind} must not emit edits"
                );
            });
            if initial.is_empty() {
                let input = vcx
                    .debug_bounds("input-root")
                    .expect("selected empty-value input");
                vcx.simulate_click(input.center(), Modifiers::none());
                vcx.simulate_keystrokes("secondary-a secondary-c");
                vcx.run_until_parked();
                assert_eq!(
                    vcx.read_from_clipboard()
                        .and_then(|item| item.text())
                        .as_deref(),
                    Some("Empty value choice"),
                    "{kind} displays the caller label"
                );
            }
        }
    }
}
