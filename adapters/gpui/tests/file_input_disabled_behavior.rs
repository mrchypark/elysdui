use std::path::PathBuf;

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, Modifiers, TestAppContext};
use serde_json::{json, Value};

fn screen(kind: &str, disabled: bool, readonly: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "file-input-disabled",
        "root": {"id": "files", "type": kind, "props": {
            "type": "file", "disabled": disabled, "readonly": readonly
        }}
    }))
    .expect("valid file-input manifest props")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, screen: Screen) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn labelled<'a>(tree: &'a Value, label: &str) -> Vec<&'a Value> {
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter(|node| node["aria"]["label"] == label)
        .collect()
}

#[gpui::test]
fn disabled_and_readonly_file_inputs_keep_browse_visible_inert_then_reenable(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let selected = PathBuf::from(file!()).parent().unwrap().parent().unwrap().join("src/catalogue.rs");
    assert!(selected.is_file(), "existing file-picker fixture");

    for kind in ["forms/Input", "basic/input"] {
        for (disabled, readonly) in [(true, false), (false, true)] {
            let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
            vcx.simulate_resize(size(px(390.), px(844.)));

            load(&view, vcx, screen(kind, disabled, readonly));
            let browse = vcx
                .debug_bounds("file-input-browse")
                .expect("disabled file Browse stays visible");
            vcx.simulate_click(browse.center(), Modifiers::none());
            vcx.run_until_parked();
            assert!(
                !vcx.did_prompt_for_paths(),
                "{kind} disabled={disabled} readonly={readonly} must not prompt"
            );
            assert!(
                vcx.update(|window, cx| {
                    window.focus_next(cx);
                    window.focused(cx)
                })
                .is_none(),
                "inactive {kind} Browse is not a tab stop"
            );
            let tree: Value =
                serde_json::from_str(&vcx.update(|window, _| {
                    window.debug_a11y_tree_json().expect("accessibility tree")
                }))
                .expect("valid accessibility JSON");
            let nodes = labelled(&tree, "Choose files");
            assert_eq!(nodes.len(), 1, "default file caption remains visible");
            assert_eq!(nodes[0]["aria"]["disabled"], true);
            vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

            load(&view, vcx, screen(kind, false, false));
            let browse = vcx
                .debug_bounds("file-input-browse")
                .expect("enabled file Browse");
            vcx.simulate_click(browse.center(), Modifiers::none());
            vcx.run_until_parked();
            assert!(
                vcx.did_prompt_for_paths(),
                "enabled {kind} opens GPUI picker"
            );
            load(&view, vcx, screen(kind, true, false));
            vcx.simulate_path_prompt_response(|_| Some(vec![selected.clone()]));
            vcx.run_until_parked();
            vcx.read_entity(&view, |view, _| {
                assert!(
                    view.events().is_empty(),
                    "late picker result cannot update disabled {kind}"
                )
            });

            load(&view, vcx, screen(kind, false, false));
            let browse = vcx
                .debug_bounds("file-input-browse")
                .expect("reenabled file Browse");
            vcx.simulate_click(browse.center(), Modifiers::none());
            vcx.run_until_parked();
            vcx.simulate_path_prompt_response(|options| {
                assert!(options.files && !options.directories && !options.multiple);
                Some(vec![selected.clone()])
            });
            vcx.run_until_parked();
            vcx.read_entity(&view, |view, _| {
                assert_eq!(view.events().len(), 1, "reenabled {kind} emits once");
                assert_eq!(view.events()[0].event, "change");
                assert_eq!(
                    view.events()[0].value,
                    json!([selected.to_string_lossy().to_string()])
                );
            });
        }
    }
}
