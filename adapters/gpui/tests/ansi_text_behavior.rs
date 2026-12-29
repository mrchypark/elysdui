use std::{fs, io::Read, path::PathBuf};

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use flate2::read::GzDecoder;
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::{Value, json};

fn load<'a>(
    cx: &'a mut TestAppContext,
    props: serde_json::Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"ansi-text",
        "root":{"id":"ansi","type":"terminal/AnsiText","props":props}
    }))
    .expect("valid ANSI screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn ansi_text_renders_caller_spans_and_preserves_empty_span_fallback(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    {
        let (_, vcx) = load(
            cx,
            json!({"ansiSpans":[
                {"tone":"red","text":"FAIL "},
                {"tone":"green","text":"PASS "},
                {"tone":"dim","text":"caller output"},
                {"tone":"pass","text":"ok"},
                {"tone":"inverse","text":"swap"},
                {"tone":"underline","text":"under"},
                {"tone":"struck","text":"strike"},
                {"tone":"red","color":"#123456","text":"custom"}
            ]}),
        );
        let spans = vcx
            .debug_bounds("terminal-ansi-text")
            .expect("caller ANSI spans render a native terminal line");
        assert!(spans.size.width > px(0.));
        assert!(spans.size.height > px(0.));
        let tree = vcx.update(|window, _| {
            window
                .debug_a11y_tree_json()
                .expect("run with GPUI_A11Y_ACTIVE=1")
        });
        assert!(
            tree.contains("FAIL PASS caller outputokswapunderstrikecustom"),
            "native parsed text must preserve all caller spans in order: {tree}"
        );
    }

    let (_, empty_vcx) = load(cx, json!({"ansiSpans":[],"output":"fallback output"}));
    assert!(
        empty_vcx.debug_bounds("terminal-ansi-text").is_some(),
        "an empty caller span list keeps the Go template output fallback"
    );
    let tree = empty_vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("run with GPUI_A11Y_ACTIVE=1")
    });
    assert!(
        tree.contains("fallback output"),
        "the declared output fallback must be rendered: {tree}"
    );
}

#[gpui::test]
fn ansi_text_ignores_non_ascii_seven_byte_span_color(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (_, vcx) = load(
        cx,
        json!({"ansiSpans":[{"tone":"red","color":"#€abc","text":"safe output"}]}),
    );
    assert!(
        vcx.debug_bounds("terminal-ansi-text").is_some(),
        "a non-ASCII color must not prevent ANSI text from rendering"
    );
}

#[gpui::test]
fn ansi_text_fixture_pair_has_distinct_accessibility_scopes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let fixture_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("gohtmx")
        .join("testdata")
        .join("catalogue_fixtures.json.gz");
    let fixture_bytes = fs::read(fixture_path).expect("read catalogue fixtures");
    let mut decoder = GzDecoder::new(&fixture_bytes[..]);
    let mut fixture_json = Vec::new();
    decoder
        .read_to_end(&mut fixture_json)
        .expect("decompress catalogue fixtures");
    let fixtures: Vec<Value> = serde_json::from_slice(&fixture_json).expect("parse catalogue fixtures");
    let props: Vec<Value> = fixtures
        .into_iter()
        .filter(|fixture| fixture["name"] == "terminal/AnsiText")
        .map(|fixture| fixture["props"].clone())
        .collect();
    assert_eq!(props.len(), 2, "expected two terminal/AnsiText fixtures");
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "ansi-fixture-pair",
        "root": {
            "id": "stack-root",
            "type": "basic/stack",
            "props": {"horizontal": false},
            "children": [
                {"id": "item-25-17", "type": "terminal/AnsiText", "props": props[0]},
                {"id": "item-25-18", "type": "terminal/AnsiText", "props": props[1]}
            ]
        }
    }))
    .expect("valid ANSI fixture-pair screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let tree = vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("run with GPUI_A11Y_ACTIVE=1")
    });
    assert!(tree.contains("FAIL PASS caller output"));
    assert!(tree.contains("the sixteen, dark and bright"));
}
