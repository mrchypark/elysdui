use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn load<'a>(
    cx: &'a mut TestAppContext,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "tool-palette-disabled",
        "root": {"id": "palette", "type": "canvas/ToolPalette", "props": {
            "tool": "brush", "tools": [
                {"label":"Select", "value":"select"},
                {"label":"Brush", "value":"brush"}
            ], "disabled": true
        }}
    }))
    .expect("valid disabled ToolPalette screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn disabled_tool_palette_is_inert_and_marks_each_tool_disabled(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx);
    let select = vcx.debug_bounds("toggle Select").expect("Select toggle");
    vcx.simulate_click(select.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    let tree: Value = serde_json::from_str(
        &vcx.update(|window, _| {
            window
                .debug_a11y_tree_json()
                .expect("run with GPUI_A11Y_ACTIVE=1")
        }),
    )
    .expect("valid accessibility tree");
    let mut disabled: Vec<_> = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["label"] == "Select" || aria["label"] == "Brush")
        .map(|aria| aria["disabled"].as_bool())
        .collect();
    disabled.sort();
    assert_eq!(disabled, vec![Some(true), Some(true)]);
}
