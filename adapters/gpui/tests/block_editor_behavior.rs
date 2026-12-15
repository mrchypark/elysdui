use std::{cell::RefCell, rc::Rc};

use ely_gpui_component::{
    documents::{BlockData, BlockEditor, BlockKind},
    init_for_tests,
    theme::{ActiveTheme, Mode, Theme},
};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Context, Entity, IntoElement, Modifiers, ParentElement, Render, ScrollDelta,
    ScrollEvent, ScrollSource, Styled, TestAppContext, TouchPhase, Window, point, px,
};
use serde_json::json;

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "block-editor-behavior",
        "root": {"id": "editor", "type": "documents/ImageEditorBlock", "props": {
            "disabled": disabled,
            "blocks": [
                {"id": "summary", "label": "Summary", "type": "table", "rows": [["Head", "Value"]]},
                {"id": "hero-image", "label": "Hero image", "type": "image", "url": "/assets/sample.svg", "alt": "Caller palette", "text": "Image caption"},
                {"id": "single-column", "label": "Single column", "type": "columns", "columns": ["Only"]},
                {"type": "synced", "syncID": "caller-note", "text": "Shared"},
                {"type": "embed", "url": "https://example.test", "text": "Embed caption"},
                {"type": "diagram", "text": "graph LR; a --> b"},
                {"id": "intro", "label": "Introduction", "type": "paragraph", "text": "Edit"}
            ]
        }}
    }))
    .expect("valid rich BlockEditor screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    disabled: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    load_screen(cx, screen(disabled))
}

fn load_screen<'a>(
    cx: &'a mut TestAppContext,
    screen: Screen,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

struct BlockEditorHost(Entity<BlockEditor>);

impl Render for BlockEditorHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div().size_full().child(self.0.clone())
    }
}

#[gpui::test]
fn block_editor_preserves_rich_data_in_changed_payload(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, false);
    assert!(
        vcx.debug_bounds("image-picture").is_some(),
        "the image with caller alt metadata must render"
    );
    for _ in 0..8 {
        let viewport = vcx
            .debug_bounds("block-editor-scroll")
            .expect("actual BlockEditor scroll viewport");
        if vcx
            .debug_bounds("block-field-intro-0")
            .is_some_and(|field| viewport.contains(&field.center()))
        {
            break;
        }
        vcx.simulate_event(ScrollEvent {
            source: ScrollSource::Pointer,
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-160.0))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
        });
        for _ in 0..4 {
            vcx.run_until_parked();
            vcx.update(|window, _| window.refresh());
        }
        vcx.run_until_parked();
    }
    let text = vcx
        .debug_bounds("block-field-intro-0")
        .expect("paragraph input by declared block id");
    let viewport = vcx
        .debug_bounds("block-editor-scroll")
        .expect("actual BlockEditor scroll viewport");
    assert!(
        viewport.contains(&text.center()),
        "the declared paragraph field is visible inside the editor viewport"
    );
    let footer = vcx
        .debug_bounds("block-editor-end")
        .expect("add paragraph region");
    assert!(
        footer.top() >= text.bottom(),
        "the add region must not overlap the paragraph field"
    );
    vcx.simulate_click(text.center(), Modifiers::none());
    vcx.simulate_input("!");
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("native change event");
        assert_eq!(event.node_id, "editor");
        assert_eq!(event.component_type, "documents/ImageEditorBlock");
        assert_eq!(event.event, "change");
        assert_eq!(
            event.value,
            json!([
                {"id": "summary", "label": "Summary", "type": "table", "rows": [["Head", "Value"]]},
                {"id": "hero-image", "label": "Hero image", "type": "image", "url": "/assets/sample.svg", "alt": "Caller palette", "text": "Image caption"},
                {"id": "single-column", "label": "Single column", "type": "columns", "columns": ["Only"]},
                {"type": "synced", "syncID": "caller-note", "text": "Shared"},
                {"type": "embed", "url": "https://example.test", "text": "Embed caption"},
                {"type": "diagram", "text": "graph LR; a --> b"},
                {"id": "intro", "label": "Introduction", "type": "paragraph", "text": "Edit!"}
            ])
        );
    });
}

#[gpui::test]
fn block_editor_wraps_long_paragraphs_at_maximum_dynamic_type(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(move |window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.simulate_resize(gpui::size(px(820.), px(1180.)));
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "block-editor-max-font",
        "root": {"id": "editor", "type": "documents/BlockEditor", "props": {
            "blocks": [
                {"id": "block-title", "type": "heading", "text": "Project notes"},
                {"id": "block-body", "type": "paragraph", "text": "Type / for every kind of block."}
            ]
        }}
    }))
    .expect("valid maximum-font BlockEditor screen");
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();

    let paragraph = vcx
        .debug_bounds("block-field-block-body-0")
        .expect("caller paragraph field");
    let content = vcx
        .debug_bounds("block-content-block-body")
        .expect("caller paragraph content wrapper");
    let viewport = vcx
        .debug_bounds("block-editor-scroll")
        .expect("editor viewport");
    assert!(
        paragraph.right() <= content.right() && content.right() <= viewport.right(),
        "the maximum-font paragraph must be constrained to the editor viewport: {paragraph:?}, {content:?}, {viewport:?}"
    );
    assert!(
        paragraph.size.height > px(80.),
        "the maximum-font subtitle must wrap instead of clipping horizontally: {paragraph:?}"
    );
}

#[gpui::test]
fn disabled_block_editor_is_inert_but_stays_visible(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, true);
    let content = vcx
        .debug_bounds("block-content")
        .expect("scrollable editor content");
    vcx.simulate_click(content.center(), Modifiers::none());
    vcx.simulate_input("ignored");
    let save = vcx
        .debug_bounds("block-editor-save")
        .expect("disabled save control");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    assert!(vcx.debug_bounds("block-content").is_some());
}

#[gpui::test]
fn block_editor_save_uses_the_declared_action_and_named_content(cx: &mut TestAppContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "block-editor-save",
        "root": {"id": "editor", "type": "documents/BlockEditor", "props": {
            "action": "store-draft", "name": "draft", "content": "stale caller content",
            "blocks": [{"type": "paragraph", "text": "Saved now"}]
        }}
    }))
    .expect("valid saving BlockEditor screen");
    let (view, vcx) = load_screen(cx, screen);
    let save = vcx
        .debug_bounds("block-editor-save")
        .expect("Save blocks with host control");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.node_id == "editor"
                && event.event == "ely:action"
                && event.value
                    == json!({
                        "action": "store-draft",
                        "formData": {"draft": "Saved now\n"},
                        "values": {"draft": "Saved now\n"}
                    })
        }));
    });
}

#[gpui::test]
fn block_types_save_defaults_to_its_declared_action_and_content_name(cx: &mut TestAppContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "block-types-save",
        "root": {"id": "editor", "type": "documents/Block types", "props": {
            "blocks": [{"type": "paragraph", "text": "Block type content"}]
        }}
    }))
    .expect("valid saving Block types screen");
    let (view, vcx) = load_screen(cx, screen);
    let save = vcx
        .debug_bounds("block-editor-save")
        .expect("Save blocks with host control");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.node_id == "editor"
                && event.event == "ely:action"
                && event.value
                    == json!({
                        "action": "save-blocks",
                        "formData": {"content": "Block type content\n"},
                        "values": {"content": "Block type content\n"}
                    })
        }));
    });
}

#[gpui::test]
fn required_block_editor_shows_and_clears_validation_before_saving(cx: &mut TestAppContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "required-block-editor",
        "root": {"id": "editor", "type": "documents/BlockEditor", "props": {
            "required": true, "blocks": [{"type": "paragraph", "text": ""}]
        }}
    }))
    .expect("valid required BlockEditor screen");
    let (view, vcx) = load_screen(cx, screen);
    let save = vcx
        .debug_bounds("block-editor-save")
        .expect("Save blocks with host control");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("block-editor-validation").is_some(),
        "required validation alert is visible"
    );
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    let content = vcx
        .debug_bounds("block-content")
        .expect("required editor content");
    vcx.simulate_click(content.center(), Modifiers::none());
    vcx.simulate_input("Now present");
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("block-editor-validation").is_none(),
        "editing valid content clears the alert"
    );

    let save = vcx
        .debug_bounds("block-editor-save")
        .expect("Save blocks with host control");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "ely:action"
                && event.value
                    == json!({
                        "action": "save-content",
                        "formData": {"content": "Now present\n"},
                        "values": {"content": "Now present\n"}
                    })
        }));
    });
}

#[gpui::test]
fn diagram_cache_rerenders_when_the_theme_flips(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::set_mode_now(Mode::Light, cx);
    });
    let rendered = Rc::new(RefCell::new(Vec::new()));
    let calls = rendered.clone();
    let (_, vcx) = cx.add_window_view(move |window, cx| {
        let calls = calls.clone();
        let editor = cx.new(|cx| {
            BlockEditor::new(
                vec![BlockData::new(
                    BlockKind::Diagram,
                    ["graph LR; light --> dark"],
                )],
                window,
                cx,
            )
            .diagrams(move |_, cx| {
                let color = if cx.theme().is_dark() {
                    "dark"
                } else {
                    "light"
                };
                calls.borrow_mut().push(color);
                Ok(format!(
                    "<svg xmlns='http://www.w3.org/2000/svg'><rect fill='{color}' /></svg>"
                ))
            })
        });
        BlockEditorHost(editor)
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| window.refresh());
    vcx.run_until_parked();
    vcx.update(|_, cx| Theme::set_mode_now(Mode::Dark, cx));
    vcx.run_until_parked();
    vcx.update(|window, cx| window.refresh());
    vcx.run_until_parked();
    assert_eq!(rendered.borrow().as_slice(), ["light", "dark"]);
}
