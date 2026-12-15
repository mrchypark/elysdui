use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(kind: &str, disabled: bool) -> Screen {
    let props = match kind {
        "messaging/StatusSetter" => json!({
            "disabled": disabled,
            "value": "Working",
            "emoji": "💬",
            "clearAfter": "Today",
            "suggestions": [{"emoji":"🏖️", "label":"Away", "clearAfter":"Today"}]
        }),
        "mail/MailComposer" => json!({
            "disabled": disabled,
            "to": "ada@example.com",
            "subject": "Status",
            "contacts": [{"label":"Ben", "email":"ben@example.com"}],
            "files": [{"value":"brief", "name":"brief.pdf", "size":"1 KB"}]
        }),
        _ => unreachable!("covered commerce/messaging control"),
    };
    serde_json::from_value(json!({
        "version":"1", "id":"messaging-mail-disabled",
        "root":{"id":"control", "type":kind, "props":props}
    }))
    .expect("valid disabled fixture")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, kind: &str, disabled: bool) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(kind, disabled), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn a11y(vcx: &mut gpui::VisualTestContext, label: &str) -> (u64, Option<bool>, Vec<String>) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().expect("a11y tree")))
        .expect("a11y JSON");
    tree["nodes"].as_object().expect("a11y nodes").values().find_map(|node| {
        let aria = &node["aria"];
        (aria["label"] == label).then(|| (
            node["accesskit_id"].as_str().expect("accesskit ID").parse().expect("numeric accesskit ID"),
            aria["disabled"].as_bool(),
            aria["on_action"].as_array().into_iter().flatten().filter_map(Value::as_str).map(ToOwned::to_owned).collect(),
        ))
    }).unwrap_or_else(|| panic!("accessible {label:?} control"))
}

fn ax_click(vcx: &mut gpui::VisualTestContext, accesskit_id: u64) {
    vcx.update(|window, cx| {
        window.simulate_a11y_action(
            gpui::accesskit::ActionRequest {
                action: gpui::AccessibleAction::Click,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: gpui::accesskit::NodeId(accesskit_id),
                data: None,
            },
            cx,
        );
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn status_and_mail_root_disabled_keep_internal_controls_inert_then_reenable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind, label) in [
        ("messaging/StatusSetter", "Clear status"),
        ("mail/MailComposer", "Cc Bcc"),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));
        load(&view, vcx, kind, true);
        let (accesskit_id, disabled, actions) = a11y(vcx, label);
        assert_eq!(disabled, Some(true), "{kind} {label} reports disabled");
        assert!(!actions.iter().any(|action| action == "Click" || action == "Focus"));
        let before = vcx.read_entity(&view, |view, _| view.events().len());
        ax_click(vcx, accesskit_id);
        vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), before, "{kind} is inert"));
        if kind == "mail/MailComposer" {
            assert!(vcx.debug_bounds("composer-Cc").is_none(), "disabled Cc Bcc does not add fields");
        }

        load(&view, vcx, kind, false);
        let (accesskit_id, disabled, actions) = a11y(vcx, label);
        assert_eq!(disabled, Some(false), "{kind} {label} reports enabled");
        assert!(actions.iter().any(|action| action == "Click"));
        let enabled_before = vcx.read_entity(&view, |view, _| view.events().len());
        ax_click(vcx, accesskit_id);
        if kind == "mail/MailComposer" {
            assert!(vcx.debug_bounds("composer-Cc").is_some(), "enabled Cc Bcc adds Cc");
        } else {
            vcx.read_entity(&view, |view, _| {
                let events = &view.events()[enabled_before..];
                assert_eq!(events.len(), 1, "{kind} emits once when enabled");
                assert_eq!(events[0].event, "ely:action");
            });
        }
    }
}

#[gpui::test]
fn disabled_mail_attachment_remove_stays_visible_and_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, "mail/MailComposer", true);
    assert!(vcx.debug_bounds("attachment-remove-brief").is_some(), "disabled Remove remains visible");
    let (accesskit_id, disabled, actions) = a11y(vcx, "Remove");
    assert_eq!(disabled, Some(true));
    assert!(!actions.iter().any(|action| action == "Click" || action == "Focus"));
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "attachment-remove-brief");
    ax_click(vcx, accesskit_id);
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), before));

    load(&view, vcx, "mail/MailComposer", false);
    let (_accesskit_id, disabled, actions) = a11y(vcx, "Remove");
    assert_eq!(disabled, Some(false));
    assert!(actions.iter().any(|action| action == "Click"));
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "attachment-remove-brief");
    vcx.read_entity(&view, |view, _| {
        let events = &view.events()[before..];
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event, "ely:action");
    });
}
