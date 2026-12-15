use ely_gpui_component::{
    init_for_tests,
    tables::{Cell, Column, DataTable, Row},
};
use gpui::{
    AppContext as _, Context, IntoElement, Modifiers, ParentElement, Pixels, Render, ScrollDelta,
    ScrollEvent, Styled, TestAppContext, Window, div, px, size,
};

const CELL_SELECTORS: [&str; 7] = [
    "table-cell row-0 owner",
    "table-cell row-0 status",
    "table-cell row-0 region",
    "table-cell row-0 revenue",
    "table-cell row-0 growth",
    "table-cell row-0 trend",
    "table-cell row-0 quota",
];

struct TableHost {
    width: Pixels,
}

impl Render for TableHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let columns = [
            Column::new("owner", "Owner"),
            Column::new("status", "Status"),
            Column::new("region", "Region"),
            Column::new("revenue", "Revenue").end(),
            Column::new("growth", "Growth").end(),
            Column::new("trend", "Trend"),
            Column::new("quota", "Quota").end(),
        ];
        div()
            .w(self.width)
            .child(
                DataTable::new("table-cell-layout", columns).rows(vec![Row::new(
                    "row-0",
                    [
                        Cell::Text("A deliberately long owner name".into()),
                        Cell::Text("Live".into()),
                        Cell::Text("Americas".into()),
                        Cell::Text("$83,221".into()),
                        Cell::Text("10.5%".into()),
                        Cell::Text("Upward".into()),
                        Cell::Text("$120,000".into()),
                    ],
                )]),
            )
    }
}

#[gpui::test]
fn table_columns_keep_separate_frames_and_sideways_reachability(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (width, rem) in [
        (px(402.), px(16.)),
        (px(402.), px(16. * 53. / 17.)),
        (px(820.), px(16.)),
        (px(820.), px(16. * 53. / 17.)),
    ] {
        let (_, cx) = cx.add_window_view(move |window, _| {
            window.set_rem_size(rem);
            TableHost { width }
        });
        cx.simulate_resize(size(width, px(874.)));
        cx.run_until_parked();

        let cells: Vec<_> = CELL_SELECTORS
            .iter()
            .map(|&selector| cx.debug_bounds(selector).expect("table cell"))
            .collect();
        for pair in cells.windows(2) {
            assert!(
                pair[0].right() <= pair[1].left(),
                "adjacent cell frames must not overlap: {:?} then {:?}",
                pair[0],
                pair[1]
            );
        }

        let quota_before = cells.last().expect("quota cell").left();
        if quota_before > width {
            cx.simulate_event(ScrollEvent {
                position: cells[0].center(),
                delta: ScrollDelta::Pixels(gpui::point(px(-10_000.), px(0.))),
                modifiers: Modifiers::none(),
                touch_phase: gpui::TouchPhase::Moved,
                source: Default::default(),
            });
            cx.run_until_parked();
        }
        let quota = cx
            .debug_bounds("table-cell row-0 quota")
            .expect("quota cell after horizontal scroll");
        assert!(
            // The final border can land on a half logical pixel after scroll rounding.
            quota.left() >= px(-1.) && quota.right() <= width + px(1.),
            "the final column must be completely reachable inside the viewport: {quota:?} at {width:?}"
        );
    }
}
