use std::path::PathBuf;

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, ExternalPaths, FileDropEvent, Modifiers, TestAppContext};
use serde_json::{json, Value};

fn screen(kind: &str, disabled: bool) -> Screen {
    screen_with_props(kind, json!({"disabled": disabled}))
}

fn screen_with_props(kind: &str, props: Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "dropzone-disabled",
        "root": {"id": "dropzone", "type": kind, "props": props}
    }))
    .expect("valid DropZone manifest props")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    disabled: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(kind, disabled), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn accepted_paths(path: PathBuf) -> ExternalPaths {
    ExternalPaths([path].into_iter().collect())
}

fn accepted_many(paths: impl IntoIterator<Item = PathBuf>) -> ExternalPaths {
    ExternalPaths(paths.into_iter().collect())
}

fn source_fixture(relative: &str) -> PathBuf {
    let path = PathBuf::from(file!()).parent().unwrap().parent().unwrap().join(relative);
    assert!(
        path.is_file(),
        "existing source fixture: {}",
        path.display()
    );
    path
}

fn drop_files(vcx: &mut gpui::VisualTestContext, paths: ExternalPaths) {
    let zone = vcx
        .debug_bounds("drop-zone-surface")
        .expect("drop zone is rendered");
    vcx.simulate_event(FileDropEvent::Entered {
        position: zone.center(),
        paths,
    });
    vcx.simulate_event(FileDropEvent::Pending {
        position: zone.center(),
    });
    vcx.simulate_event(FileDropEvent::Submit {
        position: zone.center(),
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn disabled_dropzones_remain_visible_but_reject_browse_focus_and_file_drops(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for kind in [
        "forms/DropZone",
        "basic/file-dropzone",
        "files/DragDropFiles",
    ] {
        let (view, vcx) = load(cx, kind, true);
        let zone = vcx
            .debug_bounds("drop-zone-surface")
            .expect("disabled drop zone remains visible");
        let browse = vcx
            .debug_bounds("drop-zone-browse")
            .expect("disabled Browse remains visible");
        let path = source_fixture("src/catalogue.rs");

        vcx.simulate_click(browse.center(), Modifiers::none());
        vcx.simulate_event(FileDropEvent::Entered {
            position: zone.center(),
            paths: accepted_paths(path),
        });
        vcx.simulate_event(FileDropEvent::Pending {
            position: zone.center(),
        });
        vcx.simulate_event(FileDropEvent::Submit {
            position: zone.center(),
        });
        vcx.run_until_parked();

        assert!(
            vcx.update(|window, cx| {
                window.focus_next(cx);
                window.focused(cx)
            })
            .is_none(),
            "disabled Browse is not a tab stop for {kind}"
        );
        vcx.read_entity(&view, |view, _| {
            assert!(
                view.events().is_empty(),
                "disabled {kind} emits no host event"
            )
        });

        let tree: Value = serde_json::from_str(
            &vcx.update(|window, _| window.debug_a11y_tree_json().expect("accessibility tree")),
        )
        .expect("valid accessibility JSON");
        let browse_nodes: Vec<_> = tree["nodes"]
            .as_object()
            .expect("accessibility nodes")
            .values()
            .filter(|node| node["aria"]["label"] == "Browse…")
            .collect();
        assert_eq!(browse_nodes.len(), 1, "one Browse node for {kind}");
        assert_eq!(browse_nodes[0]["aria"]["disabled"], true);
        assert!(
            browse_nodes[0]["aria"]["on_action"]
                .as_array()
                .is_none_or(Vec::is_empty),
            "disabled Browse exposes no action for {kind}"
        );
    }
}

#[gpui::test]
fn enabled_dropzones_emit_the_accepted_file_path(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let expected = source_fixture("src/catalogue.rs");

    for kind in [
        "forms/DropZone",
        "basic/file-dropzone",
        "files/DragDropFiles",
    ] {
        let (view, vcx) = load(cx, kind, false);
        let zone = vcx
            .debug_bounds("drop-zone-surface")
            .expect("enabled drop zone is rendered");
        vcx.simulate_event(FileDropEvent::Entered {
            position: zone.center(),
            paths: accepted_paths(expected.clone()),
        });
        vcx.simulate_event(FileDropEvent::Pending {
            position: zone.center(),
        });
        vcx.simulate_event(FileDropEvent::Submit {
            position: zone.center(),
        });
        vcx.run_until_parked();

        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.events().len(), 1, "enabled {kind} emits once");
            assert_eq!(view.events()[0].event, "change");
            assert_eq!(
                view.events()[0].value,
                json!([expected.to_string_lossy().to_string()]),
                "enabled {kind} preserves the accepted path"
            );
        });
    }
}

#[gpui::test]
fn basic_and_form_dropzones_honor_label_accept_multiple_and_reenable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let first = source_fixture("src/catalogue.rs");
    let second = source_fixture("tests/dropzone_disabled_behavior.rs");

    for kind in ["forms/DropZone", "basic/file-dropzone"] {
        let (view, vcx) = load(cx, kind, true);
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(
                    screen_with_props(
                        kind,
                        json!({
                            "disabled": true,
                            "label": "Invoice manifests",
                            "hint": "Rust source only",
                            "accept": ".rs",
                            "multiple": false
                        }),
                    ),
                    window,
                    cx,
                )
                .unwrap()
            })
        });
        vcx.run_until_parked();
        assert!(
            vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())
                .contains("Invoice manifests"),
            "custom label is visible for {kind}"
        );
        drop_files(vcx, accepted_many([first.clone(), second.clone()]));
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(
                    screen_with_props(
                        kind,
                        json!({
                            "disabled": false,
                            "label": "Invoice manifests",
                            "hint": "Rust source only",
                            "accept": ".rs",
                            "multiple": false
                        }),
                    ),
                    window,
                    cx,
                )
                .unwrap()
            })
        });
        vcx.run_until_parked();
        drop_files(vcx, accepted_many([first.clone(), second.clone()]));
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty(), "single-file mode rejects a multi-file drop"));
        drop_files(vcx, accepted_paths(first.clone()));
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.events().len(), 1, "reenabled {kind} emits once");
            assert_eq!(
                view.events()[0].value,
                json!([first.to_string_lossy().to_string()]),
                "multiple=false keeps the first accepted path"
            );
        });
    }
}

#[gpui::test]
fn drag_drop_files_lists_accepted_paths_and_sends_them_to_its_host_action(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let first = source_fixture("src/catalogue.rs");
    let second = source_fixture("tests/dropzone_disabled_behavior.rs");
    let rejected = source_fixture("Cargo.toml");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen_with_props(
                    "files/DragDropFiles",
                    json!({"accept": ".rs", "action": "stage-files"}),
                ),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();

    drop_files(vcx, accepted_paths(rejected));
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1, "a rejected drop reports the current unchanged file selection");
        assert_eq!(view.events()[0].value, json!([]));
    });
    assert!(vcx.debug_bounds("drag-drop-files-send").is_some());
    assert!(
        vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())
            .contains("0 file(s) selected"),
        "rejected file leaves an empty visible draft"
    );

    drop_files(vcx, accepted_many([first.clone(), second.clone(), source_fixture("Cargo.toml")]));
    assert!(vcx.debug_bounds("drag-drop-files-selected-0").is_some());
    assert!(vcx.debug_bounds("drag-drop-files-selected-1").is_some());
    assert!(
        vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())
            .contains("2 file(s) selected"),
        "accepted paths update the visible selected-file count"
    );
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(tree.contains("1 unsupported file(s) ignored"), "a mixed drop keeps accepted files and reports the rejected member");
    assert!(tree.contains(" bytes"), "selected files expose their actual byte counts");
    let send = vcx
        .debug_bounds("drag-drop-files-send")
        .expect("enabled send action");
    vcx.simulate_click(send.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 3, "rejected selection, accepted selection and one host action");
        assert_eq!(
            view.events()[1].value,
            json!([
                first.to_string_lossy().to_string(),
                second.to_string_lossy().to_string()
            ])
        );
        assert_eq!(view.events()[2].event, "ely:action");
        assert_eq!(
            view.events()[2].value,
            json!({
                "action": "stage-files",
                "files": [
                    first.to_string_lossy().to_string(),
                    second.to_string_lossy().to_string()
                ]
            })
        );
    });
}
