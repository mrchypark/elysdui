use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px};
use serde_json::json;

#[gpui::test]
fn button_group_keeps_the_ninth_caller_item_at_phone_width(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "caller-array",
        "root": {
            "id": "actions",
            "type": "buttons/ButtonGroup",
            "props": {
                "items": (0..9).map(|index| json!({"label": format!("Action {index}"), "value": format!("raw-{index}")})).collect::<Vec<_>>()
            }
        }
    }))
    .expect("valid screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(px(390.), px(844.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("cat-btn-actions-8").is_some(), "the ninth raw caller item must be reachable");
}
