use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "git-changes-disabled",
        "root": {"id": "changes", "type": "git/ChangesList", "props": {
            "disabled": disabled,
            "stagedChanges": [{"path": "src/lib.rs", "status": "modified"}],
            "changes": [{"path": "src/main.rs", "status": "modified"}]
        }}
    }))
    .expect("valid ChangesList screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(disabled), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn action_is_disabled(vcx: &mut gpui::VisualTestContext, label: &str) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("active accessibility tree")
    }))
    .expect("valid accessibility tree");
    assert!(
        tree["nodes"].as_object().expect("accessibility nodes").values().any(|node| {
            node["aria"]["label"] == label && node["aria"]["disabled"] == true
        }),
        "{label} must expose disabled accessibility state"
    );
}

#[gpui::test]
fn changes_list_root_disabled_blocks_file_and_bulk_actions_then_reenables_once(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, true);
    for selector in [
        "changes-open-Staged-src/lib.rs",
        "changes-unstage-Staged-src/lib.rs",
        "changes-open-Unstaged-src/main.rs",
        "changes-discard-Unstaged-src/main.rs",
        "changes-stage-Unstaged-src/main.rs",
        "changes-all-Staged",
        "changes-all-Unstaged",
    ] {
        click(vcx, selector);
    }
    let row = vcx
        .debug_bounds("changes-row-Unstaged-src/main.rs")
        .expect("row open surface");
    vcx.simulate_click(row.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    for label in [
        "Open file",
        "Stage",
        "Unstage",
        "Discard changes",
        "Stage all",
        "Unstage all",
    ] {
        action_is_disabled(vcx, label);
    }

    load(&view, vcx, false);
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "changes-stage-Unstaged-src/main.rs");
    vcx.read_entity(&view, |view, _| {
        let fresh = &view.events()[before..];
        assert_eq!(fresh.len(), 1, "enabled stage emits exactly once");
        assert_eq!(fresh[0].event, "ely:action");
        assert_eq!(
            fresh[0].value,
            json!({"path":"src/main.rs","section":"Unstaged","action":"Stage"})
        );
    });
}
