use ely_gpui_component::{
    init_for_tests,
    lists::{ListItem, SelectableList},
};
use gpui::{
    AppContext, Context, IntoElement, Modifiers, Render, Styled, TestAppContext, Window, px, size,
};
use serde_json::Value;

struct NativeList {
    disabled: bool,
    selections: Vec<Vec<String>>,
    activations: Vec<String>,
}

impl Render for NativeList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (selected, activated) = (cx.entity(), cx.entity());
        SelectableList::new("native-disabled-list")
            .disabled(self.disabled)
            .row("one", ListItem::new("native-row-one", "One"))
            .row("two", ListItem::new("native-row-two", "Two"))
            .on_change(move |keys, _, cx| {
                selected.update(cx, |list, _| {
                    list.selections.push(keys.iter().map(ToString::to_string).collect())
                })
            })
            .on_activate(move |key, _, cx| {
                activated.update(cx, |list, _| list.activations.push(key.to_string()))
            })
            .w(px(240.))
            .h(px(160.))
    }
}

fn settle(vcx: &mut gpui::VisualTestContext) {
    vcx.run_until_parked();
}

fn tree(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("native list accessibility tree")
    }))
    .expect("valid native list accessibility JSON")
}

fn labelled_rows(tree: &Value) -> Vec<(u64, Option<bool>, Vec<String>)> {
    let mut rows: Vec<_> = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter_map(|node| {
            matches!(node["aria"]["label"].as_str(), Some("One" | "Two")).then(|| {
                (
                    node["accesskit_id"]
                        .as_str()
                        .expect("accessibility node id")
                        .parse()
                        .expect("numeric accessibility node id"),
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
        })
        .collect();
    rows.sort_by_key(|(id, _, _)| *id);
    rows
}

fn has_focus_action(tree: &Value) -> bool {
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter_map(|node| node["aria"]["on_action"].as_array())
        .flatten()
        .filter_map(Value::as_str)
        .any(|action| action == "Focus")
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
    settle(vcx);
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    settle(vcx);
}

fn enter(vcx: &mut gpui::VisualTestContext) {
    vcx.simulate_keystrokes("enter");
    vcx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").expect("valid Enter keystroke"),
    });
    settle(vcx);
}

#[gpui::test]
fn native_selectable_list_disables_rows_focus_and_actions_then_reenables(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| NativeList {
        disabled: false,
        selections: Vec::new(),
        activations: Vec::new(),
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    settle(vcx);

    assert!(vcx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx).is_some()
    }));
    view.update(vcx, |list, cx| {
        list.disabled = true;
        cx.notify();
    });
    settle(vcx);

    assert!(
        vcx.update(|window, cx| window.focused(cx).is_none()),
        "disabling the same list entity clears retained focus"
    );
    let disabled_tree = tree(vcx);
    let rows = labelled_rows(&disabled_tree);
    assert_eq!(rows.len(), 2, "both disabled rows remain in the AX tree");
    assert!(
        !has_focus_action(&disabled_tree),
        "disabled list must not expose an AX Focus action"
    );
    assert!(
        rows.iter()
            .all(|(_, disabled, actions)| *disabled == Some(true) && !actions.iter().any(|a| a == "Focus")),
        "each disabled row must be AX-disabled without Focus: {rows:?}"
    );
    for (id, _, _) in &rows {
        ax_click(vcx, *id);
    }
    click(vcx, "list-item-Two");
    vcx.simulate_keystrokes("tab space");
    enter(vcx);
    settle(vcx);
    assert!(vcx.update(|window, cx| window.focused(cx).is_none()));
    view.read_with(vcx, |list, _| {
        assert!(list.selections.is_empty(), "disabled AX, pointer, and key paths do not select");
        assert!(list.activations.is_empty(), "disabled AX, pointer, and key paths do not activate");
    });

    view.update(vcx, |list, cx| {
        list.disabled = false;
        cx.notify();
    });
    settle(vcx);
    click(vcx, "list-item-Two");
    enter(vcx);
    view.read_with(vcx, |list, _| {
        assert_eq!(list.selections, vec![vec!["two".to_string()]]);
        assert_eq!(list.activations, vec!["two".to_string()]);
    });
}
