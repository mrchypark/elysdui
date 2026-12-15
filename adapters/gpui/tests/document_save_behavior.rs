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
        "version": "1", "id": "document-save", "root": {"id": "doc", "type": kind, "props": props}
    }))
    .expect("valid document screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(700.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn markdown_save_uses_the_default_action_and_named_current_text(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "documents/MarkdownEditor",
        json!({"value": "# Saved", "name": "article", "markdownMode": "source"}),
    );
    let save = vcx
        .debug_bounds("markdown-editor-save")
        .expect("markdown Save control");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "ely:action"
                && event.value
                    == json!({
                        "action": "save-markdown",
                        "formData": {"article": "# Saved"},
                        "values": {"article": "# Saved"},
                        "submitter": ""
                    })
        }));
    });
}

#[gpui::test]
fn bound_markdown_save_transports_current_named_text(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "bound-document-save", "root": {
            "id": "shell", "type": "region", "children": [
                {
                    "id": "doc", "type": "documents/MarkdownEditor",
                    "props": {"value": "Current text", "name": "article", "markdownMode": "source"},
                    "events": [{
                        "on": "ely:action", "action": "store-article", "target": "result",
                        "sourceAction": "save-markdown",
                        "payload": {"article": {"path": "/value/formData/article", "type": "string"}}
                    }]
                },
                {"id": "result", "type": "region"}
            ]
        }
    }))
    .expect("valid bound document screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(700.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let save = vcx
        .debug_bounds("markdown-editor-save")
        .expect("markdown Save control");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.update(|_, cx| {
        view.update(cx, |view, _| {
            assert!(view.last_error().is_none(), "host payload binding failed: {:?}", view.last_error());
            let actions = view.drain_actions();
            assert_eq!(actions.len(), 1);
            let request = &actions[0];
            assert_eq!(request.action, "store-article");
            assert_eq!(request.payload["article"], "Current text");
            assert_eq!(request.fields["article"], vec![json!("Current text")]);
        })
    });
}

#[gpui::test]
fn required_markdown_save_shows_and_clears_validation(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "documents/MarkdownEditor",
        json!({"value": "", "required": true, "markdownMode": "source"}),
    );
    let save = vcx
        .debug_bounds("markdown-editor-save")
        .expect("markdown Save control");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("markdown-editor-validation").is_some());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    let input = vcx.debug_bounds("text-input").expect("markdown text input");
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_input("Now present");
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("markdown-editor-validation").is_none());
}

#[gpui::test]
fn rich_text_save_keeps_the_declared_submitter_and_readonly_save_submits_once(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    {
        let (view, vcx) = load(
            cx,
            "documents/RichTextEditor",
            json!({
                "content": "Saved rich text", "name": "body", "action": "store-draft",
                "actionLabel": "Store draft", "actionValue": "host-save"
            }),
        );
        let save = vcx
            .debug_bounds("rich-text-editor-save")
            .expect("rich text Save control");
        vcx.simulate_click(save.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert!(view.events().iter().any(|event| {
                event.event == "ely:action"
                    && event.value
                        == json!({
                            "action": "store-draft",
                            "formData": {"body": "Saved rich text"},
                            "values": {"body": "Saved rich text"},
                            "submitter": "host-save"
                        })
            }));
        });
    }

    let (view, vcx) = load(
        cx,
        "documents/RichTextEditor",
        json!({"content": "Readonly rich text", "readonly": true}),
    );
    let save = vcx
        .debug_bounds("rich-text-editor-save")
        .expect("readonly rich text keeps its Save control");
    vcx.simulate_click(save.center(), Modifiers::none());
    let input = vcx.debug_bounds("text-input").expect("readonly rich text input");
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_input("blocked");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events()
                .iter()
                .filter(|event| event.event == "ely:action")
                .count(),
            1,
            "readonly RichTextEditor submits only its Save action"
        );
        assert!(view.events().iter().any(|event| {
            event.value
                == json!({
                    "action": "save-content",
                    "formData": {"content": "Readonly rich text"},
                    "values": {"content": "Readonly rich text"},
                    "submitter": ""
                })
        }));
    });
    let tree: Value = serde_json::from_str(
        &vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()),
    )
    .unwrap();
    let input = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .find(|node| node["aria"]["role"] == "TextInput")
        .expect("readonly text input a11y node");
    assert_eq!(input["aria"]["value"], "Readonly rich text");

    let (view, vcx) = load(
        cx,
        "documents/RichTextEditor",
        json!({"content": "Disabled readonly rich text", "disabled": true, "readonly": true}),
    );
    let save = vcx
        .debug_bounds("rich-text-editor-save")
        .expect("disabled readonly rich text keeps its Save control");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
