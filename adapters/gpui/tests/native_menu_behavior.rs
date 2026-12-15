use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"native-menu", "root":{"id":"menu", "type":kind, "props":props}
    })).unwrap();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    (view, vcx)
}

fn open(vcx: &mut gpui::VisualTestContext) {
    vcx.update(|window, cx| { window.activate_window(); window.focus_next(cx); });
    let os = vcx.update(|_, cx| cx.platform_info().os);
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    vcx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse_with_os("enter", os).unwrap(),
    });
    vcx.run_until_parked();
}

fn node(vcx: &mut gpui::VisualTestContext, label: &str) -> Value {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())).unwrap();
    tree["nodes"].as_object().unwrap().values()
        .find(|node| node["aria"]["label"] == label).unwrap()["aria"].clone()
}

#[gpui::test]
fn menu_preserves_semantic_rows_and_raw_action_payload(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, "menus/Menu", json!({
        "label":"Commands",
        "items":[
            {"heading":"Project"}, {"separator":true},
            {"label":"Archive", "action":"archive-caller", "value":"not-the-action", "icon":"archive", "shortcut":"secondary-a"},
            {"label":"Pinned", "checkbox":true, "selected":true},
            {"label":"Compact", "radio":true, "selected":true},
            {"label":"More", "items":[{"label":"Nested", "action":"nested-caller"}]},
            {"label":"Empty", "items":[]}, {"label":"Blocked", "disabled":true, "action":"blocked"}
        ]
    }));
    open(vcx);
    for selector in [
        "menu-row-Archive",
        "menu-row-Pinned",
        "menu-row-Compact",
        "menu-row-More",
        "menu-row-Empty",
        "menu-row-Blocked",
    ] {
        assert!(vcx.debug_bounds(selector).is_some(), "{selector}");
    }
    assert_eq!(node(vcx, "Archive")["role"], "MenuItem");
    assert_eq!(node(vcx, "Pinned")["role"], "MenuItemCheckBox");
    assert_eq!(node(vcx, "Compact")["role"], "MenuItemRadio");
    assert!(vcx.debug_bounds("menu-row-Project").is_none());
    let nested = vcx.debug_bounds("menu-row-More").unwrap();
    vcx.simulate_mouse_move(nested.center(), None, Modifiers::none());
    vcx.run_until_parked();
    vcx.simulate_click(nested.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("menu-row-Nested").is_some());
    let archive = vcx.debug_bounds("menu-row-Archive").unwrap();
    vcx.simulate_click(archive.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().last().unwrap().event, "change");
        assert_eq!(
            view.events().last().unwrap().value,
            json!({"action":"archive-caller", "value":"not-the-action"})
        );
    });
}

#[gpui::test]
fn disabled_menu_roots_and_leaves_are_inert_but_enabled_leaf_calibrates(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let items = json!([
        {"label":"Enabled", "action":"enabled"}, {"label":"Blocked", "disabled":true, "action":"blocked"}
    ]);
    let (disabled_view, disabled_vcx) = load(cx, "menus/Menu", json!({"label":"Commands", "disabled":true, "items":items.clone()}));
    open(disabled_vcx);
    assert!(disabled_vcx.debug_bounds("menu-row-Enabled").is_none());
    disabled_vcx.read_entity(&disabled_view, |view, _| assert!(view.events().is_empty()));

    let (view, vcx) = load(cx, "menus/Menu", json!({"label":"Commands", "items":items}));
    open(vcx);
    let blocked = vcx.debug_bounds("menu-row-Blocked").unwrap();
    vcx.simulate_click(blocked.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    let enabled = vcx.debug_bounds("menu-row-Enabled").unwrap();
    vcx.simulate_click(enabled.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().last().unwrap().value, json!({"action":"enabled"})));
}

#[gpui::test]
fn manual_context_request_opens_native_menu_without_a_browser_navigation(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, "menus/ContextMenu", json!({
        "label":"Commands", "content":"Project", "contextMode":"manual",
        "contextRequest":{"number":"7", "x":100, "y":120},
        "items":[{"label":"Archive", "action":"archive"}]
    }));
    assert!(vcx.debug_bounds("menu-row-Archive").is_some());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn basic_menu_exact_top_placement_keeps_other_strings_on_the_default_host(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for placement in ["top", "bottom-end"] {
        let (_, vcx) = load(cx, "basic/menu", json!({
            "label":"Commands", "placement":placement,
            "items":[{"label":"Archive", "value":"archive"}]
        }));
        open(vcx);
        assert!(vcx.debug_bounds("menu-row-Archive").is_some(), "{placement}");
    }
}

#[gpui::test]
fn checkbox_and_radio_aliases_keep_contract_roles_and_local_selection(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (checks, check_vcx) = load(cx, "menus/CheckboxMenuItem", json!({"label":"View","items":[
        {"label":"Pinned","value":"pinned","selected":true}, {"label":"Grid","value":"grid"}
    ]}));
    open(check_vcx);
    assert_eq!(node(check_vcx, "Pinned")["role"], "MenuItemCheckBox");
    assert_eq!(node(check_vcx, "Pinned")["toggled"], "True");
    let grid = check_vcx.debug_bounds("menu-row-Grid").unwrap();
    check_vcx.simulate_click(grid.center(), Modifiers::none()); check_vcx.run_until_parked();
    open(check_vcx);
    assert_eq!(node(check_vcx, "Grid")["toggled"], "True");
    check_vcx.read_entity(&checks, |view, _| assert_eq!(view.events().last().unwrap().value, json!("grid")));

    let (_, radio_vcx) = load(cx, "menus/RadioMenuItem", json!({"label":"Density","items":[
        {"label":"One","value":"one","selected":true,"group":"density"},
        {"label":"Two","value":"two","group":"density"},
        {"label":"Forced check","value":"check","radio":false},
        {"label":"Explicit radio","value":"radio","radio":true,"checkbox":true}
    ]}));
    open(radio_vcx);
    assert_eq!(node(radio_vcx, "One")["role"], "MenuItemRadio");
    assert_eq!(node(radio_vcx, "Forced check")["role"], "MenuItemCheckBox");
    assert_eq!(node(radio_vcx, "Explicit radio")["role"], "MenuItemRadio");
    let two = radio_vcx.debug_bounds("menu-row-Two").unwrap();
    radio_vcx.simulate_click(two.center(), Modifiers::none()); radio_vcx.run_until_parked();
    open(radio_vcx);
    assert_eq!(node(radio_vcx, "One")["toggled"], "False");
    assert_eq!(node(radio_vcx, "Two")["toggled"], "True");
}
