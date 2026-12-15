use std::path::PathBuf;

use ely_gpui_component::{forms::FileInput, init_for_tests};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, Context, IntoElement, Modifiers, Render, TestAppContext, Window};
use serde_json::{json, Value};

fn screen(kind: &str, disabled: bool) -> Screen {
    let props = match kind {
        "forms/Select" => json!({
            "label": "Choice",
            "value": "one",
            "options": [
                {"label": "one", "value": "one"},
                {"label": "two", "value": "two"}
            ]
        }),
        "forms/DatePicker" => json!({"label": "Date", "value": "2026-01-02"}),
        _ => unreachable!("test only covers field-button catalogue renderers"),
    };
    let mut props = props.as_object().cloned().expect("object props");
    props.insert("disabled".into(), json!(disabled));
    serde_json::from_value(json!({
        "version": "1",
        "id": format!("field-button-focus-{}", kind.replace('/', "-")),
        "root": {"id": "field", "type": kind, "props": props}
    }))
    .expect("valid disabled field-button screen")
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

fn tree(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("active accessibility tree")
    }))
    .expect("valid accessibility JSON")
}

fn has_focus_action(tree: &Value) -> bool {
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter_map(|node| node["aria"]["on_action"].as_array())
        .flatten()
        .any(|action| action == "Focus")
}

struct NativeFilePicker {
    disabled: bool,
}

impl Render for NativeFilePicker {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        FileInput::new("native-file-picker", Vec::<PathBuf>::new()).disabled(self.disabled)
    }
}

#[gpui::test]
fn disabled_field_buttons_blur_and_do_not_expose_focus(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    for kind in ["forms/Select", "forms/DatePicker"] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));

        load(&view, vcx, kind, false);
        assert!(has_focus_action(&tree(vcx)), "enabled {kind} exposes its actual AX Focus action");
        assert!(
            vcx.update(|window, cx| {
                window.focus_next(cx);
                window.focused(cx).is_some()
            }),
            "enabled {kind} must be focusable before disabling"
        );

        load(&view, vcx, kind, true);
        assert!(
            vcx.update(|window, cx| window.focused(cx).is_none()),
            "disabling a focused {kind} must clear focus"
        );
        let field = vcx.debug_bounds("field-root").expect("disabled field");
        vcx.simulate_click(field.center(), Modifiers::none());
        assert!(
            vcx.update(|window, cx| window.focused(cx).is_none()),
            "disabled {kind} must not regain focus from a mouse click"
        );
        assert!(
            !has_focus_action(&tree(vcx)),
            "disabled {kind} must not expose an accessibility Focus action"
        );
    }
}

#[gpui::test]
fn native_file_picker_blurs_when_disabled_and_is_not_refocusable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| NativeFilePicker { disabled: false });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.run_until_parked();

    assert!(vcx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx).is_some()
    }));
    view.update(vcx, |view, cx| {
        view.disabled = true;
        cx.notify();
    });
    vcx.run_until_parked();
    assert!(vcx.update(|window, cx| window.focused(cx).is_none()));

    let field = vcx.debug_bounds("field-root").expect("disabled file field");
    vcx.simulate_click(field.center(), Modifiers::none());
    assert!(vcx.update(|window, cx| window.focused(cx).is_none()));
    assert!(!has_focus_action(&tree(vcx)));
}

#[gpui::test]
fn initially_disabled_field_buttons_reject_mouse_focus_and_ax_focus(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    for kind in ["forms/Select", "forms/DatePicker"] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));
        load(&view, vcx, kind, true);

        let field = vcx.debug_bounds("field-root").expect("disabled field");
        vcx.simulate_click(field.center(), Modifiers::none());
        assert!(
            vcx.update(|window, cx| window.focused(cx).is_none()),
            "initially disabled {kind} must not accept mouse focus"
        );
        assert!(
            !has_focus_action(&tree(vcx)),
            "initially disabled {kind} must not expose an accessibility Focus action"
        );
    }
}
