use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "blame-disabled",
        "root": {"id": "blame", "type": "git/BlameView", "props": {
            "disabled": disabled,
            "path": "src/worker.go",
            "rows": [
                {"line": 1, "text": "fn caller() {", "author": "Caller", "age": "recent", "revision": "a1b2c3d"},
                {"line": 2, "text": "    return nil", "author": "Reviewer", "age": "older", "revision": "d4e5f6a"}
            ]
        }}
    }))
    .expect("valid lower-camel BlameView fixture")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
}

fn commit_nodes(vcx: &mut gpui::VisualTestContext) -> Vec<(String, Option<bool>, bool)> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("BlameView accessibility tree")
    }))
    .expect("valid accessibility JSON");
    let mut nodes: Vec<_> = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter_map(|node| {
            let aria = &node["aria"];
            let label = aria["label"].as_str()?;
            (label == "Caller, recent, Update" || label == "Reviewer, older, Update").then(|| {
                (
                    label.to_owned(),
                    aria["disabled"].as_bool(),
                    aria["on_action"]
                        .as_array()
                        .is_some_and(|actions| !actions.is_empty()),
                )
            })
        })
        .collect();
    nodes.sort_by(|left, right| left.0.cmp(&right.0));
    nodes
}

#[gpui::test]
fn blame_commit_gutters_honor_root_disabled_and_reenable_once(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, true);
    assert!(vcx.debug_bounds("git-blame-commit-0").is_some());
    assert!(vcx.debug_bounds("git-blame-commit-1").is_some());
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(tree.contains("fn caller() {"), "disabled lines remain readable");
    assert_eq!(
        commit_nodes(vcx),
        vec![
            ("Caller, recent, Update".into(), Some(true), false),
            ("Reviewer, older, Update".into(), Some(true), false),
        ]
    );
    let first = vcx.debug_bounds("git-blame-commit-0").expect("disabled commit gutter");
    vcx.simulate_click(first.center(), Modifiers::none());
    vcx.simulate_keystrokes("tab space enter");
    vcx.run_until_parked();
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    load(&view, vcx, false);
    assert_eq!(
        commit_nodes(vcx),
        vec![
            ("Caller, recent, Update".into(), Some(false), true),
            ("Reviewer, older, Update".into(), Some(false), true),
        ]
    );
    let first = vcx.debug_bounds("git-blame-commit-0").expect("enabled commit gutter");
    vcx.simulate_click(first.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1, "enabled commit emits once");
        assert_eq!(view.events()[0].event, "ely:action");
        assert_eq!(view.events()[0].value, json!("a1b2c3d"));
    });
}
