use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TestAppContext, TouchPhase,
    point, px, size,
};
use serde_json::json;

const ROW_SELECTORS: [&str; 5] = [
    "eval-result-table-row-0",
    "eval-result-table-row-1",
    "eval-result-table-row-2",
    "eval-result-table-row-3",
    "eval-result-table-row-4",
];

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"eval-result-table",
        "root":{"id":"eval","type":"agent/EvalResultTable","props":{
            "title":"Evaluation results", "hideHeading":true, "disabled":disabled,
            "columns":[
                {"value":"case","label":"Case"},
                {"value":"result","label":"Result"},
                {"value":"score","label":"Score"},
                {"value":"tokens","label":"Tokens"},
                {"value":"time","label":"Time"}
            ],
            "rows":[
                {"cells":["Fix a failing test","Pass","96%","18,400","42.1 s"]},
                {"cells":["Rename across files","Pass","91%","9,800","18.6 s"]},
                {"cells":["Add a settings page","Fail","48%","31,200","96.4 s"]},
                {"cells":["Explain a stack trace","Pass","88%","4,100","7.9 s"]},
                {"cells":["Migrate a schema","Fail","62%","22,700","71.3 s"]}
            ]
        }}
    }))
    .expect("evaluation table screen")
}

fn wide_screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"eval-result-table-wide",
        "root":{"id":"eval","type":"agent/EvalResultTable","props":{
            "title":"Evaluation results", "hideHeading":true,
            "columns":[
                {"value":"case","label":"Case"},
                {"value":"result","label":"Result"},
                {"value":"score","label":"Score"},
                {"value":"tokens","label":"Tokens"},
                {"value":"time","label":"Time"},
                {"value":"model","label":"Model"},
                {"value":"suite","label":"Suite"},
                {"value":"commit","label":"Commit"},
                {"value":"owner","label":"Owner"},
                {"value":"tail","label":"Tail"}
            ],
            "rows":[{"cells":[
                "A caller supplied evaluation case", "Pass", "100%", "18,400", "42.1 s",
                "Evaluator XL", "Regression suite", "abcdef0", "Platform", "Last column"
            ]}]
        }}
    }))
    .expect("wide evaluation table screen")
}

fn duplicate_empty_screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"eval-result-table-duplicate-empty",
        "root":{"id":"eval","type":"agent/EvalResultTable","props":{
            "hideHeading":true,
            "columns":[
                {"value":"score","label":"First score"},
                {"value":"score","label":"Second score"}
            ],
            "rows":[]
        }}
    }))
    .expect("duplicate-column empty evaluation table screen")
}

fn load(
    cx: &mut TestAppContext,
    screen: Screen,
    width: f32,
    rem: f32,
) -> (gpui::Entity<CatalogueView>, &mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(move |window, _| {
        window.set_rem_size(px(rem));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(width), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen, window, cx)
                .expect("load evaluation table")
        });
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn contains(outer: gpui::Bounds<gpui::Pixels>, inner: gpui::Bounds<gpui::Pixels>, label: &str) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{label} must stay inside its declared container: {inner:?} in {outer:?}"
    );
}

#[gpui::test]
fn eval_result_table_uses_canonical_trace_dispatch_and_sorts_numeric_scores(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load(cx, screen(false), 390., 16.);
    assert!(vcx.debug_bounds("eval-result-table").is_some());
    assert!(vcx.debug_bounds("eval-result-table-heading").is_none());
    for selector in [
        "eval-result-table-sort-case",
        "eval-result-table-sort-result",
        "eval-result-table-sort-score",
        "eval-result-table-sort-tokens",
        "eval-result-table-sort-time",
    ] {
        assert!(vcx.debug_bounds(selector).is_some());
    }
    for selector in ROW_SELECTORS {
        assert!(vcx.debug_bounds(selector).is_some());
    }
    assert!(
        vcx.debug_bounds("eval-result-table-cell-0-result")
            .is_some()
    );
    assert!(vcx.debug_bounds("eval-result-table-cell-0-score").is_some());
    let viewport = vcx
        .debug_bounds("eval-result-table-scroll")
        .expect("horizontal scroll viewport");
    let table = vcx.debug_bounds("eval-result-table").expect("wide table");
    assert!(
        table.size.width > viewport.size.width,
        "all five columns stay horizontally reachable"
    );

    let score = vcx
        .debug_bounds("eval-result-table-sort-score")
        .expect("score header");
    vcx.simulate_click(score.center(), Modifiers::none());
    vcx.run_until_parked();
    let asc = [2, 4, 3, 1, 0].map(|row| vcx.debug_bounds(ROW_SELECTORS[row]).unwrap().top());
    assert!(
        asc.windows(2).all(|pair| pair[0] < pair[1]),
        "scores sort numerically ascending"
    );
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 2);
        assert_eq!(view.events()[0].event, "ely:change");
        assert_eq!(
            view.events()[0].value,
            json!({"name":"eval-sort","value":"score","column":"score","direction":"ascending"})
        );
        assert_eq!(view.events()[1].event, "ely:action");
        assert_eq!(
            view.events()[1].value,
            json!({"action":"sort-evaluations","column":"score","direction":"ascending"})
        );
    });

    let score = vcx.debug_bounds("eval-result-table-sort-score").unwrap();
    vcx.simulate_click(score.center(), Modifiers::none());
    vcx.run_until_parked();
    let desc = [0, 1, 3, 4, 2].map(|row| vcx.debug_bounds(ROW_SELECTORS[row]).unwrap().top());
    assert!(
        desc.windows(2).all(|pair| pair[0] < pair[1]),
        "second press sorts descending without an unsorted state"
    );
}

#[gpui::test]
fn disabled_eval_result_table_keeps_headers_visible_but_inert(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, screen(true), 390., 16.);
    let score = vcx
        .debug_bounds("eval-result-table-sort-score")
        .expect("disabled score header remains visible");
    let before = vcx.debug_bounds("eval-result-table-row-0").unwrap().top();
    vcx.simulate_click(score.center(), Modifiers::none());
    vcx.run_until_parked();
    assert_eq!(
        vcx.debug_bounds("eval-result-table-row-0").unwrap().top(),
        before
    );
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn eval_result_table_contains_score_content_and_reveals_last_column_with_touch_scroll(
    cx: &mut TestAppContext,
) {
    for (width, rem) in [
        (390., 16.),
        (820., 16.),
        (390., 16. * 53. / 17.),
        (820., 16. * 53. / 17.),
    ] {
        let (_, vcx) = load(cx, wide_screen(), width, rem);
        let table = vcx.debug_bounds("eval-result-table").expect("wide table");
        let row = vcx
            .debug_bounds("eval-result-table-row-0")
            .expect("wide table row");
        contains(table, row, "evaluation row within table border");
        for selector in [
            "eval-result-table-sort-case",
            "eval-result-table-sort-result",
            "eval-result-table-sort-score",
            "eval-result-table-sort-tokens",
            "eval-result-table-sort-time",
            "eval-result-table-sort-model",
            "eval-result-table-sort-suite",
            "eval-result-table-sort-commit",
            "eval-result-table-sort-owner",
            "eval-result-table-sort-tail",
        ] {
            contains(
                table,
                vcx.debug_bounds(selector).expect("declared table header"),
                selector,
            );
        }
        for selector in [
            "eval-result-table-cell-0-case",
            "eval-result-table-cell-0-result",
            "eval-result-table-cell-0-score",
            "eval-result-table-cell-0-tokens",
            "eval-result-table-cell-0-time",
            "eval-result-table-cell-0-model",
            "eval-result-table-cell-0-suite",
            "eval-result-table-cell-0-commit",
            "eval-result-table-cell-0-owner",
            "eval-result-table-cell-0-tail",
        ] {
            contains(
                row,
                vcx.debug_bounds(selector).expect("declared table cell"),
                selector,
            );
        }
        let score_cell = vcx
            .debug_bounds("eval-result-table-cell-0-score")
            .expect("score cell");
        let score = vcx
            .debug_bounds("eval-result-table-score-0-2")
            .expect("score content");
        let progress = vcx
            .debug_bounds("eval-result-table-score-progress-0-2")
            .expect("score progress");
        let label = vcx
            .debug_bounds("eval-result-table-score-label-0-2")
            .expect("score label");
        contains(score_cell, score, "score content");
        contains(score, progress, "score progress");
        contains(score, label, "score label");
        assert!(
            progress.right() <= label.left() || progress.bottom() <= label.top(),
            "score progress and its value must not overlap at {width}px / {rem}px-rem"
        );

        let scroll = vcx
            .debug_bounds("eval-result-table-scroll")
            .expect("horizontal scroll viewport");
        let tail = vcx
            .debug_bounds("eval-result-table-cell-0-tail")
            .expect("last caller cell");
        assert!(
            tail.right() > scroll.right(),
            "the last column begins outside the viewport at {width}px / {rem}px-rem"
        );
        vcx.simulate_event(ScrollEvent {
            position: scroll.center(),
            delta: ScrollDelta::Pixels(point(px(-10_000.), px(0.))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Touch,
        });
        vcx.run_until_parked();
        contains(
            scroll,
            vcx.debug_bounds("eval-result-table-cell-0-tail")
                .expect("last caller cell after touch scroll"),
            "last caller cell after touch scroll",
        );
    }
}

#[gpui::test]
fn eval_result_table_keeps_duplicate_columns_and_empty_rows_renderable(cx: &mut TestAppContext) {
    let (_, vcx) = load(cx, duplicate_empty_screen(), 390., 16.);
    assert!(vcx.debug_bounds("eval-result-table").is_some());
    assert!(vcx.debug_bounds("eval-result-table-sort-score-0").is_some());
    assert!(vcx.debug_bounds("eval-result-table-sort-score-1").is_some());
    assert!(vcx.debug_bounds("eval-result-table-row-0").is_none());
}
