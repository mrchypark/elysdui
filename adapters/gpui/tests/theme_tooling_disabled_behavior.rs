use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(kind: &str, disabled: bool) -> Screen {
    let (id, props) = match kind {
        "theme/Platform Style" => ("theme-platform-style", json!({
            "disabled": disabled,
            "platform": "macOS",
            "items": [{"label": "logo.svg", "icon": "file"}]
        })),
        "theme/ThemeImporter" => ("theme-importer", json!({
            "disabled": disabled,
            "tokens": "{\"name\":\"Paper\",\"type\":\"light\",\"colors\":{}}",
            "options": [{"value":"paper", "label":"Paper", "selected":true,
                "tokens":"{\"name\":\"Paper\",\"type\":\"light\",\"colors\":{}}"}]
        })),
        "tooling/ScreenshotTest Harness" => ("screenshot-test-harness", json!({
            "disabled": disabled,
            "command": "cargo test --package elysdui-gpui",
            "actionLabel": "Capture caller data",
            "content": "Captures are stored by the caller."
        })),
        _ => unreachable!("assigned disabled contract"),
    };
    serde_json::from_value(json!({
        "version": "1", "id": id,
        "root": {"id": "control", "type": kind, "props": props}
    }))
    .expect("manifest-valid theme or tooling fixture")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    kind: &str,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(kind, disabled), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn a11y_control(vcx: &mut gpui::VisualTestContext, label: &str) -> (u64, Option<bool>, Vec<String>) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("theme/tooling accessibility tree")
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
                    node["accesskit_id"]
                        .as_str()
                        .expect("accessibility node ID")
                        .parse()
                        .expect("numeric accessibility node ID"),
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
        .unwrap_or_else(|| panic!("missing accessible control {label:?}"))
}

fn ax_click(vcx: &mut gpui::VisualTestContext, id: u64) {
    vcx.update(|window, cx| {
        window.simulate_a11y_action(gpui::accesskit::ActionRequest {
            action: gpui::AccessibleAction::Click,
            target_tree: gpui::accesskit::TreeId::ROOT,
            target_node: gpui::accesskit::NodeId(id),
            data: None,
        }, cx)
    });
    vcx.run_until_parked();
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

#[gpui::test]
fn theme_and_screenshot_controls_honor_root_disabled_then_reenable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let cases = [
        ("theme/Platform Style", "Windows", "segment windows", "change", json!("windows")),
        (
            "tooling/ScreenshotTest Harness",
            "Capture caller data",
            "screenshot-harness-capture",
            "ely:action",
            json!("capture"),
        ),
    ];

    for (kind, label, selector, event, expected_value) in cases {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));

        load(&view, vcx, kind, true);
        let (id, disabled, actions) = a11y_control(vcx, label);
        assert_eq!(disabled, Some(true), "{kind} {label} has AX disabled");
        assert!(
            !actions.iter().any(|action| action == "Click" || action == "Focus"),
            "{kind} {label} has no AX Click or Focus while disabled: {actions:?}"
        );
        let before = vcx.read_entity(&view, |view, _| view.events().to_vec());
        click(vcx, selector);
        vcx.simulate_keystrokes("right space enter");
        vcx.run_until_parked();
        ax_click(vcx, id);
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.events(), before.as_slice(), "{kind} disabled control is inert")
        });

        load(&view, vcx, kind, false);
        let (_, enabled, actions) = a11y_control(vcx, label);
        assert_eq!(enabled, Some(false), "{kind} {label} re-enables AX state");
        assert!(actions.iter().any(|action| action == "Click"));
        let before = vcx.read_entity(&view, |view, _| view.events().len());
        click(vcx, selector);
        vcx.read_entity(&view, |view, _| {
            let events = &view.events()[before..];
            assert_eq!(events.len(), 1, "{kind} enabled control emits exactly once");
            assert_eq!(events[0].node_id, "control");
            assert_eq!(events[0].component_type, kind);
            assert_eq!(events[0].event, event);
            assert_eq!(events[0].value, expected_value);
        });
    }
}

#[gpui::test]
fn disabled_theme_importer_blocks_browse_focus_and_reenables(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, "theme/ThemeImporter", true);
    assert!(vcx.debug_bounds("drop-zone-browse").is_some(), "Browse remains visible");
    let (_, disabled, actions) = a11y_control(vcx, "Browse…");
    assert_eq!(disabled, Some(true));
    assert!(!actions.iter().any(|action| action == "Click" || action == "Focus"));
    click(vcx, "drop-zone-browse");
    vcx.simulate_keystrokes("space enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());

    load(&view, vcx, "theme/ThemeImporter", false);
    let (_, enabled, actions) = a11y_control(vcx, "Browse…");
    assert_eq!(enabled, Some(false));
    assert!(actions.iter().any(|action| action == "Click"));
}

#[gpui::test]
fn screenshot_harness_copy_controls_preserve_disabled_clipboard_then_copy_when_enabled(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, "tooling/ScreenshotTest Harness", true);
    vcx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("sentinel".into())));
    for (label, selector) in [
        ("Copy command", "terminal-command-copy-command"),
        ("Copy output", "terminal-command-copy-output"),
    ] {
        let (id, disabled, actions) = a11y_control(vcx, label);
        assert_eq!(disabled, Some(true), "{label} exposes AX disabled");
        assert!(
            !actions.iter().any(|action| action == "Click" || action == "Focus"),
            "{label} has no interactive AX action while disabled: {actions:?}"
        );
        click(vcx, selector);
        ax_click(vcx, id);
        assert_eq!(
            vcx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("sentinel"),
            "disabled {label} keeps the clipboard unchanged"
        );
    }

    load(&view, vcx, "tooling/ScreenshotTest Harness", false);
    let (command_id, enabled, actions) = a11y_control(vcx, "Copy command");
    assert_eq!(enabled, Some(false));
    assert!(actions.iter().any(|action| action == "Click"));
    click(vcx, "terminal-command-copy-command");
    assert_eq!(
        vcx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("cargo test --package elysdui-gpui")
    );
    ax_click(vcx, command_id);
    let (output_id, enabled, actions) = a11y_control(vcx, "Copy output");
    assert_eq!(enabled, Some(false));
    assert!(actions.iter().any(|action| action == "Click"));
    ax_click(vcx, output_id);
    assert_eq!(
        vcx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("Captures are stored by the caller.")
    );
}
