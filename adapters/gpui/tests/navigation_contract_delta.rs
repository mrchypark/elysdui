use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: serde_json::Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "navigation-contract-delta",
        "root": {"id": "navigation", "type": kind, "props": props}
    }))
    .expect("valid navigation contract screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(1024.), px(768.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen, window, cx)
                .unwrap_or_else(|error| panic!("{kind}: {}", error.message))
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn navigation_href_content_value_and_inspector_follow_the_contract(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    let (view, vcx) = load(
        cx,
        "layout/AppShell",
        json!({
            "inspector": "Selected file metadata",
            "sidebarItems": [{"label":"Files","href":"/files"}]
        }),
    );
    assert!(
        vcx.debug_bounds("catalogue-app-shell-inspector-cat-node-1-0-navigation")
            .is_some()
    );
    let item = vcx
        .debug_bounds("catalogue-app-shell-nav-cat-node-1-0-navigation-0")
        .expect("AppShell sidebar item");
    vcx.simulate_click(item.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("navigation"), Some(&json!("Files")));
        assert!(
            view.events()
                .iter()
                .any(|event| { event.event == "ely:action" && event.value == json!("/files") })
        );
    });

    let (view, vcx) = load(
        cx,
        "layout/Sidebar",
        json!({"sidebarItems":[{"label":"Files","href":"/files"}]}),
    );
    let item = vcx
        .debug_bounds("catalogue-sidebar-item-cat-node-1-0-navigation-0")
        .expect("layout Sidebar item");
    vcx.simulate_click(item.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("navigation"), Some(&json!("Files")));
        assert!(
            view.events()
                .iter()
                .any(|event| { event.event == "ely:action" && event.value == json!("/files") })
        );
    });

    let (view, vcx) = load(
        cx,
        "navigation/Sidebar Navigation",
        json!({"items":[{
            "label":"Files", "value":"files", "selected":true, "href":"/files", "content":"File browser"
        }]}),
    );
    assert!(
        vcx.debug_bounds("catalogue-sidebar-content-cat-node-1-0-navigation")
            .is_some()
    );
    let item = vcx
        .debug_bounds("nav-item")
        .expect("sidebar navigation item");
    vcx.simulate_click(item.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("navigation"), Some(&json!("files")));
        assert!(
            view.events()
                .iter()
                .any(|event| { event.event == "ely:action" && event.value == json!("/files") })
        );
    });

    let (view, vcx) = load(
        cx,
        "navigation/EditorTabs",
        json!({"value":"lib","items":[
            {"label":"main.rs", "value":"main"}, {"label":"lib.rs", "value":"lib"}
        ]}),
    );
    assert_eq!(
        vcx.read_entity(&view, |view, _| view.value("navigation").cloned()),
        Some(json!("lib")),
        "top-level value is the logical EditorTabs selection"
    );

    let (view, vcx) = load(
        cx,
        "navigation/TabOverflowMenu",
        json!({"value":"lib","items":[
            {"label":"main.rs", "value":"main"}, {"label":"lib.rs", "value":"lib"}
        ]}),
    );
    assert_eq!(
        vcx.read_entity(&view, |view, _| view.value("navigation").cloned()),
        Some(json!("lib")),
        "top-level value is the logical TabOverflowMenu selection"
    );
}
