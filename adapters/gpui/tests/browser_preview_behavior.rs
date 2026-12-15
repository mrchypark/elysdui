use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

fn screen(frames: serde_json::Value, text: Option<&str>, disabled: bool) -> Screen {
    let mut props = json!({
        "url": "https://example.test/preview",
        "frames": frames,
        "disabled": disabled
    });
    if let Some(text) = text {
        props["content"] = json!(text);
    }
    serde_json::from_value(json!({
        "version": "1", "id": "browser-preview-behavior",
        "root": { "id": "root", "type": "layout/Stack", "children": [{
            "id": "browser", "type": "agent/BrowserPreview", "props": props
        }]}
    }))
    .expect("valid browser preview screen")
}

#[gpui::test]
fn browser_preview_renders_caller_content_when_no_frame_exists(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
    vcx.update(|window, _| assert_eq!(window.viewport_size(), gpui::size(gpui::px(390.), gpui::px(844.))));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(json!([]), Some("Caller-owned preview"), false),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();
    assert!(vcx
        .debug_bounds("browser-preview-fallback-content")
        .is_some());
    assert!(vcx.debug_bounds("preview-fallback").is_some());
}

#[gpui::test]
fn browser_preview_uses_selected_state_and_emits_change(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
    vcx.update(|window, _| assert_eq!(window.viewport_size(), gpui::size(gpui::px(390.), gpui::px(844.))));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(
                    json!([
                        {"src": "first.png", "active": true},
                        {"src": "second.png"}
                    ]),
                    None,
                    false,
                ),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("preview-shown-0").is_some());
    let thumbnail = vcx
        .debug_bounds("preview-thumbnail-1")
        .expect("second thumbnail");
    assert!(thumbnail.size.width > gpui::px(1.) && thumbnail.size.height > gpui::px(1.), "thumbnail must have a real hit target: {thumbnail:?}");
    assert!(thumbnail.bottom() <= gpui::px(844.) && thumbnail.right() <= gpui::px(390.), "thumbnail must be visible before clicking: {thumbnail:?}");
    vcx.simulate_click(thumbnail.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("browser"), Some(&json!(1)));
        assert!(view.events().iter().any(|event| event.node_id == "browser"
            && event.event == "change"
            && event.value == json!(1)));
    });
    assert!(vcx.debug_bounds("preview-shown-1").is_some());
}

#[gpui::test]
fn disabled_browser_preview_thumbnails_are_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for disabled in [true] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
        vcx.update(|window, _| assert_eq!(window.viewport_size(), gpui::size(gpui::px(390.), gpui::px(844.))));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(
                    screen(
                        json!([{"src": "first.png"}, {"src": "second.png"}]),
                        None,
                        disabled,
                    ),
                    window,
                    cx,
                )
                .unwrap()
            })
        });
        vcx.run_until_parked();
        let thumbnail = vcx
            .debug_bounds("preview-thumbnail-1")
            .expect("second thumbnail");
        vcx.simulate_click(thumbnail.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.value("browser"), None);
            assert!(view.events().is_empty());
        });
    }
}
