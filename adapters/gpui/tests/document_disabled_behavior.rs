use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    node: serde_json::Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "disabled-documents", "root": node
    }))
    .expect("valid document screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(600.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn disabled_document_editors_keep_content_visible_but_disable_internal_controls(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);

    {
        let (markdown_view, markdown) = load(cx, json!({
            "id": "markdown", "type": "documents/MarkdownEditor", "props": {
                "value": "# Readable", "markdownMode": "visual", "disabled": true
            }
        }));
        let mode = markdown.debug_bounds("segment Source").expect("source mode control");
        let reveal = markdown.debug_bounds("markdown-block-0").expect("rendered markdown block");
        let add = markdown.debug_bounds("markdown-more").expect("visible rendered add control");
        markdown.simulate_click(mode.center(), Modifiers::none());
        markdown.simulate_click(reveal.center(), Modifiers::none());
        markdown.simulate_click(add.center(), Modifiers::none());
        markdown.run_until_parked();
        assert!(markdown.debug_bounds("markdown-editor").is_some());
        assert!(markdown.debug_bounds("markdown-block-0").is_some(), "disabled reveal stays rendered");
        assert!(markdown.debug_bounds("markdown-more").is_some(), "disabled add keeps rendered content visible");
        markdown.read_entity(&markdown_view, |view, _| assert!(view.events().is_empty()));
    }

    {
        let (rich_view, rich) = load(cx, json!({
            "id": "rich", "type": "documents/RichTextEditor", "props": {
                "content": "Readable rich text", "disabled": true
            }
        }));
        let input = rich.debug_bounds("text-input").expect("rich text remains visible");
        rich.simulate_click(input.center(), Modifiers::none());
        rich.simulate_input("blocked");
        rich.run_until_parked();
        rich.read_entity(&rich_view, |view, _| assert!(view.events().is_empty()));
    }

    let (blocks_view, blocks) = load(cx, json!({
        "id": "blocks", "type": "documents/BlockEditor", "props": {
            "disabled": true,
            "blocks": [{"id": "one", "type": "paragraph", "text": "Readable content"}]
        }
    }));
    assert!(blocks.debug_bounds("block-content-one").is_some());
    assert!(blocks.update(|window, _| window.debug_a11y_tree_json().unwrap()).contains("Readable content"));
    let end = blocks.debug_bounds("block-editor-end").expect("visible block editor end");
    blocks.simulate_click(end.center(), Modifiers::none());
    blocks.run_until_parked();
    assert!(blocks.debug_bounds("block-content-anonymous").is_none());
    blocks.read_entity(&blocks_view, |view, _| assert!(view.events().is_empty()));
}
