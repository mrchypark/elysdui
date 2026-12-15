use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{TestAppContext, px};
use serde_json::json;

#[gpui::test]
fn block_gutter_stays_separate_from_text_at_touch_widths_and_font_sizes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    for width in [390., 820.] {
        for rem in [16., 16. * 53. / 17.] {
            let (view, vcx) = cx.add_window_view(move |window, _| {
                window.set_rem_size(px(rem));
                CatalogueView::new()
            });
            vcx.simulate_resize(gpui::size(px(width), px(844.)));
            let screen:Screen=serde_json::from_value(json!({"version":"1","id":"block-gutter","root":{"id":"editor","type":"documents/BlockEditor","props":{"blocks":[{"type":"h2","text":"Caller inserted heading"}]}}})).unwrap();
            vcx.update(|window, cx| {
                view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
            });
            vcx.run_until_parked();
            let gutter = vcx.debug_bounds("block-gutter-touch").unwrap();
            let content = vcx.debug_bounds("block-content").unwrap();
            assert!(
                gutter.right() <= content.left(),
                "gutter must not cover text at {width}/{rem}: {gutter:?}, {content:?}"
            );
            assert!(
                content.right() <= px(width),
                "content must remain in viewport"
            );
        }
    }
}
