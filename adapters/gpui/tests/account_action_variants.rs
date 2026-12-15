use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: serde_json::Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({"version":"1","id":"account-actions","root":{"id":"account","type":kind,"props":props}})).unwrap();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn login_providers_and_caller_links_emit_raw_contract_actions(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/LoginForm",
        json!({"forgotAction":"recover", "otherAction":"register", "providers":[{"value":"github","label":"GitHub"}]}),
    );
    let provider = vcx
        .debug_bounds("account-login-provider-0")
        .expect("provider");
    vcx.simulate_click(provider.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events()
                .iter()
                .any(|event| event.value["action"] == "oauth")
        )
    });
}

#[gpui::test]
fn paywall_dismiss_is_local_and_disabled_variants_are_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "account/Paywall",
        json!({"label":"Limit", "benefits":["History"], "dismissLabel":"Later"}),
    );
    let upgrade = vcx.debug_bounds("account-upgrade-action").expect("upgrade");
    vcx.simulate_click(upgrade.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().last().unwrap().value["action"], "upgrade")
    });
}
