use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

fn render(cx: &mut TestAppContext, child: serde_json::Value) -> String {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "visual-routing",
        "root": {"id": "root", "type": "basic/stack", "children": [child]}
    }))
    .expect("valid visual routing fixture");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(402.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        serde_json::to_string(
            &view.screen()
                .expect("loaded screen")
                .root
                .children[0]
                .props,
        )
        .expect("serializable fixture props")
    })
}

#[gpui::test]
fn routed_controls_keep_caller_initial_text_and_placeholder(cx: &mut TestAppContext) {
    for (child, required) in [
        (
            json!({
                "id":"resize", "type":"forms/AutoResizeInput",
                "props":{"label":"Caller notes", "rows":4, "placeholder":"Write caller notes", "value":"caller value", "maxWidth":"360px"}
            }),
            "caller value",
        ),
        (
            json!({
                "id":"hotkey", "type":"forms/HotkeyInput",
                "props":{"value":"alpha"}
            }),
            "alpha",
        ),
        (
            json!({
                "id":"memory", "type":"agent/MemoryPanel",
                "props":{"placeholder":"Something to keep"}
            }),
            "Something to keep",
        ),
    ] {
        let tree = render(cx, child);
        assert!(
            tree.contains(required),
            "caller value {required:?} stays exposed: {tree}"
        );
    }
}
