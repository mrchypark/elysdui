use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, ScrollSource, TestAppContext,
    TouchPhase, point, px, size,
};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "blame-compact-layout",
        "root": {"id": "blame", "type": "git/BlameView", "props": {
            "rows": (1..=10).map(|line| json!({
                "line": line,
                "text": format!("fn caller_{line}() {{"),
                "author": "Very long caller author name that must ellipsize inside compact metadata",
                "age": "a very long relative timestamp that must remain secondary",
                "revision": format!("commit-{line}")
            })).collect::<Vec<_>>()
        }}
    }))
    .expect("valid lower-camel BlameView compact fixture")
}

fn contains(outer: Bounds<Pixels>, inner: Bounds<Pixels>, name: &str) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{name} must fit its row: {inner:?} in {outer:?}"
    );
}

#[gpui::test]
fn blame_view_keeps_code_visible_in_compact_rows_and_side_by_side_when_wide(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem, compact) in [
        (402., 16., true),
        (402., 16. * 53. / 17., true),
        (820., 16., false),
        (820., 16. * 53. / 17., true),
    ] {
        let (view, vcx) = cx.add_window_view(move |window, _| {
            window.set_rem_size(px(rem));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(844.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
        });
        vcx.run_until_parked();

        for (row_selector, gutter_selector, number_selector, code_selector) in [
            (
                "git-blame-row-0",
                "git-blame-commit-0",
                "git-blame-line-number-0",
                "git-blame-code-0",
            ),
            (
                "git-blame-row-1",
                "git-blame-commit-1",
                "git-blame-line-number-1",
                "git-blame-code-1",
            ),
        ] {
            let row = vcx
                .debug_bounds(row_selector)
                .expect("blame row");
            let gutter = vcx
                .debug_bounds(gutter_selector)
                .expect("commit metadata gutter");
            let number = vcx
                .debug_bounds(number_selector)
                .expect("line number");
            let code = vcx
                .debug_bounds(code_selector)
                .expect("visible code lane");
            contains(row, gutter, "gutter");
            contains(row, number, "line number");
            contains(row, code, "code lane");
            assert!(
                code.size.width >= px(120.),
                "code lane must retain readable width at {width}px/{rem}px: {code:?}"
            );
            assert!(
                code.right() <= px(width),
                "code lane must not leave the viewport at {width}px/{rem}px: {code:?}"
            );
            if compact {
                let (author_selector, metadata_selector) = if row_selector == "git-blame-row-0" {
                    ("git-blame-author-0", "git-blame-metadata-0")
                } else {
                    ("git-blame-author-1", "git-blame-metadata-1")
                };
                let author = vcx
                    .debug_bounds(author_selector)
                    .expect("compact author lane");
                let metadata = vcx
                    .debug_bounds(metadata_selector)
                    .expect("compact secondary metadata lane");
                contains(gutter, author, "author");
                contains(gutter, metadata, "secondary metadata");
                assert!(author.size.width >= px(rem), "author needs a readable ellipsis lane at {width}px/{rem}px: {author:?}");
                assert!(metadata.size.width >= px(rem), "age and subject need a distinct secondary lane at {width}px/{rem}px: {metadata:?}");
                assert!(author.right() <= metadata.left() || metadata.right() <= author.left(),
                    "author and secondary metadata must not overlap at {width}px/{rem}px: {author:?}, {metadata:?}");
                assert!(
                    gutter.bottom() <= number.top() && gutter.bottom() <= code.top(),
                    "compact metadata must flow above code at {width}px/{rem}px: {gutter:?}, {code:?}"
                );
            } else {
                assert!(
                    gutter.right() <= number.left() && gutter.right() <= code.left(),
                    "wide metadata and code must remain side by side at {width}px/{rem}px: {gutter:?}, {code:?}"
                );
            }
        }
    }

    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(402.), px(320.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
    });
    vcx.run_until_parked();
    let lines = vcx.debug_bounds("git-blame-lines").expect("blame list viewport");
    vcx.simulate_event(ScrollEvent {
        position: lines.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-10_000.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Touch,
    });
    vcx.run_until_parked();
    let last = vcx.debug_bounds("git-blame-row-9").expect("last compact blame row");
    assert!(last.top() >= lines.top() && last.bottom() <= lines.bottom(),
        "fixed-height compact metadata must keep every uniform-list row reachable: {last:?} in {lines:?}");
}
