use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn load(cx: &mut TestAppContext) -> (gpui::Entity<CatalogueView>, &mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "communication-caller-data",
        "root": {
            "id": "root",
            "type": "basic/stack",
            "children": [
                {
                    "id": "checkpoints",
                    "type": "agent/CheckpointList",
                    "props": {"items":null,"checkpoints": [
                        {"value":"checkpoint-fixed","label":"Fixed the dark lift","time":"2m ago","files":3,"current":true},
                        {"value":"checkpoint-tests","label":"Ran the tests","time":"9m ago","files":2},
                        {"value":"checkpoint-contrast","label":"Measured contrast","time":"32m ago","files":0}
                    ]}
                },
                {
                    "id": "memory",
                    "type": "agent/MemoryPanel",
                    "props": {"items": [
                        {"value":"memory-tone","content":"Prefers plain words","source":"Design review","time":"3 days ago"},
                        {"value":"memory-lift","content":"Dark themes lift accents","source":"Lift review","time":"5 hours ago"}
                    ]}
                },
                {
                    "id": "conversations",
                    "type": "chat/ConversationList",
                    "props": {"sections": [
                        {"label":"Pinned","items":[{"value":"lift","label":"Color and lift","pinned":true,"time":"Now","active":true}]},
                        {"label":"Today","items":[{"value":"shades","label":"Shades and surfaces","time":"09:30"}]},
                        {"label":"Yesterday","items":[{"value":"contrast","label":"Contrast notes","time":"Yesterday"}]}
                    ]}
                },
                {
                    "id": "prompt",
                    "type": "chat/PromptInput",
                    "props": {"attachments": [
                        {"value":"report","name":"audit.pdf","content":"184 KB"},
                        {"value":"archive","name":"logs.zip","content":"482 KB"}
                    ]}
                },
                {
                    "id": "thread",
                    "type": "messaging/ThreadPanel",
                    "props": {"count":3,"lastReply":"2 hours ago","repliers":[{"label":"Ana"}]}
                }
            ]
        }
    }))
    .expect("valid communication caller-data fixture");

    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn a11y(vcx: &mut gpui::VisualTestContext) -> serde_json::Value {
    serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
        .expect("valid accessibility JSON")
}

#[gpui::test]
fn communication_components_keep_caller_metadata_and_checkpoint_identity(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load(cx);
    let a11y = a11y(vcx);

    let nodes = a11y["nodes"]
        .as_object()
        .expect("accessibility nodes");
    let buttons: Vec<_> = nodes
        .values()
        .filter(|node| node["aria"]["role"] == "Button")
        .collect();
    let button_labels: Vec<_> = buttons
        .iter()
        .filter_map(|node| node["aria"]["label"].as_str())
        .collect();

    // CheckpointList renders one rewind control per non-current checkpoint.
    assert_eq!(
        button_labels.iter().filter(|label| **label == "Rewind to here").count(),
        2,
        "checkpoint history keeps both rewindable caller entries"
    );
    let rewind_ids: Vec<_> = buttons
        .iter()
        .filter(|node| node["aria"]["label"] == "Rewind to here")
        .filter_map(|node| node["element_id"].as_str())
        .collect();
    assert!(
        rewind_ids.iter().any(|id| id.contains("\"rewind-2\""))
            && rewind_ids.iter().any(|id| id.contains("\"rewind-1\"")),
        "rewind controls keep their caller checkpoint positions"
    );

    // MemoryPanel renders both caller memories as forget controls with raw keys.
    let forget_ids: Vec<_> = buttons
        .iter()
        .filter(|node| node["aria"]["label"] == "Forget")
        .filter_map(|node| node["element_id"].as_str())
        .collect();
    assert_eq!(forget_ids.len(), 2, "both caller memories stay reachable");
    assert!(
        forget_ids.iter().any(|id| id.contains("forget-memory-tone"))
            && forget_ids.iter().any(|id| id.contains("forget-memory-lift")),
        "forget controls keep the caller memory keys"
    );
    assert!(
        button_labels.contains(&"Remember"),
        "the memory field keeps its add control"
    );

    // ConversationList renders every caller conversation.
    assert_eq!(
        button_labels.iter().filter(|label| **label == "Conversation actions").count(),
        3,
        "all three caller conversations render"
    );

    // PromptInput keeps its send control.
    assert!(
        button_labels.contains(&"Send"),
        "the prompt keeps its send control"
    );

    click(vcx, "checkpoint-rewind-2");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().last().map(|event| &event.value),
            Some(&json!({"rewind":"checkpoint-contrast"})),
            "the first reversed checkpoint control preserves its raw caller key"
        );
    });
}


fn load_thread(cx: &mut TestAppContext) -> (gpui::Entity<CatalogueView>, &mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "thread-panel",
        "root": {
            "id": "thread",
            "type": "messaging/MessageThread",
            "props": {
                "count": 3,
                "chat": "# design",
                "lastReply": "2 hours ago",
                "repliers": [{"label": "Ana"}],
                "label": "Reply",
                "placeholder": "Reply...",
                "root": {"author": "Chloe", "content": "Pinned the brief", "time": "09:34"},
                "items": [
                    {"author": "Ana", "content": "By the south windows", "time": "09:40"},
                    {"author": "Ben", "content": "Agreed", "time": "10:12"}
                ]
            }
        }
    }))
    .expect("valid thread screen");
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(1180.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn message_thread_panel_is_open_by_default_and_toggles_from_the_summary(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load_thread(cx);

    let summary = vcx
        .debug_bounds("message-thread")
        .expect("thread summary");
    vcx.debug_bounds("thread-panel")
        .expect("an absent open prop keeps the caller thread panel visible");

    let tree = a11y(vcx);
    let composer_named = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .any(|node| node["aria"]["label"] == "Reply" && node["aria"]["role"] == "TextInput");
    assert!(composer_named, "the caller label names the reply field");
    assert!(
        tree.to_string().contains("Send"),
        "the open panel keeps its reply submit control"
    );

    vcx.simulate_click(summary.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("thread-panel").is_none(),
        "clicking the summary closes the panel"
    );
    vcx.read_entity(&view, |view, _| {
        let values: Vec<_> = view.events().iter().map(|event| event.value.clone()).collect();
        assert!(values.contains(&json!("open-thread")), "the caller open action is emitted");
        assert!(values.contains(&json!(false)), "the panel reports its closed state");
    });

    let summary = vcx.debug_bounds("message-thread").expect("thread summary");
    vcx.simulate_click(summary.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.debug_bounds("thread-panel")
        .expect("clicking the summary again reopens the panel");
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().iter().any(|event| event.value == json!(true)),
            "the panel reports its open state"
        );
    });
}
