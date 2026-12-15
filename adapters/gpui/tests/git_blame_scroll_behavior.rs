use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    point, px, size, AppContext, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TestAppContext,
    TouchPhase,
};
use serde_json::json;

fn screen() -> Screen {
    let long_line = format!(
        "pub fn long_source_line() {{ let source = \"{}\"; }}",
        "x".repeat(240)
    );
    let rows: Vec<_> = (1..=10)
        .map(|line| {
            json!({
                "line": line,
                "text": long_line.clone(),
                "author": "Reviewer",
                "age": "recent",
                "revision": format!("commit-{line}"),
            })
        })
        .collect();
    serde_json::from_value(json!({
        "version": "1", "id": "blame-scroll-behavior",
        "root": {"id": "blame", "type": "git/BlameView", "props": {"rows": rows}}
    }))
    .expect("valid BlameView scroll fixture")
}

#[gpui::test]
fn blame_code_pans_horizontally_and_all_rows_remain_reachable_at_large_font(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, window) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    window.simulate_resize(size(px(390.), px(320.)));
    window.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(), window, cx).unwrap()
        })
    });
    window.run_until_parked();

    let code_lane = window
        .debug_bounds("git-blame-code-0")
        .expect("horizontal code viewport");
    let before = window
        .debug_bounds("git-blame-code-content-0")
        .expect("long code content");
    assert!(
        before.right() > code_lane.right(),
        "long code must overflow its viewport before a touch pan: {before:?} in {code_lane:?}"
    );
    window.simulate_event(ScrollEvent {
        position: code_lane.center(),
        delta: ScrollDelta::Pixels(point(px(-10_000.), px(0.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Touch,
    });
    window.run_until_parked();
    let after = window
        .debug_bounds("git-blame-code-content-0")
        .expect("long code content after a touch pan");
    assert!(
        after.left() < code_lane.left() && after.right() <= code_lane.right(),
        "touch pan must reveal the end of the long code line: {after:?} in {code_lane:?}"
    );

    let lines = window
        .debug_bounds("git-blame-lines")
        .expect("vertical blame viewport");
    window.simulate_event(ScrollEvent {
        position: lines.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-10_000.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Touch,
    });
    window.run_until_parked();
    let last = window
        .debug_bounds("git-blame-row-9")
        .expect("last blame row after vertical touch pan");
    assert!(
        last.top() >= lines.top() && last.bottom() <= lines.bottom(),
        "all rows must stay vertically reachable at large font: {last:?} in {lines:?}"
    );
}
