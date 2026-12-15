use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TestAppContext, TouchPhase,
    point, px, size,
};
use serde_json::json;

fn screen(case: &str, tokens: &str) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "eval-result-table-layout",
        "root": {"id": "eval", "type": "agent/EvalResultTable", "props": {
            "title": "Evaluation results",
            "hideHeading": true,
            "columns": [
                {"value": "case", "label": "Case"},
                {"value": "result", "label": "Result"},
                {"value": "score", "label": "Score"},
                {"value": "tokens", "label": "Tokens"},
                {"value": "time", "label": "Time"}
            ],
            "rows": [
                {"cells": [case, "Pass", "96%", tokens, "42.1 s"]}
            ]
        }}
    }))
    .expect("valid EvalResultTable layout screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    width: f32,
    rem: f32,
    case: &str,
    tokens: &str,
) -> (&'a mut gpui::VisualTestContext, gpui::Entity<CatalogueView>) {
    cx.update(init_for_tests);
    let (view, window) = cx.add_window_view(move |window, _| {
        window.set_rem_size(px(rem));
        CatalogueView::new()
    });
    window.simulate_resize(size(px(width), px(844.)));
    window.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(case, tokens), window, cx)
                .expect("load EvalResultTable layout screen")
        })
    });
    window.run_until_parked();
    (window, view)
}

fn contains(outer: gpui::Bounds<gpui::Pixels>, inner: gpui::Bounds<gpui::Pixels>, name: &str) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{name} must remain inside its declared cell: {inner:?} in {outer:?}"
    );
}

#[gpui::test]
fn eval_result_table_keeps_max_font_values_on_one_line_and_pannable(cx: &mut TestAppContext) {
    for (case, tokens) in [
        ("Fix a failing test", "18,400"),
        (
            "Caller supplied evaluation with a deliberately long readable case name",
            "9,223,372,036,854,775",
        ),
    ] {
        for (width, rem) in [
            (390., 16.),
            (820., 16.),
            (390., 16. * 53. / 17.),
            (820., 16. * 53. / 17.),
        ] {
            let (window, _) = load(cx, width, rem, case, tokens);
            for (cell, value) in [
                (
                    "eval-result-table-cell-0-case",
                    "eval-result-table-value-0-0",
                ),
                (
                    "eval-result-table-cell-0-result",
                    "eval-result-table-value-0-1",
                ),
                (
                    "eval-result-table-cell-0-score",
                    "eval-result-table-score-label-0-2",
                ),
                (
                    "eval-result-table-cell-0-tokens",
                    "eval-result-table-value-0-3",
                ),
                (
                    "eval-result-table-cell-0-time",
                    "eval-result-table-value-0-4",
                ),
            ] {
                let cell_bounds = window.debug_bounds(cell).expect("declared table cell");
                let value_bounds = window.debug_bounds(value).expect("declared cell value");
                contains(cell_bounds, value_bounds, value);
                assert!(
                    value_bounds.size.height <= px(rem * 1.8),
                    "{value} must remain on one readable line at {width}px / {rem}px-rem: {value_bounds:?}"
                );
            }

            let scroll = window
                .debug_bounds("eval-result-table-scroll")
                .expect("horizontal table viewport");
            let tail = window
                .debug_bounds("eval-result-table-cell-0-time")
                .expect("time cell before panning");
            if tail.right() > scroll.right() {
                window.simulate_event(ScrollEvent {
                    position: scroll.center(),
                    delta: ScrollDelta::Pixels(point(px(-10_000.), px(0.))),
                    modifiers: Modifiers::none(),
                    touch_phase: TouchPhase::Moved,
                    source: ScrollSource::Touch,
                });
                window.run_until_parked();
                contains(
                    scroll,
                    window
                        .debug_bounds("eval-result-table-cell-0-time")
                        .expect("time cell after touch pan"),
                    "time cell after touch pan",
                );
            } else {
                contains(scroll, tail, "time cell in fitting table");
            }
        }
    }
}
