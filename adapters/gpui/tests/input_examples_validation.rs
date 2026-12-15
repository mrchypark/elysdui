use ely_gpui_component::init_for_tests;
use elysdui_gpui::{
    catalogue::CatalogueView,
    dashboard::{Screen, ScreenNode},
};
use gpui::{AppContext, TestAppContext};
use serde_json::{Value, json};

fn screen(root: Value) -> Screen {
    serde_json::from_value(json!({"version":"1", "id":"input-examples", "root":root}))
        .expect("valid source screen")
}

fn input_examples(props: Value) -> Value {
    json!({"id":"samples", "type":"forms/Input", "props":props})
}

#[gpui::test]
fn input_examples_keep_their_own_string_max_label_and_dense_props(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let source = screen(input_examples(json!({
        "name":"shared", "label":"parent label", "dense":false,
        "examples":[
            {"value":"zero", "max":"", "label":"Zero", "dense":true},
            {"value":"letter", "max":"a", "label":"Letter", "dense":false},
            {"value":"accent", "max":"é", "label":"Accent", "dense":true},
            {"value":"emoji", "max":"😀", "label":"Emoji", "dense":false}
        ]
    })));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
    });

    vcx.read_entity(&view, |view, _| {
        let expanded = &view.screen().expect("expanded screen").root;
        assert_eq!(expanded.node_type, "layout/Stack");
        for (index, (maximum, label, dense)) in [
            ("", "Zero", true),
            ("a", "Letter", false),
            ("é", "Accent", true),
            ("😀", "Emoji", false),
        ]
        .into_iter()
        .enumerate()
        {
            let child = &expanded.children[index];
            assert_eq!(child.id, format!("samples-example-{index}"));
            assert_eq!(child.props["name"], "shared");
            assert_eq!(child.props["max"], maximum);
            assert_eq!(child.props["label"], label);
            assert_eq!(child.props["dense"], dense);
        }
    });
}

#[gpui::test]
fn input_examples_keep_public_and_item_contracts_strict(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    for props in [
        json!({"max":"a"}),
        json!({"unknownRoot":true}),
        json!({"examples":[{"unknownItem":true}]}),
    ] {
        let source = screen(input_examples(props));
        vcx.update(|window, cx| {
            assert!(
                view.update(cx, |view, cx| view.load_screen(source, window, cx))
                    .is_err(),
                "invalid public or example-item contract must reject before expansion"
            );
        });
    }
}

#[gpui::test]
fn input_examples_recheck_generated_ids_and_node_limit(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let duplicate = screen(json!({"id":"root", "type":"layout/Stack", "children":[
        input_examples(json!({"examples":[{"value":"one"}]})),
        {"id":"samples-example-0", "type":"forms/Input", "props":{"name":"other"}}
    ]}));
    vcx.update(|window, cx| {
        assert!(
            view.update(cx, |view, cx| view.load_screen(duplicate, window, cx))
                .is_err()
        );
    });

    let mut children = vec![input_examples(json!({"examples":[{"value":"one"}]}))];
    children.extend((0..998).map(|index| {
        json!({
            "id":format!("filler-{index}"), "type":"region"
        })
    }));
    let oversized = screen(json!({"id":"root", "type":"layout/Stack", "children":children}));
    vcx.update(|window, cx| {
        assert!(
            view.update(cx, |view, cx| view.load_screen(oversized, window, cx))
                .is_err()
        );
    });
}

fn event_screen() -> Screen {
    screen(json!({"id":"root", "type":"layout/Stack", "children":[
        {
            "id":"samples", "type":"forms/Input",
            "event":{"on":"change", "action":"save", "target":"result"},
            "props":{"name":"shared", "examples":[{"value":"one"},{"value":"two"}]}
        },
        {"id":"result", "type":"region"}
    ]}))
}

fn replacement(children: Value) -> ScreenNode {
    serde_json::from_value(json!({"id":"result", "type":"region", "children":children}))
        .expect("valid action replacement")
}

#[gpui::test]
fn input_examples_keep_repeated_names_events_and_action_response_validation(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(event_screen(), window, cx).unwrap();
            view.set_text("samples-example-0", "edited", cx);
            assert_eq!(view.value("samples-example-0"), Some(&json!("edited")));
            assert_eq!(view.value("samples-example-1"), Some(&json!("two")));
            let samples = &view.screen().unwrap().root.children[0];
            assert_eq!(samples.children[0].props["name"], "shared");
            assert_eq!(samples.children[1].props["name"], "shared");
            let request = view.drain_actions().pop().expect("generated input change action");
            assert_eq!(request.node_id, "samples-example-0");
            assert_eq!(request.target, "result");

            let mut incoming = input_examples(json!({"examples":[{"value":"one"}]}));
            incoming["id"] = json!("response-samples");
            let duplicate = replacement(json!([
                incoming,
                {"id":"response-samples-example-0", "type":"forms/Input", "props":{"name":"other"}}
            ]));
            let error = view.apply_action_response(&request, duplicate, window, cx).unwrap_err();
            assert!(error.message.contains("response-samples-example-0"));

            let mut incoming = input_examples(json!({"name":"returned", "examples":[{"max":"a", "label":"Returned", "dense":true}]}));
            incoming["id"] = json!("returned-samples");
            let valid = replacement(json!([incoming]));
            assert!(view.apply_action_response(&request, valid, window, cx).unwrap());
            let returned = &view.screen().unwrap().root.children[1].children[0].children[0];
            assert_eq!(returned.props["name"], "returned");
            assert_eq!(returned.props["max"], "a");
            assert_eq!(returned.props["label"], "Returned");
            assert_eq!(returned.props["dense"], true);
        })
    });
}
