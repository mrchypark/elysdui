use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

#[gpui::test]
fn narrow_or_large_text_split_editors_stack_readable_full_width_panes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    for (width, rem, stacked) in [(390., 16., true), (820., 16., false), (390., 16. * 53. / 17., true), (820., 16. * 53. / 17., true)] {
        let screen: Screen = serde_json::from_value(json!({
            "version":"1","id":"split-layout","root":{"id":"doc","type":"documents/MarkdownEditor",
            "props":{"value":"# Caller heading\nReadable document text.","markdownMode":"split"}}
        })).unwrap();
        let (view, vcx) = cx.add_window_view(|window, _| {
            window.set_rem_size(px(rem)); CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(1180.)));
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
        vcx.run_until_parked();
        let source = vcx.debug_bounds("rich-text-source-pane").unwrap();
        let preview = vcx.debug_bounds("rich-text-preview-pane").unwrap();
        let count = vcx.debug_bounds("document-word-count").unwrap();
        assert!(count.left() >= px(0.) && count.right() <= px(width), "word count stays inside the viewport: {count:?}");
        let reading = vcx.debug_bounds("document-reading-time").unwrap();
        if stacked { assert!(reading.top() >= count.bottom(), "reading statistics cannot overlap: {count:?}, {reading:?}"); }
        if stacked {
            assert!(source.size.width >= px(width - 4.), "source keeps the available text column: {source:?}");
            assert!(preview.top() >= source.bottom(), "preview must follow the source on narrow or large-text layouts: {source:?}, {preview:?}");
        } else {
            assert!(preview.left() >= source.right(), "wide normal-text layout keeps adjacent panes");
        }
    }
}

#[gpui::test]
fn maximum_font_markdown_modes_remain_reachable_by_touch(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"mode-layout", "root":{"id":"doc", "type":"documents/MarkdownEditor",
        "props":{"value":"Caller document", "markdownMode":"source"}}
    })).unwrap();
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.)); CatalogueView::new()
    });
    vcx.simulate_resize(size(px(402.), px(1180.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    let choice = vcx.debug_bounds("markdown-mode-choice").unwrap();
    assert!(choice.left() >= px(0.) && choice.right() <= px(402.));
    vcx.simulate_click(choice.center(), Modifiers::none());
    vcx.run_until_parked();
    let last = vcx.debug_bounds("option-row-option-2").unwrap();
    assert!(last.left() >= px(0.) && last.right() <= px(402.), "last document mode is reachable: {last:?}");
    vcx.simulate_click(last.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let events: Vec<_> = view.events().iter().filter(|event| event.event == "ely:change").collect();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].value["name"], "markdownMode");
        assert_eq!(events[0].value["value"], "split");
    });
}

#[gpui::test]
fn maximum_font_visual_document_statistics_stack_without_overlap(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"visual-statistics", "root":{"id":"doc", "type":"documents/MarkdownEditor",
        "props":{"value":"Caller document with twelve readable words and more text for reading statistics.", "markdownMode":"visual"}}
    })).unwrap();
    let (view, vcx) = cx.add_window_view(|window, _| { window.set_rem_size(px(16. * 53. / 17.)); CatalogueView::new() });
    vcx.simulate_resize(size(px(327.), px(1800.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    let count = vcx.debug_bounds("document-word-count").unwrap();
    let reading = vcx.debug_bounds("document-reading-time").unwrap();
    assert!(reading.top() >= count.bottom(), "visual editor statistics cannot overlap: {count:?}, {reading:?}");
    assert!(count.left() >= px(0.) && count.right() <= px(327.));
    assert!(reading.left() >= px(0.) && reading.right() <= px(327.));
}
