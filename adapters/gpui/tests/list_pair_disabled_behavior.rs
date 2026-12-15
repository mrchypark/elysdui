use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, Modifiers, TestAppContext};
use serde_json::{json, Value};

fn screen(kind: &str, disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": format!("{}-disabled", kind.replace('/', "-")),
        "root": {
            "id": format!("{}-pairs", kind.replace('/', "-")),
            "type": kind,
            "props": {
                "disabled": disabled,
                "items": [{"key": "first", "value": "one"}]
            }
        }
    }))
    .expect("valid manifest pair fixture")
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

fn controls_disabled(vcx: &mut gpui::VisualTestContext) -> Vec<(String, Option<bool>)> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("pair controls accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter_map(|node| {
            let aria = &node["aria"];
            matches!(
                aria["label"].as_str(),
                Some("Key" | "Value" | "Remove" | "Add pair")
            )
            .then(|| {
                (
                    aria["label"].as_str().unwrap_or_default().to_string(),
                    aria["disabled"].as_bool(),
                )
            })
        })
        .collect()
}

fn assert_disabled_then_reenabled(kind: &str, cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, kind, true);
    let field = vcx
        .debug_bounds("pairs-field-0-0")
        .expect("disabled pair field remains visible");
    let add = vcx
        .debug_bounds("pairs-add")
        .expect("disabled add remains visible");
    let remove = vcx
        .debug_bounds("pairs-remove-0")
        .expect("disabled remove remains visible");
    vcx.simulate_click(field.center(), Modifiers::none());
    vcx.simulate_input("blocked");
    vcx.simulate_click(add.center(), Modifiers::none());
    vcx.simulate_click(remove.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    assert!(
        vcx.update(|window, cx| {
            window.focus_next(cx);
            window.focused(cx)
        })
        .is_none(),
        "disabled {kind} controls must not enter the tab order"
    );
    let controls = controls_disabled(vcx);
    assert!(
        !controls.is_empty(),
        "disabled {kind} keeps its controls visible"
    );
    assert!(
        controls.iter().all(|(_, disabled)| *disabled == Some(true)),
        "disabled {kind} controls need disabled accessibility state: {controls:?}"
    );

    load(&view, vcx, kind, false);
    let field = vcx
        .debug_bounds("pairs-field-0-0")
        .expect("enabled pair field");
    vcx.simulate_click(field.center(), Modifiers::none());
    vcx.simulate_input("x");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1, "enabled {kind} emits one change");
        assert_eq!(view.events()[0].event, "change");
        assert_eq!(
            view.events()[0].value,
            json!([{"key": "firstx", "value": "one"}]),
            "enabled {kind} preserves the canonical pair payload"
        );
    });
}

#[gpui::test]
fn key_value_and_list_alias_disabled_pairs_are_inert_then_reenable(cx: &mut TestAppContext) {
    for kind in ["forms/KeyValueInput", "forms/ListInput"] {
        assert_disabled_then_reenabled(kind, cx);
    }
}
