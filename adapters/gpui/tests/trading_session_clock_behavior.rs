use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

fn clock_screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "trading-session-clock",
        "root": { "id": "clock", "type": "finance/TradingSessionClock", "props": {
            "sessions": [
                { "label": "Sydney", "hours": "23:00–05:00", "state": "closed" },
                { "label": "Frankfurt", "hours": "07:00–15:30", "state": "open" },
                { "label": "São Paulo caller desk", "hours": "whenever local desks overlap", "state": "maintenance window" }
            ]
        }}
    }))
    .expect("valid TradingSessionClock screen")
}

#[gpui::test]
fn trading_session_clock_preserves_caller_strings_and_contains_wrapped_rows_at_maximum_font(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(clock_screen(), window, cx).unwrap();
        })
    });
    vcx.run_until_parked();

    let clock = vcx
        .debug_bounds("trading-session-clock")
        .expect("TradingSessionClock dispatch");
    for selector in [
        "trading-session-row-0",
        "trading-session-row-1",
        "trading-session-row-2",
    ] {
        let row = vcx.debug_bounds(selector).expect("caller session row");
        assert!(
            row.left() >= clock.left() && row.right() <= clock.right(),
            "{selector} stays inside the session list at maximum font: {row:?} in {clock:?}"
        );
    }
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap_or_default());
    for caller_text in [
        "São Paulo caller desk",
        "whenever local desks overlap",
        "maintenance window",
    ] {
        assert!(
            tree.contains(caller_text),
            "accessibility keeps {caller_text:?}"
        );
    }
}
