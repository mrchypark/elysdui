use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, Modifiers, TestAppContext};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    id: &str,
    child: serde_json::Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": id,
        "root": {"id": "root", "type": "layout/Stack", "children": [child]}
    }))
    .expect("valid caller-data screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(640.), px(480.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn a11y(vcx: &mut gpui::VisualTestContext) -> serde_json::Value {
    serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
        .expect("valid accessibility JSON")
}

#[gpui::test]
fn tag_input_preserves_string_and_array_caller_values_and_honors_disabled_state(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for (id, value, chips) in [
        ("tags-string", json!("rust, gpui"), ["rust", "gpui"]),
        ("tags-comma", json!("alpha,beta"), ["alpha", "beta"]),
    ] {
        let (view, vcx) = load(
            cx,
            id,
            json!({
                "id":"tags", "type":"forms/TagInput",
                "props":{"name":"tags", "label":"Caller tags", "placeholder":"Add caller tag", "value":value.clone()}
            }),
        );
        let accessibility = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap());
        assert!(
            accessibility.contains("Caller tags"),
            "{id} keeps its caller label as the input name"
        );
        for chip in chips {
            assert!(
                accessibility.contains(&format!("Remove {chip}")),
                "{id} renders the initial tag {chip}"
            );
        }
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.value("tags"), Some(&value))
        });
    }

    let (view, vcx) = load(
        cx,
        "tags-disabled",
        json!({
            "id":"tags", "type":"forms/TagInput",
            "props":{"name":"tags", "label":"Caller tags", "placeholder":"Add caller tag", "value":"rust", "disabled":true}
        }),
    );
    let tree = a11y(vcx);
    let input = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find(|node| node["aria"]["label"] == "Caller tags")
        .expect("labelled tag input");
    assert_eq!(input["aria"]["disabled"], true, "disabled tag input is inert");
    let bounds = vcx.debug_bounds("tag-input cat-node-1-0-tags").expect("tag input");
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.simulate_input("gpui");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("tags"), Some(&json!("rust")));
        assert!(view.events().is_empty());
    });

    let (_, vcx) = load(
        cx,
        "tags-placeholder-name",
        json!({
            "id":"tags", "type":"forms/TagInput",
            "props":{"name":"tags", "placeholder":"Add caller tag", "value":"rust"}
        }),
    );
    let tree = a11y(vcx);
    assert!(
        tree["nodes"]
            .as_object()
            .expect("accessibility nodes")
            .values()
            .any(|node| node["aria"]["label"] == "Add caller tag"),
        "the placeholder names the input when the caller gives no label"
    );
}

#[gpui::test]
fn autocomplete_wraps_the_caller_label_without_changing_its_controlled_value(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "autocomplete-label",
        json!({
            "id":"city", "type":"forms/Autocomplete",
            "props":{
                "name":"city", "label":"City", "value":"ber", "placeholder":"Search cities",
                "options":[{"label":"Berlin", "value":"ber"}, {"label":"Lisbon", "value":"lis"}]
            }
        }),
    );
    let accessibility = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(accessibility.contains("City"), "caller label is rendered");
    let input = vcx.debug_bounds("input-root").expect("autocomplete input");
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("oslo");
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("city"), Some(&json!("oslo")));
        assert_eq!(
            view.events().last().expect("autocomplete change").value,
            json!("oslo")
        );
    });
}

#[gpui::test]
fn input_group_keeps_its_caller_value_and_suffix_visible(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (_, vcx) = load(
        cx,
        "input-group-visibility",
        json!({
            "id":"host", "type":"forms/InputGroup",
            "props":{
                "name":"caller_value", "label":"Text addons", "value":"ely.dev",
                "placeholder":"Type a host", "prefix":"@", "suffix":".com"
            }
        }),
    );
    let tree = a11y(vcx);
    let encoded = tree.to_string();
    assert!(encoded.contains("ely.dev"), "caller value stays visible: {encoded}");
    assert!(encoded.contains(".com"), "suffix stays visible: {encoded}");
    let group = vcx.debug_bounds("group-root").expect("input group");
    let text = vcx.debug_bounds("text-input").expect("caller value frame");
    assert!(text.size.width >= px(64.), "value lane remains readable: {text:?}");
    assert!(text.left() >= group.left() && text.right() <= group.right());
}
