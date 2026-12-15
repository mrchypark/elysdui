use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, TestAppContext};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "session-compact-layout",
        "root": {"id": "sessions", "type": "account/SessionList", "props": {
            "actionLabel": "Sign out",
            "othersAction": "sign-out-others",
            "items": [
                {"value": "mac", "current": true, "label": "MacBook Pro", "text": "Ely 4.2", "place": "Lisbon, Portugal", "time": "Active now"},
                {"value": "phone", "label": "iPhone 17", "text": "Ely for iOS", "place": "Lisbon, Portugal", "time": "2 hours ago"}
            ]
        }}
    }))
    .expect("valid session list screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    width: f32,
    rem: f32,
) -> &'a mut gpui::VisualTestContext {
    let (view, vcx) = cx.add_window_view(move |window, _| {
        window.set_rem_size(px(rem));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(width), px(1200.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
    });
    vcx.run_until_parked();
    vcx
}

fn contains(outer: gpui::Bounds<gpui::Pixels>, inner: gpui::Bounds<gpui::Pixels>, name: &str) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{name} must be readable within its session row: {inner:?} in {outer:?}"
    );
}

#[gpui::test]
fn session_list_stacks_all_supplied_details_and_actions_on_a_maximum_font_phone(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem) in [(402., 16. * 53. / 17.), (820., 16.)] {
        let vcx = load(cx, width, rem);
        let mac = vcx.debug_bounds("session-mac").expect("current session row");
        let phone = vcx.debug_bounds("session-phone").expect("other session row");
        for selector in [
            "session-mac-device",
            "session-mac-client",
            "session-mac-place",
            "session-mac-seen",
        ] {
            contains(mac, vcx.debug_bounds(selector).expect(selector), selector);
        }
        for selector in [
            "session-phone-device",
            "session-phone-client",
            "session-phone-place",
            "session-phone-seen",
            "session-phone-action",
        ] {
            contains(phone, vcx.debug_bounds(selector).expect(selector), selector);
        }
        let others = vcx
            .debug_bounds("session-others-action")
            .expect("other sessions action");
        assert!(
            others.left() >= px(0.) && others.right() <= px(width),
            "bulk sign-out action must fit at {width}px / {rem}px-rem: {others:?}"
        );
    }
}
