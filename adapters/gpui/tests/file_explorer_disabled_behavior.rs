use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "file-explorer-disabled",
        "root": {"id": "files", "type": "files/FileExplorer", "props": {
            "disabled": disabled,
            "fileView": "icons",
            "path": "Home/Projects",
            "breadcrumbs": [
                {"label": "Home", "value": "Home"},
                {"label": "Projects", "value": "Home/Projects"}
            ],
            "directoryEntries": [
                {"name": "report.md", "size": "128 B", "bytes": 128},
                {"name": "logo.png", "size": "256 B", "bytes": 256}
            ]
        }}
    }))
    .expect("valid lower-camel FileExplorer fixture")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx)
                .expect("load FileExplorer")
        })
    });
    vcx.run_until_parked();
}

fn labelled_disabled(vcx: &mut gpui::VisualTestContext) -> Vec<(String, Option<bool>)> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("FileExplorer accessibility tree")
    }))
    .expect("valid accessibility JSON");
    let mut nodes: Vec<_> = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter_map(|node| {
            let aria = &node["aria"];
            let label = aria["label"].as_str()?;
            matches!(label, "List" | "Icons" | "Columns" | "Files")
                .then(|| (label.to_owned(), aria["disabled"].as_bool()))
        })
        .collect();
    nodes.sort_by(|left, right| left.0.cmp(&right.0));
    nodes
}

#[gpui::test]
fn file_explorer_disabled_blocks_view_selection_keyboard_and_focus_then_reenables(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, true);
    let list = vcx
        .debug_bounds("segment list")
        .expect("disabled list view toggle");
    let file = vcx
        .debug_bounds("file-grid-tile-0")
        .expect("disabled file tile remains readable");
    vcx.simulate_click(list.center(), Modifiers::none());
    vcx.simulate_click(file.center(), Modifiers::none());
    vcx.simulate_keystrokes("tab space enter right down");
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("file-grid").is_some(),
        "disabled view toggle cannot replace the visible grid"
    );
    assert!(
        vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) })
            .is_none(),
        "disabled explorer controls are not tab stops"
    );
    assert_eq!(
        labelled_disabled(vcx),
        vec![
            ("Columns".into(), Some(true)),
            ("Files".into(), Some(true)),
            ("Icons".into(), Some(true)),
            ("List".into(), Some(true)),
        ],
        "view toggles and the file grid expose unavailable accessibility state"
    );
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty(), "disabled explorer emits no events")
    });

    load(&view, vcx, false);
    assert_eq!(
        labelled_disabled(vcx),
        vec![
            ("Columns".into(), Some(false)),
            ("Files".into(), Some(false)),
            ("Icons".into(), Some(false)),
            ("List".into(), Some(false)),
        ],
        "enabled controls clear unavailable accessibility state"
    );
    let file = vcx
        .debug_bounds("file-grid-tile-1")
        .expect("enabled file tile");
    vcx.simulate_click(file.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1, "enabled selection emits once");
        assert_eq!(view.events()[0].event, "ely:action");
        assert_eq!(
            view.events()[0].value,
            json!({"action":"select-file","path":"report.md"})
        );
    });
}
