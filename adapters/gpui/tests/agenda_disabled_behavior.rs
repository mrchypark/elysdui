use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, px, size,
};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "agenda-disabled",
        "root": {
            "id": "agenda",
            "type": "calendar/AgendaView",
            "props": {
                "disabled": disabled,
                "items": [
                    {"label": "Design review", "value": "design"},
                    {"label": "Ship notes", "value": "notes"}
                ]
            }
        }
    }))
    .expect("valid AgendaView fixture")
}

fn location_screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "location-picker-disabled",
        "root": {
            "id": "location",
            "type": "maps/LocationPicker",
            "props": {
                "disabled": disabled,
                "center": {
                    "latitude": 37.5665,
                    "longitude": 126.9780
                }
            }
        }
    }))
    .expect("valid LocationPicker fixture")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx)
                .expect("load AgendaView")
        })
    });
    vcx.run_until_parked();
}

fn load_location(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(location_screen(disabled), window, cx)
                .expect("load LocationPicker")
        })
    });
    vcx.run_until_parked();
}

fn agenda_disabled(vcx: &mut gpui::VisualTestContext) -> Vec<Option<bool>> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("AgendaView accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter_map(|node| {
            let aria = &node["aria"];
            aria["label"]
                .as_str()
                .filter(|label| label.starts_with("Today · "))
                .map(|_| aria["disabled"].as_bool())
        })
        .collect()
}

#[gpui::test]
fn agenda_root_disabled_blocks_selection_and_activation_then_reenables(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, true);
    let row = vcx
        .debug_bounds("list-item-Design review")
        .expect("disabled agenda event remains visible");
    vcx.simulate_click(row.center(), Modifiers::none());
    vcx.simulate_keystrokes("tab down space enter");
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("item-selected-Design review").is_none(),
        "disabled click and keys do not mutate the agenda selection"
    );
    assert!(
        vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) })
            .is_none(),
        "disabled agenda list is not a tab stop"
    );
    let disabled = agenda_disabled(vcx);
    assert!(
        disabled.iter().any(|disabled| *disabled == Some(true)),
        "the advertised agenda list exposes disabled accessibility state: {disabled:?}"
    );
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty(), "disabled agenda emits no action")
    });

    load(&view, vcx, false);
    assert!(
        agenda_disabled(vcx)
            .iter()
            .all(|disabled| *disabled != Some(true)),
        "reenabled agenda clears disabled accessibility state"
    );
    let row = vcx
        .debug_bounds("list-item-Design review")
        .expect("enabled agenda event");
    vcx.simulate_click(row.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("item-selected-Design review").is_some(),
        "enabled click updates local selection"
    );
    vcx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: row.center(),
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    vcx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: row.center(),
        modifiers: Modifiers::none(),
        click_count: 2,
    });
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1, "enabled agenda emits once");
        assert_eq!(view.events()[0].event, "ely:action");
        assert_eq!(view.events()[0].value, json!("design"));
    });
}

#[gpui::test]
fn location_picker_root_disabled_blocks_map_changes_and_copy_then_reenables(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load_location(&view, vcx, true);
    let copy = vcx
        .debug_bounds("copy-action")
        .expect("disabled coordinate copy remains visible");
    vcx.simulate_click(copy.center(), Modifiers::none());
    vcx.simulate_keystrokes("tab right");
    vcx.run_until_parked();
    assert!(
        vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) })
            .is_none(),
        "disabled map and copy controls are not tab stops"
    );
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty(), "disabled LocationPicker emits no change")
    });
    let tree: Value =
        serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
            .expect("valid accessibility JSON");
    for label in ["Zoom in", "Zoom out", "copy"] {
        assert!(
            tree["nodes"].as_object().unwrap().values().any(|node| {
                node["aria"]["label"] == label && node["aria"]["disabled"] == true
            }),
            "disabled {label} exposes disabled accessibility state: {tree}"
        );
    }

    load_location(&view, vcx, false);
    vcx.update(|window, cx| window.focus_next(cx));
    vcx.simulate_keystrokes("right");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1, "enabled map emits one change");
        assert_eq!(view.events()[0].event, "change");
        assert!(
            view.events()[0].value.as_str().is_some_and(|value| value.contains(',')),
            "enabled map emits the coordinate payload"
        );
    });
}
