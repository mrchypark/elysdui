use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(props: Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "theme-form-contract",
        "root": {"id": "theme", "type": "theme/ThemeEditor", "props": props},
    }))
    .expect("valid ThemeEditor screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(4000.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(props), window, cx)
                .expect("ThemeEditor screen loads")
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn theme_editor_submit_and_restore_keep_web_form_names_and_current_values(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load(
        cx,
        json!({
            "density": "compact",
            "radius": 0.75,
            "fontScale": 1.25,
            "highContrast": true,
            "reducedMotion": false,
            "tokens": "--caller-ink: #112233;",
            "value": "--ignored-fallback: #000000;",
            "colors": [{"label": "Caller ink", "token": "--caller-ink", "color": "#112233"}],
            "action": "save-caller-theme",
            "restoreAction": "restore-caller-theme",
            "actionLabel": "Save caller theme",
            "rtl": true,
        }),
    );

    assert!(vcx.debug_bounds("theme-custom-color---caller-ink").is_some(), "caller custom color remains visible");
    let tokens = vcx.debug_bounds("theme-editor-tokens").expect("token text input");
    vcx.simulate_click(tokens.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("--caller-ink: #445566;\n--custom-gap: #778899;");
    vcx.run_until_parked();

    let apply = vcx.debug_bounds("theme-editor-apply").expect("apply button");
    vcx.simulate_click(apply.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("apply action");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["action"], "save-caller-theme");
        assert_eq!(event.value["formData"]["density"], "compact");
        assert_eq!(event.value["formData"]["radius"], "0.75");
        assert_eq!(event.value["formData"]["fontScale"], "1.25");
        assert_eq!(event.value["formData"]["highContrast"], "on");
        assert!(event.value["formData"].get("reducedMotion").is_none());
        assert_eq!(event.value["formData"]["tokens"], "--caller-ink: #445566;\n--custom-gap: #778899;");
        assert_eq!(event.value["values"][0], json!(["density", "compact"]));
        assert_eq!(event.value["values"][4], json!(["tokens", "--caller-ink: #445566;\n--custom-gap: #778899;"]));
    });

    let restore = vcx.debug_bounds("theme-editor-restore").expect("restore button");
    vcx.simulate_click(restore.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("restore action");
        assert_eq!(event.value["action"], "restore-caller-theme");
        assert_eq!(event.value["formData"]["tokens"], "--caller-ink: #445566;\n--custom-gap: #778899;", "restore is host-owned and must not reset local form state");
    });
}

#[gpui::test]
fn theme_editor_uses_value_only_when_tokens_is_absent(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, json!({"value": "--fallback: #112233;"}));
    let apply = vcx.debug_bounds("theme-editor-apply").expect("apply button");
    vcx.simulate_click(apply.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("apply action");
        assert_eq!(event.value["formData"]["tokens"], "--fallback: #112233;");
    });
}

#[gpui::test]
fn invalid_caller_custom_color_does_not_enter_the_editable_draft(cx: &mut TestAppContext) {
    let (view, vcx) = load(
        cx,
        json!({
            "tokens": "--kept: #112233;\n",
            "colors": [{"label": "Broken", "token": "--broken", "color": "not-a-color"}],
        }),
    );
    assert!(vcx.debug_bounds("theme-custom-color---broken").is_none());
    let apply = vcx.debug_bounds("theme-editor-apply").expect("apply button");
    vcx.simulate_click(apply.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("apply action");
        assert_eq!(event.value["formData"]["tokens"], "--kept: #112233;\n");
    });
}

#[gpui::test]
fn disabled_theme_editor_blocks_tokens_and_form_actions(cx: &mut TestAppContext) {
    let (view, vcx) = load(
        cx,
        json!({
            "disabled": true,
            "tokens": "--caller-ink: #112233;",
            "colors": [{"label": "Caller ink", "token": "--caller-ink", "color": "#112233"}],
        }),
    );

    let tokens = vcx.debug_bounds("theme-editor-tokens").expect("disabled token input remains readable");
    vcx.simulate_click(tokens.center(), Modifiers::none());
    vcx.simulate_input("--caller-ink: #445566;");
    for selector in ["theme-editor-apply", "theme-editor-restore"] {
        let button = vcx.debug_bounds(selector).expect("disabled action remains visible");
        vcx.simulate_click(button.center(), Modifiers::none());
    }
    vcx.simulate_keystrokes("tab space enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty(), "disabled tokens and actions are inert"));
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());
    let tree: Value = serde_json::from_str(
        &vcx.update(|window, _| window.debug_a11y_tree_json().expect("a11y tree")),
    )
    .expect("a11y JSON");
    for label in ["Apply theme", "Back to Ely’s theme"] {
        assert!(
            tree["nodes"].as_object().expect("a11y nodes").values().any(|node| {
                node["aria"]["label"] == label && node["aria"]["disabled"] == true
            }),
            "disabled {label} has native accessibility semantics"
        );
    }
}
