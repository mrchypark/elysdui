use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "finance-calendar-boundaries",
        "root": {
            "id": "calendar", "type": "finance/EconomicCalendar",
            "props": {"items": [
                {"label": "single letter", "detail": "a"},
                {"label": "accented text", "detail": "é"},
                {"label": "emoji text", "detail": "🌍"},
                {"label": "empty text", "detail": ""}
            ]}
        }
    }))
    .expect("valid EconomicCalendar contract-family screen")
}

#[gpui::test]
fn finance_calendar_contract_family_renders_free_text_region_details(cx: &mut TestAppContext) {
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

    assert!(
        vcx.debug_bounds("cat-screen-root").is_some(),
        "free-text calendar details render instead of panicking"
    );
}
