use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, screen: Screen) {
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str, modifiers: Modifiers) {
    let selected = match selector {
        "list-item-One" => Some("item-selected-One"),
        "list-item-Two" => Some("item-selected-Two"),
        "list-item-Brief.md" => Some("item-selected-Brief.md"),
        "list-item-Outside choice" => Some("item-selected-Outside choice"),
        "list-item-Old choice" => Some("item-selected-Old choice"),
        _ => None,
    };
    let bounds = vcx.debug_bounds(selector)
        .or_else(|| selected.and_then(|selected| vcx.debug_bounds(selected)))
        .unwrap_or_else(|| panic!("missing {selector}"));
    vcx.simulate_click(bounds.center(), modifiers);
    vcx.run_until_parked();
}

fn selection_screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"list-contract-selection",
        "root":{"id":"root","type":"basic/stack","props":{"horizontal":false},"children":[
            {"id":"result","type":"region"},
            {"id":"choices","type":"lists/SelectableList",
             "props":{"multiple":true,"items":[
                {"value":"one","label":"One"},{"value":"two","label":"Two"}
             ]},
             "events":[{"on":"change","action":"record-selection","target":"result","payload":{
                 "picked":{"path":"/value","type":"string"},
                 "all":{"path":"/values","type":"array"}
             }}]
            }
        ]}
    })).expect("valid SelectableList screen")
}

fn outline_screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"list-contract-outline",
        "root":{"id":"root","type":"basic/stack","props":{"horizontal":false},"children":[
            {"id":"result","type":"region"},
            {"id":"outline","type":"lists/Outline","props":{"items":[
                {"value":"intro","label":"Introduction","number":"1","level":1},
                {"value":"details","label":"Details","number":"2","level":2}
             ]},
             "events":[
                {"on":"change","action":"record-outline","target":"result","payload":{
                    "picked":{"path":"/value","type":"string"},
                    "all":{"path":"/values","type":"array"}
                }},
                {"on":"ely:action","sourceAction":"select-heading","action":"record-heading","target":"result","payload":{
                    "heading":{"path":"/headingId","type":"string"}
                }}
             ]
            }
        ]}
    })).expect("valid Outline screen")
}

fn directory_screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"list-contract-directory",
        "root":{"id":"root","type":"basic/stack","props":{"horizontal":false},"children":[
            {"id":"result","type":"region"},
            {"id":"directory","type":"lists/DirectoryListing","props":{
                "path":[{"label":"Home","value":"home","icon":"⌂"},{"label":"Reports","value":"reports"}],
                "items":[
                    {"value":"brief","label":"Brief.md","icon":"★","size":"128 B","modified":"3 hours ago"},
                    {"value":"archive","label":"Archive","folder":true,"size":"Caller folder size 900 B","modified":"1 day ago"}
                ]
             },"events":[
                {"on":"ely:action","sourceAction":"directory-open","action":"record-open","target":"result","payload":{
                    "value":{"path":"/value","type":"string"},"folder":{"path":"/folder","type":"string"}
                }},
                {"on":"ely:action","sourceAction":"directory-path","action":"record-path","target":"result","payload":{
                    "value":{"path":"/value","type":"string"}
                }},
                {"on":"change","action":"record-sort","target":"result","payload":{
                    "value":{"path":"/value","type":"string"},"direction":{"path":"/direction","type":"string"}
                }}
             ]}
        ]}
    })).expect("valid DirectoryListing screen")
}

fn ancestor_disabled_screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"list-contract-ancestor-disabled",
        "root":{"id":"card","type":"layout/Card","props":{"disabled":true},"children":[
            {"id":"choices","type":"lists/SelectableList","props":{"items":[
                {"value":"one","label":"One"},{"value":"two","label":"Two"}
            ]}}
        ]}
    })).expect("valid disabled ancestor screen")
}

fn region_selection_screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"list-contract-region-replace",
        "root":{"id":"root","type":"basic/stack","props":{"horizontal":false},"children":[
            {"id":"outside","type":"lists/SelectableList","props":{"items":[
                {"value":"outside","label":"Outside choice"}
            ]}},
            {"id":"region","type":"region","children":[
                {"id":"choices","type":"lists/SelectableList","props":{"items":[
                    {"value":"old","label":"Old choice"}
                ]},"events":[{"on":"change","action":"replace","target":"region","payload":{}}]}
            ]}
        ]}
    })).expect("valid region selection screen")
}

fn empty_list_family_screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"list-contract-empty",
        "root":{"id":"root","type":"basic/stack","props":{"horizontal":false},"children":[
            {"id":"list","type":"lists/List","props":{"items":[]}},
            {"id":"groups","type":"lists/GroupedList","props":{"groups":[{"label":"","items":[]}]}},
            {"id":"empty-directory","type":"lists/DirectoryListing","props":{"items":[],"path":[]}}
        ]}
    })).expect("valid empty list-family screen")
}

fn replaced_selection_region() -> elysdui_gpui::dashboard::ScreenNode {
    serde_json::from_value(json!({
        "id":"region","type":"region","children":[
            {"id":"choices","type":"lists/SelectableList","props":{"items":[
                {"value":"new","label":"New choice","selected":true}
            ]}}
        ]
    })).expect("valid replacement region")
}

fn selected_labels(vcx: &mut gpui::VisualTestContext) -> Vec<String> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    })).expect("valid accessibility JSON");
    let mut labels: Vec<_> = tree["nodes"].as_object().expect("nodes").values()
        .filter(|node| node["aria"]["selected"] == true)
        .filter_map(|node| node["aria"]["label"].as_str().map(ToOwned::to_owned))
        .collect();
    labels.sort();
    labels
}

fn ax_click(vcx: &mut gpui::VisualTestContext, label: &str) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    })).expect("valid accessibility JSON");
    let id = tree["nodes"].as_object().expect("nodes").values()
        .find(|node| node["aria"]["label"].as_str() == Some(label))
        .and_then(|node| node["accesskit_id"].as_str())
        .unwrap_or_else(|| panic!("missing AX {label}"))
        .parse().expect("numeric AX ID");
    vcx.update(|window, cx| window.simulate_a11y_action(
        gpui::accesskit::ActionRequest {
            action: gpui::AccessibleAction::Click,
            target_tree: gpui::accesskit::TreeId::ROOT,
            target_node: gpui::accesskit::NodeId(id),
            data: None,
        }, cx));
    vcx.run_until_parked();
}

#[gpui::test]
fn selectable_list_preserves_multiple_selection_and_raw_value_bindings(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    load(&view, vcx, selection_screen());

    click(vcx, "list-item-One", Modifiers::none());
    click(vcx, "list-item-Two", Modifiers { platform: true, ..Modifiers::none() });
    assert_eq!(selected_labels(vcx), ["One", "Two"], "settled rerenders retain native multi-selection");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().last().expect("selection event").value, json!({"value":"two","values":["one","two"]}));
    });
    let actions = vcx.update(|_, cx| view.update(cx, |view, _| view.drain_actions()));
    assert_eq!(actions.len(), 2, "each enabled selection dispatches its declared binding");
    assert_eq!(serde_json::to_value(&actions[1].payload).unwrap(), json!({"picked":"two","all":["one","two"]}));

    click(vcx, "list-item-One", Modifiers { platform: true, ..Modifiers::none() });
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().last().expect("meta removal").value, json!({"value":"one","values":["two"]}));
    });

    load(&view, vcx, selection_screen());
    click(vcx, "list-item-One", Modifiers::none());
    click(vcx, "list-item-Two", Modifiers { shift: true, ..Modifiers::none() });
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().last().expect("shift range").value, json!({"value":"two","values":["one","two"]}), "the triggering range endpoint remains /value");
    });
}

#[gpui::test]
fn outline_dispatches_raw_change_values_and_select_heading_action(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    load(&view, vcx, outline_screen());

    click(vcx, "outline-item-details", Modifiers::none());
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 2);
        assert_eq!(view.events()[0].value, json!({"value":"details","values":["details"]}));
        assert_eq!(view.events()[1].value, json!({"action":"select-heading","headingId":"details"}));
    });
    let actions = vcx.update(|_, cx| view.update(cx, |view, _| view.drain_actions()));
    assert_eq!(actions.len(), 2);
    assert_eq!(serde_json::to_value(&actions[0].payload).unwrap(), json!({"picked":"details","all":["details"]}));
    assert_eq!(serde_json::to_value(&actions[1].payload).unwrap(), json!({"heading":"details"}));
}

#[gpui::test]
fn outline_current_selection_moves_after_each_settled_click(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    load(&view, vcx, outline_screen());

    click(vcx, "outline-item-details", Modifiers::none());
    assert_eq!(selected_labels(vcx), ["2 Details"], "first click becomes the current heading after redraw");
    click(vcx, "outline-item-intro", Modifiers::none());
    assert_eq!(selected_labels(vcx), ["1 Introduction"], "next click replaces current heading instead of retaining the initial prop");
}

#[gpui::test]
fn directory_uses_raw_keys_for_open_path_and_three_state_sort_bindings(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    load(&view, vcx, directory_screen());
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())).unwrap();
    let folder = tree["nodes"].as_object().unwrap().values().find(|node| node["aria"]["label"] == "Archive").unwrap();
    assert!(folder["aria"]["description"].as_str().unwrap_or_default().contains("Caller folder size 900 B"));

    ax_click(vcx, "⌂ Home");
    click(vcx, "list-item-Brief.md", Modifiers::none());
    click(vcx, "directory-sort-Modified", Modifiers::none());
    click(vcx, "directory-sort-Modified", Modifiers::none());
    click(vcx, "directory-sort-Modified", Modifiers::none());
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events()[0].value, json!({"action":"directory-path","value":"home"}));
        assert_eq!(view.events()[1].event, "ely:action");
        assert_eq!(view.events()[1].value, json!({"action":"directory-open","value":"brief","folder":"brief"}));
        assert_eq!(view.events()[4].value, json!({"action":"directory-sort","value":"modified","direction":"none"}));
    });
    let actions = vcx.update(|_, cx| view.update(cx, |view, _| view.drain_actions()));
    assert_eq!(serde_json::to_value(&actions[0].payload).unwrap(), json!({"value":"home"}));
    assert_eq!(serde_json::to_value(&actions[1].payload).unwrap(), json!({"value":"brief","folder":"brief"}));
    assert_eq!(serde_json::to_value(&actions[4].payload).unwrap(), json!({"value":"modified","direction":"none"}));
}

#[gpui::test]
fn disabled_ancestor_makes_list_rows_ax_and_pointer_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    load(&view, vcx, ancestor_disabled_screen());
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    })).expect("valid accessibility JSON");
    let one = tree["nodes"].as_object().expect("nodes").values()
        .find(|node| node["aria"]["label"] == "One").expect("One row");
    assert_eq!(one["aria"]["disabled"], true);
    assert!(!one["aria"]["on_action"].as_array().is_some_and(|actions| actions.iter().any(|action| action == "Click" || action == "Focus")));
    let before = vcx.read_entity(&view, |view, _| view.values().clone());
    click(vcx, "list-item-One", Modifiers::none());
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty());
        assert_eq!(view.values(), &before, "disabled input preserves the loaded state");
    });
}

#[gpui::test]
fn replacing_a_region_drops_its_list_selection_but_preserves_a_sibling(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    load(&view, vcx, region_selection_screen());
    click(vcx, "list-item-Outside choice", Modifiers::none());
    click(vcx, "list-item-Old choice", Modifiers::none());
    let request = vcx.update(|_, cx| view.update(cx, |view, _| {
        view.drain_actions().into_iter().next().expect("replace request")
    }));
    vcx.update(|window, cx| view.update(cx, |view, cx| {
        assert!(view.apply_action_response(&request, replaced_selection_region(), window, cx).unwrap());
    }));
    vcx.run_until_parked();
    assert_eq!(selected_labels(vcx), ["New choice", "Outside choice"]);
}

#[gpui::test]
fn empty_list_and_grouped_list_do_not_invent_rows_or_headers(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    load(&view, vcx, empty_list_family_screen());
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().expect("accessibility tree"));
    assert!(!tree.contains("Item 1"));
    assert!(!tree.contains("Group 1"));
    let ax: Value = serde_json::from_str(&tree).unwrap();
    assert!(!ax["nodes"].as_object().unwrap().values().any(|node| node["aria"]["label"] == "/"), "empty caller path does not invent a root crumb");
}

#[gpui::test]
fn grouped_list_preserves_headings_metadata_keyboard_actions_and_raw_bindings(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    let screen = serde_json::from_value(json!({
        "version":"1", "id":"grouped-contract",
        "root":{"id":"root", "type":"basic/stack", "children":[
            {"id":"result", "type":"region"},
            {"id":"grouped", "type":"lists/GroupedList", "props":{"groups":[
                {"label":"Pinned", "items":[{"label":"Caller task", "value":"raw-task", "leading":"GH", "leadingStyle":"avatar", "description":"Caller description", "detail":"Superseded duplicate", "trailing":"Due Friday"}]}
            ]}, "events":[{"on":"change","action":"record","target":"result","payload":{
                "action":{"path":"/action","type":"string"}, "value":{"path":"/value","type":"string"}
            }}]}
        ]}
    })).expect("valid grouped-list contract");
    load(&view, vcx, screen);
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())).unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    assert!(nodes.values().any(|node| node["aria"]["role"] == "Heading" && node["aria"]["label"] == "Pinned"));
    let row = nodes.values().find(|node| node["aria"]["label"] == "Caller task").expect("caller row");
    assert_eq!(row["aria"]["role"], "Button");
    let description = row["aria"]["description"].as_str().unwrap_or_default();
    assert!(description.contains("Caller description") && description.contains("Due Friday"));
    assert!(!description.contains("Superseded duplicate"), "description takes precedence over its detail alias");
    let avatar = vcx.debug_bounds("list-leading-cat-node-1-0-grouped-group-0-0").expect("caller initials avatar");
    assert_eq!(avatar.size, size(px(24.), px(24.)), "avatar leading keeps its declared circle size");
    click(vcx, "list-item-Caller task", Modifiers::none());
    vcx.simulate_keystrokes("space");
    vcx.simulate_event(gpui::KeyUpEvent { keystroke: gpui::Keystroke::parse("space").unwrap() });
    vcx.run_until_parked();
    let actions = vcx.update(|_, cx| view.update(cx, |view, _| view.drain_actions()));
    assert_eq!(actions.len(), 2, "tap transfers focus and Space activates the same row once");
    for action in actions {
        assert_eq!(serde_json::to_value(action.payload).unwrap(), json!({"action":"activate-item","value":"raw-task"}));
    }
}

#[gpui::test]
fn directory_name_sort_compares_digit_runs_and_restores_caller_order(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    let mut screen = directory_screen();
    let directory = screen.root.children.iter_mut().find(|node| node.id == "directory").unwrap();
    directory.props.insert("items".into(), json!([
        {"label":"file10.txt", "value":"ten"},
        {"label":"file2.txt", "value":"two"}
    ]));
    load(&view, vcx, screen);
    let two_above_ten = |cx: &mut gpui::VisualTestContext| {
        cx.debug_bounds("list-item-file2.txt").unwrap().top()
            < cx.debug_bounds("list-item-file10.txt").unwrap().top()
    };
    assert!(!two_above_ten(vcx), "initial order is the supplied order");
    click(vcx, "directory-sort-Name", Modifiers::none());
    assert!(two_above_ten(vcx), "ascending numeric names put file2 before file10");
    click(vcx, "directory-sort-Name", Modifiers::none());
    assert!(!two_above_ten(vcx), "descending reverses numeric names");
    click(vcx, "directory-sort-Name", Modifiers::none());
    assert!(!two_above_ten(vcx), "the third click restores the supplied order");
}

#[gpui::test]
fn directory_relative_age_sort_preserves_large_numeric_keys(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    let mut screen = directory_screen();
    let directory = screen.root.children.iter_mut().find(|node| node.id == "directory").unwrap();
    directory.props.insert("items".into(), json!([
        {"label":"Ancient", "value":"ancient", "modified":"1000000000 years ago"},
        {"label":"Zulu", "value":"unknown", "modified":"Caller date"},
        {"label":"Recent", "value":"recent", "modified":"1 day ago"}
    ]));
    load(&view, vcx, screen);
    click(vcx, "directory-sort-Modified", Modifiers::none());
    let ancient = vcx.debug_bounds("list-item-Ancient").unwrap();
    let unknown = vcx.debug_bounds("list-item-Zulu").unwrap();
    let recent = vcx.debug_bounds("list-item-Recent").unwrap();
    assert!(unknown.top() < ancient.top() && ancient.top() < recent.top(),
        "unknown dates sort as infinite age; large valid ages retain their numeric order");
}

#[gpui::test]
fn outline_boundary_levels_keep_the_caller_navigation_label_and_visible_copy(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| ely_gpui_component::theme::Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(320.), px(1_180.)));
    let screen = serde_json::from_value(json!({
        "version":"1", "id":"outline-boundary", "root":{"id":"outline", "type":"lists/Outline", "props":{
            "label":"Caller document sections", "items":[
                {"label":"First heading", "value":"first", "level":1},
                {"label":"Boundary heading", "value":"boundary", "level":999}
            ]
        }}
    })).unwrap();
    load(&view, vcx, screen);
    let first = vcx.debug_bounds("outline-title-first").unwrap();
    let boundary = vcx.debug_bounds("outline-title-boundary").unwrap();
    assert_eq!(first.left(), boundary.left(), "levels outside the stylesheet's six styled levels use the base indentation");
    assert!(boundary.left() >= px(0.) && boundary.right() <= px(320.), "boundary heading remains in the phone viewport");
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())).unwrap();
    assert!(tree["nodes"].as_object().unwrap().values().any(|node| node["aria"]["role"] == "Navigation" && node["aria"]["label"] == "Caller document sections"));
}

#[gpui::test]
fn directory_folder_size_sort_keeps_caller_metadata_and_numeric_order(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(500.)));
    let mut screen = directory_screen();
    let directory = screen.root.children.iter_mut().find(|node| node.id == "directory").unwrap();
    directory.props.insert("items".into(), json!([
        {"label":"Large", "value":"large", "folder":true, "size":"1 KB of 2 GB"},
        {"label":"Small", "value":"small", "folder":true, "size":"MB range: 128 B"}
    ]));
    load(&view, vcx, screen);
    click(vcx, "directory-sort-Size", Modifiers::none());
    assert!(vcx.debug_bounds("list-item-Small").unwrap().top() < vcx.debug_bounds("list-item-Large").unwrap().top());
    click(vcx, "directory-sort-Size", Modifiers::none());
    assert!(vcx.debug_bounds("list-item-Small").unwrap().top() > vcx.debug_bounds("list-item-Large").unwrap().top());
}
