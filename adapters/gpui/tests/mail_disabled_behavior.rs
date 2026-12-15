use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(kind: &str, disabled: bool) -> Screen {
    let props = match kind {
        "mail/MailboxList" => json!({
            "disabled": disabled,
            "value": "inbox",
            "sections": [{"label":"Mailboxes", "items":[
                {"value":"inbox", "label":"Inbox"},
                {"value":"archive", "label":"Archive"}
            ]}]
        }),
        "mail/MailList" => json!({
            "disabled": disabled,
            "items": [
                {"value":"one", "label":"Ada", "title":"Review", "selected":true, "starred":true},
                {"value":"two", "label":"Ben", "title":"Samples"}
            ]
        }),
        "mail/MailReader" => json!({
            "disabled": disabled,
            "value":"review", "subject":"Review", "from":"Ada", "to":"Ben", "content":"Read this.",
            "files":[{"value":"brief", "name":"brief.pdf", "size":"1 KB"}]
        }),
        "mail/MailThreadView" => json!({
            "disabled": disabled,
            "subject":"Review", "items":[
                {"value":"first", "label":"Ada", "content":"First", "snippet":"First"},
                {"value":"last", "label":"Ben", "content":"Last"}
            ]
        }),
        "mail/SnoozePicker" => json!({"disabled": disabled, "value":"review"}),
        _ => unreachable!("mail controls under test"),
    };
    serde_json::from_value(json!({
        "version":"1", "id":"mail-disabled",
        "root":{"id":"control", "type":kind, "props":props}
    }))
    .expect("valid mail fixture")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    kind: &str,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(kind, disabled), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn labelled(vcx: &mut gpui::VisualTestContext, label: &str) -> Vec<(u64, Option<bool>, Vec<String>)> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("mail accessibility tree")
    }))
    .expect("valid mail accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter(|node| node["aria"]["label"] == label)
        .map(|node| {
            (
                node["accesskit_id"]
                    .as_str()
                    .expect("accesskit id")
                    .parse()
                    .expect("numeric accesskit id"),
                node["aria"]["disabled"].as_bool(),
                node["aria"]["on_action"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect(),
            )
        })
        .collect()
}

fn ax_click(vcx: &mut gpui::VisualTestContext, id: u64) {
    vcx.update(|window, cx| {
        window.simulate_a11y_action(
            gpui::accesskit::ActionRequest {
                action: gpui::AccessibleAction::Click,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: gpui::accesskit::NodeId(id),
                data: None,
            },
            cx,
        );
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn mail_root_disabled_marks_every_visible_control_inert_then_reenables(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for (kind, label) in [
        ("mail/MailboxList", "Inbox"),
        ("mail/MailList", "Ada"),
        ("mail/MailReader", "Reply"),
        ("mail/MailThreadView", "Reply"),
        ("mail/SnoozePicker", "Snooze"),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));
        load(&view, vcx, kind, true);
        let controls = labelled(vcx, label);
        assert!(!controls.is_empty(), "{kind} exposes {label}");
        assert!(controls.iter().all(|(_, disabled, actions)| {
            *disabled == Some(true)
                && !actions.iter().any(|action| action == "Click" || action == "Focus")
        }), "{kind} disabled AX controls: {controls:?}");
        let before = vcx.read_entity(&view, |view, _| view.events().len());
        for (id, _, _) in controls {
            ax_click(vcx, id);
        }
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.events().len(), before, "{kind} ignores disabled AX clicks")
        });

        load(&view, vcx, kind, false);
        let controls = labelled(vcx, label);
        assert!(!controls.is_empty(), "{kind} retains {label} when enabled");
        assert!(controls.iter().all(|(_, disabled, actions)| {
            *disabled == Some(false) && actions.iter().any(|action| action == "Click")
        }), "{kind} enabled AX controls: {controls:?}");
        if kind == "mail/MailboxList" {
            assert!(vcx.update(|window, cx| {
                window.focus_next(cx);
                window.focused(cx).is_some()
            }), "enabled mailbox list takes focus");
            load(&view, vcx, kind, true);
            assert!(vcx.update(|window, cx| window.focused(cx).is_none()),
                "disabling a focused mailbox list clears retained focus");
        }
    }
}

#[gpui::test]
fn disabled_mail_star_fold_and_snooze_overlay_stay_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, "mail/MailList", true);
    let stars = labelled(vcx, "Unstar");
    assert_eq!(stars.len(), 1, "disabled star remains accessible");
    assert_eq!(stars[0].1, Some(true));
    assert!(!stars[0].2.iter().any(|action| action == "Click" || action == "Focus"));
    let star = vcx.debug_bounds("star one").expect("disabled star remains visible");
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    vcx.simulate_click(star.center(), Modifiers::none());
    vcx.run_until_parked();
    ax_click(vcx, stars[0].0);
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), before));

    load(&view, vcx, "mail/MailList", false);
    let stars = labelled(vcx, "Unstar");
    assert_eq!(stars.len(), 1, "enabled star remains accessible");
    assert_eq!(stars[0].1, Some(false));
    assert!(stars[0].2.iter().any(|action| action == "Click"));
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    ax_click(vcx, stars[0].0);
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events()[before].event, "ely:action", "enabled star emits its action")
    });

    load(&view, vcx, "mail/MailThreadView", true);
    let fold = vcx.debug_bounds("fold first").expect("disabled fold remains visible");
    vcx.simulate_click(fold.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("letter first").is_none(), "disabled fold stays closed");

    load(&view, vcx, "mail/SnoozePicker", false);
    let snooze = labelled(vcx, "Snooze");
    ax_click(vcx, snooze.first().expect("enabled Snooze").0);
    let pick = labelled(vcx, "Pick a time…");
    ax_click(vcx, pick.first().expect("custom-time menu item").0);
    assert!(vcx.debug_bounds("time-dialog").is_some(), "custom time dialog opens while enabled");
    load(&view, vcx, "mail/SnoozePicker", true);
    assert!(vcx.debug_bounds("time-dialog").is_none(), "disabling closes a custom time dialog");
}
