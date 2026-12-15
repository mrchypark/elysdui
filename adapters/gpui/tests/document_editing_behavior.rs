use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"document-editing", "root":{"id":"doc","type":kind,"props":props}
    }))
    .unwrap();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(700.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn document_edits_emit_named_current_text_once_after_each_edit(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind, props, name) in [
        (
            "documents/MarkdownEditor",
            json!({"value":"Caller markdown","markdownMode":"source","name":"article"}),
            "article",
        ),
        (
            "documents/RichTextEditor",
            json!({"content":"Caller rich document"}),
            "content",
        ),
    ] {
        let (view, vcx) = load(cx, kind, props);
        let field = vcx.debug_bounds("text-input").expect("source text input");
        vcx.simulate_click(field.center(), Modifiers::none());
        vcx.simulate_keystrokes("secondary-a");
        vcx.simulate_input("x");
        vcx.run_until_parked();
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        vcx.simulate_input("y");
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            let events: Vec<_> = view
                .events()
                .iter()
                .filter(|event| event.event == "ely:change")
                .collect();
            assert_eq!(
                events.len(),
                2,
                "subscription remains unique across rerenders for {kind}"
            );
            assert_eq!(events[0].value, json!({"name":name,"value":"x"}));
            assert_eq!(events[1].value, json!({"name":name,"value":"xy"}));
        });
    }
}

#[gpui::test]
fn markdown_mode_is_independent_of_document_value_and_keeps_edited_text(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "documents/MarkdownEditor",
        json!({"value":"# Caller heading","markdownMode":"visual"}),
    );
    assert!(vcx.debug_bounds("markdown-block-0").is_some());
    let source = vcx.debug_bounds("segment Source").unwrap();
    vcx.simulate_click(source.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("text-input").is_some());
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().last().unwrap().value,
            json!({"name":"markdownMode","value":"source"})
        );
    });
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(
        tree.contains("# Caller heading"),
        "mode switch preserves caller document"
    );
}

#[gpui::test]
fn readonly_rich_document_keeps_focus_and_text_without_emitting_edits(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "documents/RichTextEditor",
        json!({"content":"Caller readonly document","readonly":true}),
    );
    let field = vcx.debug_bounds("text-input").unwrap();
    vcx.simulate_click(field.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.update(|window, cx| window.focused(cx)).is_some(),
        "readonly text remains selectable"
    );
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("blocked");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    let tree: Value =
        serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
            .unwrap();
    let input = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .find(|node| node["aria"]["role"] == "TextInput")
        .unwrap();
    assert_eq!(input["aria"]["disabled"], false);
    assert_eq!(input["aria"]["value"], "Caller readonly document");
}
