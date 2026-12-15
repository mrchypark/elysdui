use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(kind: &str, disabled: bool) -> Screen {
    let props = match kind {
        "terminal/CommandBlock" => json!({
            "disabled": disabled,
            "cwd": "~/workspace", "command": "cargo test --lib",
            "output": "test terminal::works ... ok", "state": "done",
            "status": "Exited 0", "duration": "3 s"
        }),
        "terminal/LogViewer" => json!({
            "disabled": disabled, "logLevel": "debug", "query": "",
            "entries": [
                {"time":"12:00:00", "level":"info", "target":"ely::terminal", "text":"started"},
                {"time":"12:00:01", "level":"error", "target":"ely::pty", "text":"failed"}
            ]
        }),
        _ => unreachable!("terminal control under test"),
    };
    serde_json::from_value(json!({
        "version":"1", "id":"terminal-disabled",
        "root":{"id":"control", "type":kind, "props":props}
    }))
    .expect("valid terminal fixture")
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

fn labelled(vcx: &mut gpui::VisualTestContext, label: &str) -> Vec<(u64, Option<bool>, Vec<String>)> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("terminal accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"].as_object().expect("accessibility nodes").values()
        .filter(|node| node["aria"]["label"] == label)
        .map(|node| (
            node["accesskit_id"].as_str().expect("accesskit id").parse().expect("numeric id"),
            node["aria"]["disabled"].as_bool(),
            node["aria"]["on_action"].as_array().into_iter().flatten()
                .filter_map(Value::as_str).map(ToOwned::to_owned).collect(),
        ))
        .collect()
}

#[gpui::test]
fn disabled_terminal_controls_are_inert_then_reenable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind, label) in [
        ("terminal/CommandBlock", "Copy command"),
        ("terminal/LogViewer", "DEBUG"),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));
        load(&view, vcx, kind, true);
        let controls = labelled(vcx, label);
        assert!(!controls.is_empty(), "{kind} exposes {label}");
        assert!(controls.iter().all(|(_, disabled, actions)| {
            *disabled == Some(true)
                && !actions.iter().any(|action| action == "Click" || action == "Focus")
        }), "{kind} disabled controls: {controls:?}");

        load(&view, vcx, kind, false);
        let controls = labelled(vcx, label);
        assert!(!controls.is_empty(), "{kind} retains {label} when enabled");
        assert!(controls.iter().all(|(_, disabled, actions)| {
            *disabled == Some(false) && actions.iter().any(|action| action == "Click")
        }), "{kind} enabled controls: {controls:?}");
    }
}
