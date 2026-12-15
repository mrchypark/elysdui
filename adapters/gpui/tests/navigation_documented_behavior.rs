use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn screen(nodes: serde_json::Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "navigation-documented",
        "root": {"id": "root", "type": "layout/Stack", "children": nodes}
    }))
    .expect("valid screen")
}

fn load(
    nodes: serde_json::Value,
    cx: &mut TestAppContext,
) -> (gpui::Entity<CatalogueView>, &mut gpui::VisualTestContext) {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(nodes), window, cx).unwrap()
        })
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, _| {
        assert_eq!(window.viewport_size(), size(px(390.), px(844.)));
    });
    settle(vcx);
    (view, vcx)
}

/// This test checks interaction logic. Motion coverage runs in native sweeps.
fn settle(vcx: &mut gpui::VisualTestContext) {
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
}

#[gpui::test]
fn navigation_menu_honors_root_and_item_disabled(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let (view, vcx) = load(
        json!([{
            "id":"disabled-menu", "type":"navigation/NavigationMenu", "props": {
                "disabled":true, "items":[{"label":"Menu","items":[{"label":"Open","value":"open"}]}]
            }
        }]),
        cx,
    );
    let title = vcx
        .debug_bounds("navigation-menu-title-0")
        .expect("menu trigger");
    vcx.simulate_click(title.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("navigation-menu-panel").is_none());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));

    let (view, vcx) = load(
        json!([{
            "id":"menu", "type":"navigation/NavigationMenu", "props": {
                "items":[{"label":"Menu","items":[
                    {"label":"Blocked","value":"blocked","disabled":true},
                    {"label":"Open","value":"open"}
                ]}]
            }
        }]),
        cx,
    );
    let title = vcx
        .debug_bounds("navigation-menu-title-0")
        .expect("menu trigger");
    vcx.simulate_click(title.center(), Modifiers::none());
    vcx.run_until_parked();
    let blocked = vcx
        .debug_bounds("navigation-menu-link-0")
        .expect("disabled link");
    vcx.simulate_click(blocked.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    let open = vcx
        .debug_bounds("navigation-menu-link-1")
        .expect("enabled link");
    vcx.simulate_click(open.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events()
                .iter()
                .any(|event| event.event == "change" && event.value == json!("open"))
        );
    });
}

#[gpui::test]
fn sidebar_collapsed_group_toggles_and_tabbar_keeps_all_items(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let (view, vcx) = load(
        json!([
            {"id":"sidebar", "type":"navigation/Sidebar Navigation", "props": {
                "groups":[{"label":"Group","collapsed":true,"items":[{"label":"Inbox","value":"inbox","selected":true}]}]
            }},
            {"id":"tabs", "type":"shell/TabBar", "props": {"items":[
                {"label":"One","value":"one"},{"label":"Two","value":"two"},{"label":"Three","value":"three"},
                {"label":"Four","value":"four"},{"label":"Five","value":"five"},{"label":"Six","value":"six"},
                {"label":"Seven","value":"seven","selected":true}
            ]}}
        ]),
        cx,
    );
    assert!(
        vcx.debug_bounds("window-tab-seven").is_some(),
        "seventh tab is rendered"
    );
    let group = vcx
        .debug_bounds("nav-group-title")
        .expect("collapsed group trigger");
    vcx.simulate_click(group.center(), Modifiers::none());
    settle(vcx);
    let inbox = vcx.debug_bounds("nav-item").expect("expanded group item");
    vcx.simulate_click(inbox.center(), Modifiers::none());
    vcx.run_until_parked();
    let events = vcx.read_entity(&view, |view, _| format!("{:?}", view.events()));
    eprintln!("sidebar interaction: group={group:?} inbox={inbox:?} events={events}");
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events()
                .iter()
                .any(|event| event.node_id == "sidebar" && event.value == json!("inbox"))
        );
    });
}

#[gpui::test]
fn tabs_use_selected_content_and_placement(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let (view, vcx) = load(
        json!([{
            "id":"tabs", "type":"navigation/Tabs", "props": {
                "placement":"bottom", "items":[
                    {"label":"First","value":"first","content":"First content"},
                    {"label":"Second","value":"second","selected":true,"content":"Second content"}
                ]
            }
        }]),
        cx,
    );
    let selected = vcx.read_entity(&view, |view, _| view.value("tabs").cloned());
    let panel = vcx.debug_bounds("catalogue-tabs-panel-tabs");
    let strip = vcx.debug_bounds("catalogue-tabs-strip-tabs");
    eprintln!("tabs state: selected={selected:?} strip={strip:?} panel={panel:?}");
    assert_eq!(
        selected,
        Some(json!("second")),
        "declared selected tab state"
    );
    assert!(panel.is_some(), "selected tab panel is rendered");
    assert!(
        panel.expect("panel").bottom() <= strip.expect("bottom strip").top(),
        "bottom placement renders the selected panel before the tab strip"
    );
}

#[gpui::test]
fn tabs_keyboard_navigation_skips_disabled_items_and_keeps_panel_placement(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let (view, vcx) = load(
        json!([{
            "id":"keyboard-tabs", "type":"navigation/Tabs", "props": {
                "placement":"bottom", "items":[
                    {"label":"First","value":"first","selected":true,"content":"First content"},
                    {"label":"Disabled","value":"disabled","disabled":true,"content":"Disabled content"},
                    {"label":"Third","value":"third","content":"Third content"}
                ]
            }
        }]),
        cx,
    );
    vcx.update(|window, cx| window.focus_next(cx));
    vcx.simulate_keystrokes("right");
    settle(vcx);

    assert_eq!(
        vcx.read_entity(&view, |view, _| view.value("keyboard-tabs").cloned()),
        Some(json!("third")),
        "Right moves from the selected tab past a disabled tab"
    );
    let panel = vcx
        .debug_bounds("catalogue-tabs-panel-keyboard-tabs")
        .expect("selected panel");
    let strip = vcx
        .debug_bounds("catalogue-tabs-strip-keyboard-tabs")
        .expect("tab strip");
    assert!(
        panel.bottom() <= strip.top(),
        "bottom tabs keep the selected panel above the strip after keyboard selection"
    );
}

#[gpui::test]
fn tabs_do_not_invent_items_or_selected_content(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let (_, vcx) = load(
        json!([{
            "id":"empty-tabs", "type":"navigation/Tabs", "props": {"items":[]}
        }]),
        cx,
    );
    assert!(
        vcx.debug_bounds("catalogue-tabs-strip-empty-tabs")
            .is_none()
    );
    assert!(
        vcx.debug_bounds("catalogue-tabs-panel-empty-tabs")
            .is_none()
    );

    let (view, vcx) = load(
        json!([{
            "id":"contentless-tabs", "type":"navigation/Tabs", "props": {
                "placement":"bottom", "items":[
                    {"label":"First","value":"first"},
                    {"label":"Second","value":"second","selected":true}
                ]
            }
        }]),
        cx,
    );
    assert_eq!(
        vcx.read_entity(&view, |view, _| view.value("contentless-tabs").cloned()),
        Some(json!("second")),
        "declared selection survives without panel content"
    );
    assert!(
        vcx.debug_bounds("catalogue-tabs-strip-contentless-tabs")
            .is_some()
    );
    assert!(
        vcx.debug_bounds("catalogue-tabs-panel-contentless-tabs")
            .is_none()
    );
}
