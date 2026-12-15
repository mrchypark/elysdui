use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, Modifiers, TestAppContext};
use serde_json::{json, Value};

fn screen(kind: &str, disabled: bool) -> Screen {
    let props = match kind {
        "files/FileList" => json!({
            "disabled": disabled,
            "fileView": "list",
            "breadcrumbs": [{"label": "Home"}],
            "directoryEntries": [{"name": "archive.zip", "bytes": 1024}]
        }),
        "collab/CommentBubble" => json!({
            "disabled": disabled,
            "threads": [{
                "id": "review", "quote": "The checked line",
                "comments": [{"id": "author", "author": "Avery", "text": "Please revise."}]
            }]
        }),
        "misc/Terms" => json!({
            "disabled": disabled,
            "content": "Choose cookie preferences.",
            "cookieKinds": [
                {"label": "Necessary", "content": "Required for core features."},
                {"label": "Analytics", "content": "Improves the product."}
            ]
        }),
        "editor/CursorRenderer" => json!({
            "disabled": disabled,
            "value": "a b\tc\n"
        }),
        "tooling/PlaygroundPanel" => json!({
            "disabled": disabled,
            "playgrounds": [{"knobs": [{"name": "Enabled", "type": "toggle", "value": false}]}]
        }),
        _ => unreachable!("covered remaining-alias contract"),
    };
    serde_json::from_value(json!({
        "version": "1", "id": "remaining-disabled",
        "root": {"id": "control", "type": kind, "props": props}
    }))
    .expect("valid disabled contract fixture")
}

fn node_for(vcx: &mut gpui::VisualTestContext, label: &str) -> Value {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("remaining alias accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find(|node| node["aria"]["label"] == label)
        .cloned()
        .unwrap_or_else(|| panic!("accessible {label:?} control"))
}

fn has_enabled_label(vcx: &mut gpui::VisualTestContext, label: &str) -> bool {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("remaining alias accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .any(|node| node["aria"]["label"] == label && node["aria"]["disabled"] != true)
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    kind: &str,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(kind, disabled), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
}

fn actions_for(vcx: &mut gpui::VisualTestContext, label: &str) -> (Option<bool>, Vec<String>) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("remaining alias accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find_map(|node| {
            let aria = &node["aria"];
            (aria["label"] == label).then(|| {
                (
                    aria["disabled"].as_bool(),
                    aria["on_action"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect(),
                )
            })
        })
        .unwrap_or_else(|| panic!("accessible {label:?} control"))
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

#[gpui::test]
fn remaining_alias_controls_honor_root_disabled_then_emit_once_when_enabled(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let cases = [
        (
            "files/FileList",
            "archive.zip",
            "directory-entry-archive.zip",
            "ely:action",
            json!({"action":"select-file","path":"archive.zip"}),
        ),
        (
            "collab/CommentBubble",
            "Resolve",
            "comment-thread-resolve",
            "change",
            json!(true),
        ),
        (
            "misc/Terms",
            "Accept all",
            "cookie-accept",
            "change",
            json!(["Necessary", "Analytics"]),
        ),
    ];

    for (kind, label, selector, enabled_event, enabled_value) in cases {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));

        load(&view, vcx, kind, true);
        assert!(
            vcx.debug_bounds(selector).is_some(),
            "{kind} control stays visible"
        );
        if kind == "collab/CommentBubble" {
            assert!(
                !has_enabled_label(vcx, "Send"),
                "disabled CommentBubble must not expose an enabled reply send action"
            );
        }
        let (disabled, actions) = actions_for(vcx, label);
        assert_eq!(disabled, Some(true), "{kind} {label} exposes AX disabled");
        assert!(
            !actions
                .iter()
                .any(|action| action == "Click" || action == "Focus"),
            "{kind} {label} must not expose AX Click or Focus while disabled: {actions:?}"
        );
        let before = vcx.read_entity(&view, |view, _| view.events().len());
        click(vcx, selector);
        vcx.read_entity(&view, |view, _| {
            assert_eq!(
                view.events().len(),
                before,
                "{kind} disabled control is inert"
            );
        });

        load(&view, vcx, kind, false);
        let (disabled, actions) = actions_for(vcx, label);
        assert_eq!(disabled, Some(false), "{kind} {label} re-enables AX state");
        assert!(actions.iter().any(|action| action == "Click"));
        let before = vcx.read_entity(&view, |view, _| view.events().len());
        click(vcx, selector);
        vcx.read_entity(&view, |view, _| {
            let events = &view.events()[before..];
            assert_eq!(events.len(), 1, "{kind} enabled control emits once");
            assert_eq!(events[0].node_id, "control");
            assert_eq!(events[0].component_type, kind);
            assert_eq!(events[0].event, enabled_event);
            assert_eq!(events[0].value, enabled_value);
        });
    }
}

#[gpui::test]
fn whitespace_and_playground_disable_local_focus_and_value_mutation(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    let (editor, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    load(&editor, vcx, "editor/CursorRenderer", true);
    let code = vcx
        .debug_bounds("code-editor")
        .expect("disabled code remains visible");
    vcx.simulate_click(code.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        !vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())
            .contains("Make editable"),
        "disabled WhitespaceRenderer hides the read-only unlock action"
    );
    assert!(
        vcx.update(|window, cx| {
            window.focus_next(cx);
            window.focused(cx)
        })
        .is_none(),
        "disabled WhitespaceRenderer is not a tab stop"
    );
    load(&editor, vcx, "editor/CursorRenderer", false);
    assert!(
        vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())
            .contains("Make editable"),
        "enabled WhitespaceRenderer retains its read-only unlock action"
    );

    let (playground, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    load(&playground, vcx, "tooling/PlaygroundPanel", true);
    let toggle = vcx
        .debug_bounds("switch-Enabled")
        .expect("disabled playground knob remains visible");
    let node = node_for(vcx, "Enabled");
    assert_eq!(node["aria"]["disabled"], true);
    assert!(!node["aria"]["on_action"]
        .as_array()
        .is_some_and(|actions| actions
            .iter()
            .any(|action| action == "Click" || action == "Focus")));
    vcx.simulate_click(toggle.center(), Modifiers::none());
    vcx.run_until_parked();
    assert_eq!(node_for(vcx, "Enabled")["aria"]["toggled"], "False");

    load(&playground, vcx, "tooling/PlaygroundPanel", false);
    let toggle = vcx
        .debug_bounds("switch-Enabled")
        .expect("enabled playground knob");
    vcx.simulate_click(toggle.center(), Modifiers::none());
    vcx.run_until_parked();
    assert_eq!(node_for(vcx, "Enabled")["aria"]["toggled"], "True");
}
