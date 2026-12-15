use std::path::PathBuf;

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn cron_screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "cron-disabled",
        "root": {"id": "cron", "type": "forms/CronEditor", "props": {
            "disabled": disabled, "value": "0 9 * * 1-5", "max": 3,
            "now": "2026-12-05T00:00:00Z"
        }}
    }))
    .expect("valid CronEditor fixture")
}

fn path_screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "path-disabled",
        "root": {"id": "path", "type": "forms/PathInput", "props": {
            "disabled": disabled, "label": "Caller path", "value": "/caller/path"
        }}
    }))
    .expect("valid PathInput fixture")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    screen: Screen,
) {
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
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

fn assert_disabled_label(vcx: &mut gpui::VisualTestContext, label: &str) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    }))
    .expect("valid accessibility JSON");
    let nodes = labelled(&tree, label);
    assert!(!nodes.is_empty(), "{label} remains exposed to accessibility");
    assert!(nodes.iter().all(|node| node["aria"]["disabled"] == true), "{label} is accessibility-disabled");
}

#[gpui::test]
fn cron_editor_disabled_blocks_text_and_presets_then_enabled_hourly_emits_exact_value(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(402.), px(844.)));

    load(&view, vcx, cron_screen(true));
    assert_disabled_label(vcx, "Hourly");
    let input = vcx.debug_bounds("input-root").expect("disabled cron input");
    let hourly = vcx.debug_bounds("cron-preset-0").expect("disabled Hourly preset");
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_input("* * * * *");
    vcx.simulate_click(hourly.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("cron"), Some(&json!("0 9 * * 1-5")));
        assert!(view.events().is_empty(), "disabled cron has no change event");
    });

    load(&view, vcx, cron_screen(false));
    let hourly = vcx.debug_bounds("cron-preset-0").expect("enabled Hourly preset");
    vcx.simulate_click(hourly.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("cron"), Some(&json!("0 * * * *")));
        assert_eq!(view.events().len(), 1, "enabled preset emits exactly once");
        assert_eq!(view.events()[0].event, "change");
        assert_eq!(view.events()[0].value, json!("0 * * * *"));
    });
}

#[gpui::test]
fn path_input_disabled_blocks_text_and_browse_and_discards_late_picker_results(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(402.), px(844.)));

    load(&view, vcx, path_screen(true));
    assert_disabled_label(vcx, "Browse…");
    let input = vcx.debug_bounds("input-root").expect("disabled path input");
    let browse = vcx.debug_bounds("path-input-browse").expect("disabled Browse button");
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_input("/blocked");
    vcx.simulate_click(browse.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(!vcx.did_prompt_for_paths(), "disabled Browse must not prompt");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("path"), Some(&json!("/caller/path")));
        assert!(view.events().is_empty(), "disabled path has no change event");
    });

    load(&view, vcx, path_screen(false));
    let browse = vcx.debug_bounds("path-input-browse").expect("enabled Browse button");
    vcx.simulate_click(browse.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.did_prompt_for_paths(), "enabled Browse opens the GPUI test picker");
    load(&view, vcx, path_screen(true));
    vcx.simulate_path_prompt_response(|options| {
        assert!(options.files && !options.directories && !options.multiple);
        Some(vec![PathBuf::from("/chosen/after-disable")])
    });
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("path"), Some(&json!("/caller/path")));
        assert!(view.events().is_empty(), "late picker result cannot update a disabled input");
    });
}
