use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

#[gpui::test]
fn print_preview_renders_provided_text_for_a_page_without_source(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"print-preview-content",
        "root":{"id":"root","type":"layout/Stack","children":[{
            "id":"preview","type":"documents/PrintPreview",
            "props":{"pages":[{"title":"Caller first page","content":"Caller page one"}]}
        }]}
    })).unwrap();
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("print-page-content-0").is_some());
}

#[gpui::test]
fn print_preview_actions_are_visible_and_print_emits_its_copy_count(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"print-preview-action",
        "root":{"id":"root","type":"layout/Stack","children":[{
            "id":"preview","type":"documents/PrintPreview",
            "props":{"content":"Caller page","copies":2}
        }]}
    })).unwrap();
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    let panel = vcx.debug_bounds("print-preview-settings-panel").expect("settings viewport");
    for selector in ["print-preview-cancel", "print-preview-print"] {
        let bounds = vcx.debug_bounds(selector).expect("visible action");
        assert!(bounds.bottom() <= gpui::px(844.), "{selector} is clipped: {bounds:?}");
        assert!(bounds.top() >= panel.top() && bounds.bottom() <= panel.bottom(), "{selector} is outside settings viewport: {bounds:?}, {panel:?}");
    }
    let print = vcx.debug_bounds("print-preview-print").unwrap();
    vcx.simulate_click(print.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().iter().any(|event| event.value == json!({"print":2}))));
}

#[gpui::test]
fn disabled_print_preview_actions_are_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"disabled-print-preview",
        "root":{"id":"root","type":"layout/Stack","children":[{
            "id":"preview","type":"documents/PrintPreview",
            "props":{"disabled":true,"content":"Caller page"}
        }]}
    })).unwrap();
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    for selector in ["print-preview-cancel", "print-preview-print"] {
        let bounds = vcx.debug_bounds(selector).expect("visible action");
        vcx.simulate_click(bounds.center(), gpui::Modifiers::none());
        vcx.run_until_parked();
    }
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn maximum_font_print_actions_fit_the_settings_panel(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| ely_gpui_component::theme::Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(gpui::px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
    let screen: Screen = serde_json::from_value(json!({"version":"1","id":"maximum-font-print",
        "root":{"id":"preview","type":"documents/PrintPreview","props":{"content":"Caller page","copies":2}}
    })).unwrap();
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    let panel = vcx.debug_bounds("print-preview-settings-panel").expect("settings panel");
    for selector in ["print-preview-cancel", "print-preview-print"] {
        let action = vcx.debug_bounds(selector).expect("action");
        assert!(action.left() >= panel.left() && action.right() <= panel.right() && action.top() >= panel.top() && action.bottom() <= panel.bottom(), "{selector}: {action:?}, panel {panel:?}");
    }
    let print = vcx.debug_bounds("print-preview-print").unwrap();
    vcx.simulate_click(print.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().iter().any(|event| event.value == json!({"print":2}))));
}
