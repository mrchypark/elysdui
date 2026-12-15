use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

fn screen(platform: &str, disabled: bool, can_minimize: bool, can_maximize: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "window-controls-disabled",
        "root": { "id": "root", "type": "layout/Stack", "children": [{
            "id": "controls", "type": "shell/WindowControls",
            "props": { "platform": platform, "disabled": disabled, "canMinimize": can_minimize, "canMaximize": can_maximize }
        }]}
    }))
    .expect("valid window controls screen")
}

#[gpui::test]
fn disabled_window_controls_never_invoke_native_window_operations(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (platform, selectors) in [
        ("mac", ["traffic-Minimize", "traffic-Maximize", "traffic-Close"]),
        ("windows", ["caption-Minimize", "caption-Maximize", "caption-Close"]),
        ("linux", ["round-Minimize", "round-Maximize", "round-Close"]),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen(platform, true, false, false), window, cx).unwrap()));
        vcx.run_until_parked();
        for selector in selectors {
            let bounds = vcx.debug_bounds(selector).expect("visible control");
            vcx.simulate_click(bounds.center(), Modifiers::none());
            vcx.run_until_parked();
        }
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    }

    for (platform, selectors) in [
        ("mac", ["traffic-Minimize", "traffic-Maximize"]),
        ("windows", ["caption-Minimize", "caption-Maximize"]),
        ("linux", ["round-Minimize", "round-Maximize"]),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen(platform, false, false, false), window, cx).unwrap()));
        vcx.run_until_parked();
        for selector in selectors {
            let bounds = vcx.debug_bounds(selector).expect("visible unavailable control");
            vcx.simulate_click(bounds.center(), Modifiers::none());
            vcx.run_until_parked();
        }
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    }
}
