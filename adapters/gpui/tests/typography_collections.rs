use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext};
use serde_json::json;

fn load<'a>(
    node_type: &str,
    props: serde_json::Value,
    cx: &'a mut TestAppContext,
) -> &'a mut gpui::VisualTestContext {
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "typography-collections",
        "root": { "id": "root", "type": "layout/Stack", "children": [{
            "id": "formats", "type": node_type, "props": props
        }]}
    }))
    .expect("valid typography collection screen");
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    vcx
}

#[gpui::test]
fn declared_format_collections_render_every_labelled_run(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let mut vcx = load("typography/CurrencyText", json!({
        "formats": [
            {"label":"USD", "currency":"USD", "value":"1234.5"},
            {"label":"EUR", "currency":"EUR", "value":"-42"}
        ]
    }), cx);
    for selector in ["typography-format-run-formats-0", "typography-format-run-formats-1"] {
        assert!(vcx.debug_bounds(selector).is_some(), "missing caller format run: {selector}");
    }
}

#[gpui::test]
fn scalar_formatters_remain_available_without_formats(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let mut vcx = load("typography/PercentText", json!({"value":"0.742"}), cx);
    assert!(vcx.debug_bounds("typography-format-run-formats-0").is_none());
}

#[gpui::test]
fn caller_typography_collections_keep_declared_content(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    {
        let mut vcx = load("typography/Emoji", json!({"emojis":[
            {"value":"✨","text":"sparkles","alt":"Sparkles"},
            {"value":"🌿","text":"herb","alt":"Herb"}
        ]}), cx);
        assert!(vcx.debug_bounds("typography-emoji-formats-0-sparkles").is_some());
        assert!(vcx.debug_bounds("typography-emoji-formats-1-herb").is_some());
    }
    {
        let mut vcx = load("typography/Kbd", json!({"keycaps":[
            {"keys":["Ctrl","S"],"label":"save-key"},
            {"keys":["<caller value>","⌘","Ctrl+K"],"label":"arbitrary-caps"}
        ]}), cx);
        assert!(vcx.debug_bounds("typography-kbd-formats-0-save-key").is_some());
        assert!(vcx.debug_bounds("typography-kbd-formats-1-arbitrary-caps").is_some());
    }
    {
        let mut vcx = load("typography/GradientText", json!({"gradients":[
            {"value":"Quiet type","label":"muted ink","tone":"muted"},
            {"value":"Focus type","label":"focus ink","tone":"focus"}
        ]}), cx);
        assert!(vcx.debug_bounds("typography-gradient-formats-0-muted ink").is_some());
        assert!(vcx.debug_bounds("typography-gradient-formats-1-focus ink").is_some());
    }
}
