use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "account-profile-factor-disabled",
        "root": {"id": "account", "type": "basic/stack", "props": {"horizontal": false},
            "children": [
                {"id": "profile-card", "type": "account/ProfileCard", "props": {
                    "disabled": disabled,
                    "displayName": "Avery Stone",
                    "options": [
                        {"label": "Message", "value": "message"},
                        {"label": "View profile", "value": "view-profile"}
                    ]
                }},
                {"id": "factor", "type": "account/TwoFactorInput", "props": {"disabled": disabled}}
            ]
        }
    }))
    .expect("valid account disabled screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx).unwrap();
        })
    });
    vcx.run_until_parked();
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn assert_disabled_a11y(vcx: &mut gpui::VisualTestContext, label: &str) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("active accessibility tree")
    }))
    .expect("valid accessibility tree");
    assert!(
        tree["nodes"].as_object().expect("accessibility nodes").values().any(|node| {
            node["aria"]["label"] == label && node["aria"]["disabled"] == true
        }),
        "{label} must expose disabled accessibility state"
    );
}

#[gpui::test]
fn disabled_profile_actions_and_two_factor_controls_are_inert_then_reenable_once(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, true);
    for selector in [
        "account-profile-card-action-0",
        "account-profile-card-action-1",
        "two-factor-code",
        "two-factor-recovery",
    ] {
        click(vcx, selector);
    }
    vcx.simulate_keystrokes("tab 1 2 3 4 5 6 enter space");
    vcx.run_until_parked();
    assert!(
        vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none(),
        "disabled ProfileCard and TwoFactorInput controls are not tab stops"
    );
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    for label in [
        "Message",
        "View profile",
        "Authentication code",
        "Use a recovery code",
    ] {
        assert_disabled_a11y(vcx, label);
    }

    load(&view, vcx, false);
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "account-profile-card-action-0");
    vcx.read_entity(&view, |view, _| {
        let events = &view.events()[before..];
        assert_eq!(events.len(), 1, "enabled profile action emits once");
        assert_eq!(events[0].node_id, "profile-card");
        assert_eq!(events[0].event, "click");
        assert_eq!(events[0].value, json!("message"));
    });

    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "two-factor-code");
    vcx.simulate_keystrokes("1 2 3 4 5 6");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let events = &view.events()[before..];
        assert_eq!(events.len(), 1, "enabled six-digit code emits once");
        assert_eq!(events[0].node_id, "factor");
        assert_eq!(events[0].event, "change");
        assert_eq!(events[0].value, json!("123456"));
    });

    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "two-factor-recovery");
    vcx.read_entity(&view, |view, _| {
        let events = &view.events()[before..];
        assert_eq!(events.len(), 1, "enabled recovery action emits once");
        assert_eq!(events[0].node_id, "factor");
        assert_eq!(events[0].event, "ely:action");
        assert_eq!(events[0].value, json!("recovery-code"));
    });
}
