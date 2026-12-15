use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::{Value, json};

#[gpui::test]
fn disabled_account_children_expose_disabled_semantics(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "disabled-account-children",
        "root": {
            "id": "account",
            "type": "basic/stack",
            "props": {"horizontal": false},
            "children": [
                {
                    "id": "signup",
                    "type": "account/SignupForm",
                    "props": {"disabled": true, "termsLabel": "Accept terms", "otherAction": "sign-in"}
                },
                {
                    "id": "sessions",
                    "type": "account/SessionList",
                    "props": {
                        "disabled": true,
                        "othersAction": "sign-out-others",
                        "items": [
                            {"value": "current", "label": "This Mac", "current": true},
                            {"value": "other", "label": "Other Mac"}
                        ]
                    }
                },
                {
                    "id": "team",
                    "type": "account/TeamMemberTable",
                    "props": {
                        "disabled": true,
                        "options": [{"label": "Member", "value": "member"}],
                        "items": [{"value": "member-1", "label": "Ada", "email": "ada@example.com"}]
                    }
                },
                {
                    "id": "invitations",
                    "type": "account/InvitationList",
                    "props": {
                        "disabled": true,
                        "fields": [{"name": "role", "type": "select", "options": [{"label": "Member", "value": "member"}]}],
                        "items": [{"value": "invite-1", "email": "grace@example.com"}]
                    }
                }
            ]
        }
    }))
    .expect("valid disabled account screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();

    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("run with GPUI_A11Y_ACTIVE=1")
    }))
    .expect("valid accessibility JSON");
    let controls: Vec<&Value> = tree["nodes"]
        .as_object()
        .expect("nodes object")
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| matches!(aria["role"].as_str(), Some("TextInput" | "Button" | "CheckBox" | "Link" | "ComboBox")))
        .collect();

    for label in [
        "Your name",
        "name@example.com",
        "A new password",
        "Accept terms",
        "Create account",
        "Sign in",
        "Sign out",
        "Sign out of all other devices",
        "Remove",
        "Resend",
        "Revoke",
        "Invite",
    ] {
        let matches: Vec<_> = controls
            .iter()
            .copied()
            .filter(|aria| aria["label"] == label)
            .collect();
        assert!(
            !matches.is_empty(),
            "disabled child {label:?} remains visible"
        );
        assert!(
            matches.iter().all(|aria| aria["disabled"] == true),
            "disabled child {label:?} must expose disabled semantics: {matches:?}"
        );
    }

    let roles: Vec<_> = controls
        .iter()
        .copied()
        .filter(|aria| aria["role"] == "ComboBox")
        .collect();
    assert!(roles.len() >= 2, "team and invitation roles remain visible");
    assert!(
        roles.iter().all(|aria| aria["disabled"] == true),
        "disabled role selectors must expose disabled semantics: {roles:?}"
    );
}
