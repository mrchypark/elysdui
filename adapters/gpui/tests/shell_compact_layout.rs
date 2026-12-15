use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TestAppContext, TouchPhase,
    point, px, size,
};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    component_type: &str,
    props: serde_json::Value,
    width: f32,
    height: f32,
    rem: f32,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "compact-shell",
        "root": {"id": "shell", "type": component_type, "props": props}
    }))
    .expect("valid compact shell screen");
    let (view, window) = cx.add_window_view(move |window, _| {
        window.set_rem_size(px(rem));
        CatalogueView::new()
    });
    window.simulate_resize(size(px(width), px(height)));
    window.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen, window, cx)
                .expect("compact shell screen loads")
        })
    });
    window.run_until_parked();
    (view, window)
}

fn contains(outer: gpui::Bounds<gpui::Pixels>, inner: gpui::Bounds<gpui::Pixels>, name: &str) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{name} must stay reachable inside {outer:?}: {inner:?}"
    );
}

fn sidebar_items() -> Vec<serde_json::Value> {
    (0..18)
        .map(|index| json!({"label": format!("Section {index}")}))
        .collect()
}

#[gpui::test]
fn compact_app_shell_overlay_scrolls_and_preserves_nav_actions(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    for (width, rem) in [(390., 16.), (820., 16. * 53. / 17.)] {
        let (view, window) = load(
            cx,
            "layout/AppShell",
            json!({
                "title": "Caller workspace",
                "text": "Caller workspace content.",
                "sidebarItems": sidebar_items()
            }),
            width,
            240.,
            rem,
        );
        let root = window.debug_bounds("cat-screen-root").expect("screen root");
        let shell = window
            .debug_bounds("catalogue-app-shell-cat-node-1-0-shell")
            .expect("compact shell root");
        let main = window
            .debug_bounds("catalogue-app-shell-main-cat-node-1-0-shell")
            .expect("shell main content");
        contains(root, shell, "compact shell");
        contains(shell, main, "shell main content");

        let menu = window
            .debug_bounds("catalogue-app-shell-menu-cat-node-1-0-shell")
            .expect("compact menu control");
        contains(shell, menu, "compact menu control");
        window.simulate_click(menu.center(), Modifiers::none());
        window.run_until_parked();

        let overlay = window
            .debug_bounds("catalogue-app-shell-overlay-cat-node-1-0-shell")
            .expect("opened sidebar overlay");
        contains(shell, overlay, "sidebar overlay");
        window.simulate_event(ScrollEvent {
            position: overlay.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-10000.))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Touch,
        });
        window.run_until_parked();

        let last_nav = window
            .debug_bounds("catalogue-app-shell-nav-cat-node-1-0-shell-17")
            .expect("last sidebar action after touch pan");
        contains(overlay, last_nav, "panned sidebar action");
        window.simulate_click(last_nav.center(), Modifiers::none());
        window.run_until_parked();
        assert!(
            window
                .debug_bounds("catalogue-app-shell-overlay-cat-node-1-0-shell")
                .is_none(),
            "selecting a compact navigation item closes the overlay"
        );
        window.read_entity(&view, |view, _| {
            assert!(view.events().iter().any(|event| {
                event.node_id == "shell"
                    && event.event == "ely:action"
                    && event.value == json!("Section 17")
            }));
        });
    }
}

#[gpui::test]
fn dock_compact_regions_and_tabs_stay_reachable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    for (width, rem) in [(390., 16.), (820., 16. * 53. / 17.)] {
        let (_, window) = load(
            cx,
            "layout/Dock",
            json!({"items": ["Files", "Search", "Terminal", "Git", "Outline", "Logs", "Tests"]}),
            width,
            240.,
            rem,
        );
        let root = window.debug_bounds("catalogue-dock").expect("dock root");
        for selector in ["dock-left", "dock-right", "dock-bottom"] {
            contains(
                root,
                window.debug_bounds(selector).expect("compact dock region"),
                selector,
            );
        }

        let tab = window
            .debug_bounds("dock-tab-panel-3")
            .expect("second left dock tab");
        window.simulate_click(tab.center(), Modifiers::none());
        window.run_until_parked();
        assert!(
            window.debug_bounds("catalogue-dock-panel-panel-3").is_some(),
            "the selected compact dock tab renders its real panel"
        );
    }
}

#[gpui::test]
fn dock_zone_helper_reserves_the_bottom_resize_lane_for_all_aliases_and_text_scales(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);

    for component in ["layout/DockZone", "layout/DropIndicator"] {
        for (width, rem) in [
            (390., 16.),
            (820., 16.),
            (390., 16. * 53. / 17.),
            (820., 16. * 53. / 17.),
        ] {
            let (_, window) = load(
                cx,
                component,
                json!({"text": "Drag a tab across the dock above to see them."}),
                width,
                1180.,
                rem,
            );
            let root = window
                .debug_bounds("catalogue-dock-zone-cat-node-1-0-shell")
                .expect("dock zone root");
            let helper = window
                .debug_bounds("catalogue-dock-zone-helper-cat-node-1-0-shell")
                .expect("dock zone helper");

            contains(root, helper, "dock zone helper");
            if width < rem * 48. {
                let bottom = window
                    .debug_bounds("dock-bottom")
                    .expect("compact dock bottom panel");
                contains(root, bottom, "compact dock bottom panel");
                assert!(
                    helper.bottom() <= bottom.top(),
                    "compact dock helper must stay above the bottom panel for {component} at {width}/{rem}: {helper:?} / {bottom:?}"
                );
            } else {
                let divider = window
                    .debug_bounds("split-handle-line")
                    .expect("dock bottom resize divider");
                contains(root, divider, "dock bottom resize divider");
                assert!(
                    helper.bottom() <= divider.top(),
                    "dock helper must reserve the bottom resize lane for {component} at {width}/{rem}: {helper:?} / {divider:?}"
                );
            }
        }
    }
}
