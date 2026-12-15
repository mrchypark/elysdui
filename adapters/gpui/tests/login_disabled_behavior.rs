use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

#[gpui::test]
fn disabled_login_form_has_no_actionable_child_controls(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "disabled-login",
        "root": {
            "id": "login",
            "type": "account/LoginForm",
            "props": {
                "disabled": true,
                "forgotAction": "recover",
                "otherAction": "register",
                "providers": [{"label": "GitHub", "value": "github"}]
            }
        }
    }))
    .expect("valid disabled login screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();

    let provider = vcx
        .debug_bounds("account-login-provider-0")
        .expect("disabled provider remains visible");
    vcx.simulate_click(provider.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("run with GPUI_A11Y_ACTIVE=1")
    }))
    .expect("valid accessibility JSON");
    for label in ["GitHub", "Keep me signed in", "Forgot password?", "Sign up"] {
        let controls: Vec<&Value> = tree["nodes"]
            .as_object()
            .expect("nodes object")
            .values()
            .map(|node| &node["aria"])
            .filter(|aria| aria["label"] == label)
            .collect();
        assert!(
            !controls.is_empty(),
            "disabled LoginForm keeps {label:?} visible"
        );
        assert!(
            controls.iter().all(|aria| aria["disabled"] == true),
            "disabled LoginForm child {label:?} must expose disabled semantics: {controls:?}"
        );
    }
    for label in ["Email", "Password", "Show password"] {
        for aria in tree["nodes"]
            .as_object()
            .expect("nodes object")
            .values()
            .map(|node| &node["aria"])
            .filter(|aria| aria["label"] == label)
        {
            assert_eq!(
                aria["disabled"],
                json!(true),
                "disabled LoginForm child {label:?} must expose disabled semantics"
            );
        }
    }
}

#[gpui::test]
fn login_provider_keeps_its_complete_name_at_maximum_phone_font(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"provider-layout", "root":{"id":"login", "type":"account/LoginForm",
        "props":{"providers":[{"label":"Continue with GitHub", "value":"github"}]}}
    })).unwrap();
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.)); CatalogueView::new()
    });
    vcx.simulate_resize(size(px(327.), px(1600.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    let provider = vcx.debug_bounds("account-login-provider-0").unwrap();
    assert!(provider.left() >= px(0.) && provider.right() <= px(327.));
    assert!(provider.size.height > px(120.), "actual LoginForm provider must wrap its complete label: {provider:?}");
}
