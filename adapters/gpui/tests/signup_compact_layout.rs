use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

#[gpui::test]
fn signup_password_rules_keep_the_complete_text_inside_the_phone(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    for rem in [16., 16. * 53. / 17.] {
        let screen: Screen = serde_json::from_value(json!({
            "version":"1", "id":"signup-layout", "root": {
                "id":"signup", "type":"account/SignupForm", "props":{}
            }
        })).unwrap();
        let (view, vcx) = cx.add_window_view(|window, _| {
            window.set_rem_size(px(rem)); CatalogueView::new()
        });
        vcx.simulate_resize(size(px(327.), px(1180.)));
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
        vcx.run_until_parked();
        let rule = vcx.debug_bounds("signup-rule-At least 8 characters").unwrap();
        assert!(rule.left() >= px(0.) && rule.right() <= px(327.), "password requirement stays in the available column: {rule:?}");
        if rem > 40. { assert!(rule.size.height > px(60.), "the complete rule wraps at maximum font size: {rule:?}"); }
    }
}
