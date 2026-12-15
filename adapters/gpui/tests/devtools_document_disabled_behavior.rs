use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};

#[gpui::test]
fn document_viewer_layout_contains_its_visible_tree_rows_at_large_type(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let root = Rc::new(RefCell::new(None));
    let observed = root.clone();
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new().on_layout(move |id, bounds| {
            if id == "viewer" {
                *observed.borrow_mut() = Some(bounds);
            }
            false
        })
    });
    vcx.simulate_resize(size(px(390.), px(1800.)));
    load(
        &view,
        vcx,
        "devtools/DocumentViewer",
        false,
        json!({"json":"{\"first\":\"one\",\"middle\":\"two\",\"tail\":\"three\"}"}),
    );
    let row = vcx
        .debug_bounds("tree-row-$.tail")
        .expect("last visible caller row");
    let root = root.borrow().expect("viewer layout bounds");
    assert!(
        row.bottom() <= root.bottom(),
        "the viewer must report enough height for its actual content: {row:?}, {root:?}"
    );
}

fn assert_json_details_follow_the_tree(cx: &mut TestAppContext, scale: f32) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * scale));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(402.), px(2400.)));
    load(
        &view,
        vcx,
        "devtools/JsonViewer",
        false,
        json!({
            "json": "{\"_id\":\"caller\",\"customer\":{\"name\":\"Ada\"},\"items\":[1,2],\"paid\":true,\"shipped_at\":null,\"tags\":[\"gift\"]}",
            "fields": [{"name":"_id","type":"string","value":"project-7"},
                       {"name":"active","type":"boolean","value":"true"}]
        }),
    );
    let row = vcx
        .debug_bounds("tree-row-$.shipped_at")
        .expect("lower visible JSON row");
    let details = vcx
        .debug_bounds("devtools-json-field-0")
        .expect("caller field details");
    assert!(
        row.bottom() <= details.top(),
        "field details must follow, rather than overlap, the JSON tree: {row:?}, {details:?}"
    );
}

#[gpui::test]
fn json_field_details_follow_the_tree_on_a_normal_type_phone(cx: &mut TestAppContext) {
    assert_json_details_follow_the_tree(cx, 1.);
}

#[gpui::test]
fn json_field_details_follow_the_tree_on_a_maximum_type_phone(cx: &mut TestAppContext) {
    assert_json_details_follow_the_tree(cx, 53. / 17.);
}

fn screen(kind: &str, disabled: bool, props: Value) -> Screen {
    let mut props = props.as_object().expect("viewer props").clone();
    props.insert("disabled".into(), Value::Bool(disabled));
    serde_json::from_value(json!({
        "version": "1", "id": "devtools-document-disabled",
        "root": {"id": "viewer", "type": kind, "props": props}
    }))
    .expect("valid devtools viewer screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    kind: &str,
    disabled: bool,
    props: Value,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(kind, disabled, props), window, cx)
                .expect("load devtools viewer")
        })
    });
    vcx.run_until_parked();
}

fn a11y(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("run with GPUI_A11Y_ACTIVE=1")
    }))
    .expect("valid accessibility tree")
}

fn disabled_nodes(tree: &Value, role: &str) -> Vec<Option<bool>> {
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter(|node| node["aria"]["role"] == role)
        .map(|node| node["aria"]["disabled"].as_bool())
        .collect()
}

#[gpui::test]
fn disabled_document_viewer_blocks_search_expand_and_copy_then_reenables(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    let props = json!({"json":"{\"spec\":{\"version\":1},\"kind\":\"Deployment\"}"});

    load(&view, vcx, "devtools/DocumentViewer", true, props.clone());
    let tree = a11y(vcx);
    assert_eq!(disabled_nodes(&tree, "TextInput"), vec![Some(true)]);
    assert_eq!(disabled_nodes(&tree, "Tree"), vec![Some(true)]);
    let disabled_items = disabled_nodes(&tree, "TreeItem");
    assert!(
        !disabled_items.is_empty(),
        "document tree exposes readable items"
    );
    assert!(
        disabled_items
            .iter()
            .all(|disabled| *disabled == Some(true)),
        "disabled tree items expose unavailable state"
    );

    let search = vcx.debug_bounds("text-input").expect("disabled search");
    vcx.simulate_click(search.center(), Modifiers::none());
    vcx.simulate_input("spec");
    let chevron = vcx
        .debug_bounds("tree-chevron-$.spec")
        .expect("disabled tree chevron");
    vcx.simulate_click(chevron.center(), Modifiers::none());
    vcx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("sentinel".into())));
    let leaf = vcx
        .debug_bounds("tree-row-$.kind")
        .expect("disabled document leaf");
    vcx.simulate_click(leaf.center(), Modifiers::none());
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("tree-row-$.spec.version").is_none(),
        "disabled tree cannot expand"
    );
    assert_eq!(
        vcx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("sentinel")
    );

    load(&view, vcx, "devtools/DocumentViewer", false, props);
    let tree = a11y(vcx);
    assert_eq!(disabled_nodes(&tree, "TextInput"), vec![Some(false)]);
    assert_eq!(disabled_nodes(&tree, "Tree"), vec![Some(false)]);
    let enabled_items = disabled_nodes(&tree, "TreeItem");
    assert!(
        !enabled_items.is_empty(),
        "enabled document tree exposes its items"
    );
    assert!(
        enabled_items
            .iter()
            .all(|disabled| *disabled == Some(false)),
        "enabled tree items clear unavailable state"
    );
    let chevron = vcx
        .debug_bounds("tree-chevron-$.spec")
        .expect("enabled tree chevron");
    vcx.simulate_click(chevron.center(), Modifiers::none());
    assert!(
        vcx.debug_bounds("tree-row-$.spec.version").is_some(),
        "enabled tree expands"
    );
    let leaf = vcx
        .debug_bounds("tree-row-$.kind")
        .expect("enabled document leaf");
    vcx.simulate_click(leaf.center(), Modifiers::none());
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    assert_eq!(
        vcx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("$.kind")
    );
}

#[gpui::test]
fn disabled_document_viewer_keeps_yaml_and_xml_readable_without_tree_mutations(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for (props, chevron, hidden_row) in [
        (
            json!({"devtools":{"yaml":"spec:\n  version: 1"}}),
            "tree-chevron-$.spec",
            "tree-row-$.spec.version",
        ),
        (
            json!({"devtools":{"xml":"<root><child><leaf/></child></root>"}}),
            "tree-chevron-/root/child[1]",
            "tree-row-/root/child[1]/leaf[1]",
        ),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));
        load(&view, vcx, "devtools/DocumentViewer", true, props);
        assert_eq!(disabled_nodes(&a11y(vcx), "Tree"), vec![Some(true)]);
        let initially_visible = vcx.debug_bounds(hidden_row).is_some();
        let control = vcx
            .debug_bounds(chevron)
            .expect("disabled nested control remains readable");
        vcx.simulate_click(control.center(), Modifiers::none());
        vcx.simulate_keystrokes("right enter");
        vcx.run_until_parked();
        assert_eq!(
            vcx.debug_bounds(hidden_row).is_some(),
            initially_visible,
            "disabled viewer keeps the initial expansion state for {hidden_row}"
        );
    }
}
