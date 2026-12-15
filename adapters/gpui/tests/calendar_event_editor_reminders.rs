use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "event-editor-reminders",
        "root": {
            "id": "editor", "type": "calendar/EventEditor",
            "props": {
                "title": "Reminder coverage",
                "start": "2026-10-12T09:00:00Z",
                "end": "2026-10-12T10:00:00Z",
                "reminders": [i64::MIN, -1, 1, 1440, 50000, i64::MAX, 1]
            }
        }
    }))
    .expect("valid EventEditor screen")
}

#[gpui::test]
fn event_editor_renders_signed_and_unbounded_declared_reminders(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(), window, cx).unwrap()
        })
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();

    for selector in [
        "calendar-reminder--9223372036854775808",
        "calendar-reminder--1",
        "calendar-reminder-1",
        "calendar-reminder-1440",
        "calendar-reminder-50000",
        "calendar-reminder-9223372036854775807",
    ] {
        assert!(
            vcx.debug_bounds(selector).is_some(),
            "schema-valid reminder remains visible: {selector}"
        );
    }
}
