use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(value: &str, disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "editor-tabs-contract",
        "root": {"id": "tabs", "type": "navigation/EditorTabs", "props": {
            "value": value, "disabled": disabled, "addLabel": "New source file",
            "items": [
                {"label":"Cargo.toml", "value":"cargo", "selected":true, "dirty":true,
                 "pinned":true, "preview":true, "icon":"file-text", "pinnable":true,
                 "closable":false, "content":"Manifest settings"},
                {"label":"main.rs", "value":"main", "closable":true, "content":"fn main() {}"}
            ]
        }}
    }))
    .expect("valid EditorTabs screen")
}

fn wide_action_screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "editor-tabs-wide-actions",
        "root": {"id": "tabs", "type": "navigation/EditorTabs", "props": {
            "value": "one", "items": [
                {"label":"one.rs", "value":"one", "closable":true, "pinnable":true,
                 "content":"First source"},
                {"label":"two.rs", "value":"two", "closable":true, "pinnable":true,
                 "content":"Second source"}
            ]
        }}
    }))
    .expect("valid wide EditorTabs screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    value: &str,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(value, disabled), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn a11y_json(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("active accessibility tree")
    }))
    .expect("valid accessibility tree")
}

fn selected(vcx: &mut gpui::VisualTestContext, label: &str) -> bool {
    a11y_json(vcx)["nodes"]
        .as_object()
        .expect("nodes")
        .values()
        .any(|node| node["aria"]["label"] == label && node["aria"]["selected"] == true)
}

#[gpui::test]
fn editor_tabs_honor_selection_metadata_and_stateful_actions(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, "main", false);
    assert!(vcx.debug_bounds("editor-tab-main").is_some());
    assert!(vcx.debug_bounds("editor-close-main").is_some());
    assert!(vcx.debug_bounds("editor-pin-cargo").is_some());
    assert!(vcx.debug_bounds("editor-close-cargo").is_none());

    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "editor-tab-main");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events()[before].event, "ely:change");
        assert_eq!(
            view.events()[before].value,
            json!({"name":"tab", "value":"main", "selected":true})
        );
    });

    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "editor-pin-cargo");
    click(vcx, "editor-pin-cargo");
    click(vcx, "editor-close-main");
    assert!(vcx.debug_bounds("editor-tab-main").is_none());
    assert!(selected(vcx, "Cargo.toml"));
    click(vcx, "editor-add");
    assert!(vcx.debug_bounds("editor-tab-untitled-2").is_some());
    assert!(selected(vcx, "untitled-2.rs"));
    assert!(a11y_json(vcx).to_string().contains("A new unsaved file."));
    vcx.read_entity(&view, |view, _| {
        let events = &view.events()[before..];
        assert_eq!(events.len(), 8);
        assert_eq!(
            events[0].value,
            json!({"name":"editor-tab", "value":"cargo", "pinned":false})
        );
        assert_eq!(
            events[1].value,
            json!({"action":"toggle-pin", "value":"cargo"})
        );
        assert_eq!(
            events[2].value,
            json!({"name":"editor-tab", "value":"cargo", "pinned":true})
        );
        assert_eq!(
            events[3].value,
            json!({"action":"toggle-pin", "value":"cargo"})
        );
        assert_eq!(
            events[4].value,
            json!({"name":"tab", "value":"cargo", "selected":true})
        );
        assert_eq!(
            events[5].value,
            json!({"name":"editor-tab", "value":"main", "closed":true})
        );
        assert_eq!(
            events[6].value,
            json!({"name":"tab", "value":"untitled-2", "selected":true})
        );
        assert_eq!(
            events[7].value,
            json!({"name":"editor-tab", "value":"untitled-2", "added":true})
        );
    });
}

#[gpui::test]
fn invalid_value_falls_back_to_first_and_empty_items_stay_empty(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, "missing", false);
    assert!(selected(vcx, "Cargo.toml"));

    let empty: Screen = serde_json::from_value(json!({
        "version":"1", "id":"editor-tabs-empty",
        "root":{"id":"empty-tabs", "type":"navigation/EditorTabs", "props":{"items":[]}}
    }))
    .expect("valid empty EditorTabs screen");
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(empty, window, cx).unwrap())
    });
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("editor-tab-main").is_none());
}

#[gpui::test]
fn focused_tab_alt_right_reorders_and_reports_both_contract_events(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    load(&view, vcx, "cargo", false);

    click(vcx, "editor-tab-cargo");
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    vcx.simulate_keystrokes("alt-right");
    vcx.run_until_parked();

    let main = vcx
        .debug_bounds("editor-tab-main")
        .expect("main tab remains visible");
    let cargo = vcx
        .debug_bounds("editor-tab-cargo")
        .expect("cargo tab remains visible");
    assert!(
        main.center().x < cargo.center().x,
        "Alt-Right moves cargo after main"
    );
    vcx.read_entity(&view, |view, _| {
        let events = &view.events()[before..];
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].event, "ely:change");
        assert_eq!(
            events[0].value,
            json!({"name":"editor-tab", "value":"cargo", "direction":"right"})
        );
        assert_eq!(events[1].event, "reorder");
        assert_eq!(
            events[1].value,
            json!({"value":"cargo", "direction":"right"})
        );
    });
}

#[gpui::test]
fn disabled_editor_tabs_expose_no_reachable_contract_controls(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    load(&view, vcx, "cargo", true);

    for selector in [
        "editor-tab-main",
        "editor-pin-cargo",
        "editor-close-main",
        "editor-add",
    ] {
        click(vcx, selector);
    }
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    assert!(vcx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    }).is_none(), "disabled primary tabs must not acquire focus");
    let tree = a11y_json(vcx);
    let nodes = tree["nodes"].as_object().expect("accessibility nodes");
    for (label, role) in [
        ("Cargo.toml", "Tab"),
        ("main.rs", "Tab"),
        ("Unpin", "Button"),
        ("Close", "Button"),
    ] {
        let matches: Vec<_> = nodes.values().filter(|node| {
            node["aria"]["label"] == label && node["aria"]["role"] == role
        }).collect();
        assert!(!matches.is_empty(), "disabled EditorTabs must expose {role} {label}");
        assert!(matches.iter().all(|node| node["aria"]["disabled"] == true), "disabled EditorTabs {label} must be marked disabled");
    }
}

#[gpui::test]
fn wide_touch_tab_primary_excludes_sibling_pin_and_close_actions(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(1180.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(wide_action_screen(), window, cx).unwrap())
    });
    vcx.run_until_parked();

    assert!(vcx.debug_bounds("editor-compact-select").is_none(), "820px normal touch uses the tab strip");
    let primary = vcx.debug_bounds("editor-tab-two").expect("two.rs primary tab target");
    let group = vcx.debug_bounds("editor-tab-group-two").expect("two.rs action group");
    let pin = vcx.debug_bounds("editor-pin-two").expect("two.rs Pin sibling");
    let close = vcx.debug_bounds("editor-close-two").expect("two.rs Close sibling");
    assert!(primary.size.width >= px(48.) && primary.size.height >= px(48.), "primary tab keeps a 48pt touch target: {primary:?}");
    assert_eq!(primary.left(), group.left(), "the primary tab owns the group left edge");
    assert_eq!(primary.top(), group.top(), "primary tab fills the group vertically");
    assert_eq!(primary.bottom(), group.bottom(), "primary tab fills the group vertically");
    assert!(primary.right() <= pin.left(), "primary tab excludes its Pin sibling: {primary:?}, {pin:?}");
    assert!(pin.right() <= close.left(), "Pin and Close remain separate: {pin:?}, {close:?}");
    assert!(group.left() <= primary.left() && group.right() >= close.right(), "group contains the primary tab and both actions");

    click(&mut vcx, "editor-tab-two");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1);
        assert_eq!(view.events()[0].value, json!({"name":"tab", "value":"two", "selected":true}));
    });

    let tree = a11y_json(&mut vcx);
    let nodes = tree["nodes"].as_object().expect("accessibility nodes");
    let action_group = nodes.values().find(|node| {
        node["aria"]["role"] == "Group" && node["aria"]["label"] == "two.rs controls"
    }).expect("two.rs accessibility group");
    let children: Vec<_> = action_group["children"].as_array().expect("group children").iter()
        .map(|id| nodes.get(id.as_str().expect("child node id")).expect("group child node"))
        .collect();
    assert!(children.iter().any(|node| node["aria"]["role"] == "Tab" && node["aria"]["label"] == "two.rs"), "group exposes the primary Tab");
    assert!(children.iter().any(|node| node["aria"]["role"] == "Button" && node["aria"]["label"] == "Pin"), "group exposes the Pin sibling");
    assert!(children.iter().any(|node| node["aria"]["role"] == "Button" && node["aria"]["label"] == "Close"), "group exposes the Close sibling");
}
