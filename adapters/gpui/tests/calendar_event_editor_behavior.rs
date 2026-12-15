use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, ScrollDelta,
    ScrollEvent, ScrollSource, StatefulInteractiveElement, Styled, TouchPhase, VisualTestContext,
    Window, point,
};
use serde_json::json;

fn screen(props: serde_json::Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "event-editor-behavior",
        "root": {"id": "editor", "type": "calendar/EventEditor", "props": props}
    }))
    .expect("valid EventEditor screen")
}

struct CalendarHost(Entity<CatalogueView>);
impl Render for CalendarHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
            .id("calendar-test-scroll")
            .debug_selector(|| "calendar-test-scroll".into())
            .size_full()
            .overflow_y_scroll()
            .child(self.0.clone())
    }
}
fn open_editor(
    cx: &mut TestAppContext,
    props: serde_json::Value,
) -> (Entity<CatalogueView>, &mut VisualTestContext) {
    let view = cx.update(|cx| cx.new(|_| CatalogueView::new()));
    let (_, vcx) = cx.add_window_view({
        let view = view.clone();
        move |_, _| CalendarHost(view)
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        assert_eq!(window.viewport_size(), size(px(390.), px(844.)));
        view.update(cx, |view, cx| {
            view.load_screen(screen(props), window, cx).unwrap()
        });
    });
    settle(vcx);
    (view, vcx)
}
fn settle(vcx: &mut VisualTestContext) {
    for _ in 0..4 {
        vcx.run_until_parked();
        vcx.update(|window, _| window.refresh());
    }
    vcx.run_until_parked();
}
fn reveal(vcx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    for _ in 0..24 {
        let viewport = vcx
            .debug_bounds("calendar-test-scroll")
            .expect("scroll viewport");
        let field = vcx.debug_bounds(selector).expect("declared control");
        if viewport.contains(&field.center()) {
            return field;
        }
        let delta = if field.center().y < viewport.top() {
            240.
        } else {
            -240.
        };
        vcx.simulate_event(ScrollEvent {
            source: ScrollSource::Pointer,
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
        });
        settle(vcx);
    }
    panic!("{selector} must be reachable through the viewport");
}

#[gpui::test]
fn event_editor_accepts_every_declared_initial_property(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let props = json!({
        "allDay": true, "disabled": true, "end": "2026-10-14", "frequency": "Weekly",
        "hue": 3, "interval": "2", "location": "Room 4", "notes": "Bring plans",
        "reminders": [10, 1440], "repeatCount": "3", "repeatUntil": "2026-12-31",
        "showCancel": true, "showDelete": true, "start": "2026-10-13", "timezone": "Asia/Seoul",
        "title": "Design review", "weekdays": [
            {"value": 0, "label": "Mon", "selected": true},
            {"value": 3, "label": "Thu", "selected": true}
        ]
    });
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(props), window, cx).unwrap()
        })
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();

    for selector in [
        "event-editor",
        "editor-actions",
        "recurrence",
        "calendar-reminder-10",
        "calendar-reminder-1440",
    ] {
        assert!(
            vcx.debug_bounds(selector).is_some(),
            "declared property renders: {selector}"
        );
    }
}

#[gpui::test]
fn event_editor_keeps_an_invalid_timed_range_visible_for_native_validation(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| init_for_tests(cx));
    let props = json!({
        "title": "Invalid range", "start": "2026-10-12T10:00", "end": "2026-10-12T09:00",
        "timezone": "UTC"
    });
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(props), window, cx).unwrap()
        })
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    assert!(
        vcx.debug_bounds("editor-fault").is_some(),
        "invalid range blocks Save instead of being normalized"
    );
}

#[gpui::test]
fn event_editor_blocks_save_for_missing_or_invalid_dates(cx: &mut TestAppContext) {
    cx.update(|cx| init_for_tests(cx));
    for props in [
        json!({"title": "Missing start", "end": "2026-10-12T10:00", "timezone": "UTC"}),
        json!({"title": "Missing end", "start": "2026-10-12T09:00", "timezone": "UTC"}),
        json!({"title": "Invalid date", "start": "not-a-date", "end": "2026-10-12T10:00", "timezone": "UTC"}),
        json!({"title": "All day missing", "allDay": true, "start": "2026-10-12", "timezone": "UTC"}),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen(props), window, cx).unwrap()
            })
        });
        vcx.simulate_resize(size(px(390.), px(844.)));
        vcx.run_until_parked();
        vcx.update(|window, _| window.refresh());
        assert!(
            vcx.debug_bounds("editor-fault").is_some(),
            "missing or invalid date blocks Save"
        );
    }
}

#[gpui::test]
fn event_editor_accepts_east_and_west_timezones_without_extreme_dates(cx: &mut TestAppContext) {
    cx.update(|cx| init_for_tests(cx));
    for timezone in ["Asia/Seoul", "Pacific/Pago_Pago"] {
        let props = json!({"title": "Zoned", "start": "2026-10-12T09:00", "end": "2026-10-12T10:00", "timezone": timezone});
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen(props), window, cx).unwrap()
            })
        });
        vcx.simulate_resize(size(px(390.), px(844.)));
        vcx.run_until_parked();
        vcx.update(|window, _| window.refresh());
        assert!(
            vcx.debug_bounds("event-editor").is_some(),
            "ordinary zoned editor renders: {timezone}"
        );
        assert!(
            vcx.debug_bounds("editor-fault").is_none(),
            "ordinary zoned editor remains valid: {timezone}"
        );
    }
}

#[gpui::test]
fn event_editor_saves_ordered_raw_text_edits(cx: &mut TestAppContext) {
    cx.update(|cx| init_for_tests(cx));
    let props = json!({
        "title": "", "location": "", "start": "2026-10-12T09:00", "end": "2026-10-12T10:00",
        "timezone": "UTC"
    });
    let (view, vcx) = open_editor(cx, props);
    let title = reveal(vcx, "event-editor-title-input");
    vcx.simulate_click(
        point(title.left() + px(12.), title.center().y),
        Modifiers::none(),
    );
    vcx.simulate_input("  First title  ");
    vcx.run_until_parked();
    let location = reveal(vcx, "event-editor-location-input");
    vcx.simulate_click(
        point(location.left() + px(12.), location.center().y),
        Modifiers::none(),
    );
    vcx.simulate_input("  Second room  ");
    vcx.run_until_parked();
    let actions = reveal(vcx, "editor-actions");
    vcx.simulate_click(
        gpui::point(actions.right() - px(8.), actions.center().y),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view
            .events()
            .iter()
            .find(|event| event.event == "ely:action" && event.value["action"] == "save-event")
            .expect("save event");
        assert_eq!(event.value["formData"]["title"], "  First title  ");
        assert_eq!(event.value["formData"]["location"], "  Second room  ");
    });
}

#[gpui::test]
fn event_editor_large_font_date_fields_fit_a_phone_width(cx: &mut TestAppContext) {
    cx.update(|cx| init_for_tests(cx));
    let props = json!({"title": "Large type", "start": "2026-10-12T09:00", "end": "2026-10-12T10:00", "timezone": "UTC"});
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(props), window, cx).unwrap()
        })
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.run_until_parked();
    let parent = vcx.debug_bounds("event-editor").expect("event editor");
    for selector in ["event-editor-starts", "event-editor-ends"] {
        let field = vcx.debug_bounds(selector).expect("date wrapper");
        assert!(
            field.left() >= parent.left() && field.right() <= parent.right(),
            "{selector} stays within the editor width"
        );
    }
}

#[gpui::test]
fn event_editor_phone_dates_wrap_to_full_width_before_truncating_times(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16.));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| {
        view.load_screen(screen(json!({"title":"Review", "start":"2026-10-13T11:00", "end":"2026-10-13T12:00", "timezone":"UTC"})), window, cx).unwrap()
    }));
    vcx.run_until_parked();
    let parent = vcx.debug_bounds("event-editor").expect("editor");
    let starts = vcx
        .debug_bounds("event-editor-starts")
        .expect("start field");
    let ends = vcx.debug_bounds("event-editor-ends").expect("end field");
    assert!(
        starts.bottom() <= ends.top(),
        "phone date fields stack so their times remain visible"
    );
    assert!(starts.size.width >= parent.size.width - px(1.));
    assert!(ends.size.width >= parent.size.width - px(1.));
}

#[gpui::test]
fn event_editor_cancel_and_delete_preserve_the_current_raw_draft(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = open_editor(
        cx,
        json!({
            "title":"Initial", "location":"Initial room", "start":"2026-10-12T09:00",
            "end":"2026-10-12T10:00", "timezone":"UTC", "showCancel":true, "showDelete":true,
            "frequency":"Weekly", "interval":"2", "repeatCount":"3", "reminders":[-1,1,1440],
            "weekdays":[{"value":0,"label":"Mon","selected":true},{"value":3,"label":"Thu","selected":true}]
        }),
    );
    for (selector, text) in [
        ("event-editor-title-input", "  Changed title  "),
        ("event-editor-location-input", "  Changed room  "),
    ] {
        let field = reveal(vcx, selector);
        vcx.simulate_click(
            point(field.left() + px(12.), field.center().y),
            Modifiers::none(),
        );
        vcx.simulate_keystrokes("secondary-a");
        vcx.simulate_input(text);
        settle(vcx);
    }
    for (selector, action) in [
        ("event-editor-cancel", "cancel-event"),
        ("event-editor-delete", "delete-event"),
    ] {
        let button = reveal(vcx, selector);
        vcx.simulate_click(button.center(), Modifiers::none());
        settle(vcx);
        vcx.read_entity(&view, |view, _| {
            let event = view
                .events()
                .iter()
                .rev()
                .find(|event| event.event == "ely:action" && event.value["action"] == action)
                .expect("declared action");
            assert_eq!(event.value["formData"]["title"], "  Changed title  ");
            assert_eq!(event.value["formData"]["location"], "  Changed room  ");
            assert_eq!(event.value["formData"]["weekday"], json!(["0", "3"]));
            assert_eq!(
                event.value["formData"]["reminders"],
                json!(["-1", "1", "1440"])
            );
            assert_eq!(event.value["formData"]["interval"], "2");
        });
    }
}

#[gpui::test]
fn event_editor_disabled_fields_and_actions_are_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = open_editor(
        cx,
        json!({
            "title":"Locked", "location":"Locked room", "start":"2026-10-12T09:00",
            "end":"2026-10-12T10:00", "timezone":"UTC", "showCancel":true, "showDelete":true,
            "disabled":true, "frequency":"Weekly", "interval":"2", "reminders":[1,1440]
        }),
    );
    for selector in ["event-editor-title-input", "event-editor-location-input"] {
        let field = reveal(vcx, selector);
        vcx.simulate_click(
            point(field.left() + px(12.), field.center().y),
            Modifiers::none(),
        );
        vcx.simulate_input("x");
        settle(vcx);
    }
    for selector in [
        "event-editor-save",
        "event-editor-cancel",
        "event-editor-delete",
    ] {
        let button = reveal(vcx, selector);
        vcx.simulate_click(button.center(), Modifiers::none());
        settle(vcx);
    }
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().is_empty(),
            "disabled editor must not emit changes or actions: {:?}",
            view.events()
        )
    });
}
