use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

#[gpui::test]
fn probe_login_a11y(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(402.), px(874.)));
    let screen: Screen = serde_json::from_value(json!({"version":"1","id":"probe","root":{
        "id":"settings-input","type":"account/LoginForm","props":{}
    }})).unwrap();
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap_or_default());
    println!("TREE {}", tree);
}
