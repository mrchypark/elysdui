use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    disabled: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "copy-button-behavior",
        "root": {"id": "control", "type": kind, "props": {
            "disabled": disabled,
            "items": [{
                "label": "Copy caller value",
                "value": "https://ely.dev/caller"
            }]
        }}
    }))
    .expect("valid grouped button screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn click(vcx: &mut gpui::VisualTestContext) {
    let button = vcx
        .debug_bounds("cat-btn-control-0")
        .expect("grouped control button");
    vcx.simulate_click(button.center(), Modifiers::none());
    vcx.run_until_parked();
}

#[gpui::test]
fn copy_button_writes_clipboard_and_emits_declared_action(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, "buttons/CopyButton", false);
    click(vcx);

    assert_eq!(
        vcx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("https://ely.dev/caller")
    );
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 2);
        let event = &view.events()[0];
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.component_type, "buttons/CopyButton");
        assert_eq!(
            event.value,
            json!({"action": "copy", "value": "https://ely.dev/caller"})
        );
        assert_eq!(view.events()[1].event, "ely:change");
        assert_eq!(
            view.events()[1].value,
            json!({"name": "copy", "value": "https://ely.dev/caller", "copied": true})
        );
    });
}

#[gpui::test]
fn grouped_button_actions_preserve_declared_payload_and_root_disable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in ["buttons/CloseButton", "buttons/MoreButton", "buttons/ShareButton"] {
        let (view, vcx) = load(cx, kind, false);
        click(vcx);
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.events().len(), 1, "{kind}");
            assert_eq!(view.events()[0].event, "ely:action", "{kind}");
            assert_eq!(
                view.events()[0].value,
                json!({"action": "click", "value": "https://ely.dev/caller"}),
                "{kind}"
            );
        });
    }

    let (view, vcx) = load(cx, "buttons/CopyButton", true);
    vcx.update(|_, cx| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string("sentinel".into()))
    });
    click(vcx);
    assert_eq!(
        vcx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("sentinel")
    );
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
