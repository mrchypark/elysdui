use ely_gpui_component::{charts::{GanttChart, Task}, init_for_tests};
use gpui::{Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window, div, px};
use jiff::civil::date;
struct Host;
impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w_full().child(GanttChart::new("schedule").w_full().task(
            Task::new("Research", date(2026,10,12), date(2026,11,30))
        ))
    }
}
#[gpui::test]
fn gantt_axis_labels_do_not_overlap_or_leave_the_viewport(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for width in [390., 820.] {
        for rem in [16., 16. * 53. / 17.] {
            let (_, vcx) = cx.add_window_view(|_, _| Host);
            vcx.simulate_resize(gpui::size(px(width), px(844.)));
            vcx.update(|window, _| window.set_rem_size(px(rem)));
            vcx.run_until_parked();
            // The chart measures its actual allocation before laying out its axis.
            vcx.update(|window, _| window.refresh());
            vcx.run_until_parked();
            let root = vcx.debug_bounds("chart-root").expect("chart");
            let mut labels = Vec::new();
            for selector in ["gantt-tick-0","gantt-tick-1","gantt-tick-2","gantt-tick-3","gantt-tick-4","gantt-tick-5","gantt-tick-6","gantt-tick-7","gantt-tick-8"] {
                if let Some(bounds) = vcx.debug_bounds(selector) { labels.push(bounds); }
            }
            assert!(!labels.is_empty(), "axis must retain a readable date label");
            for label in &labels {
                assert!(label.left() >= root.left() && label.right() <= root.right(), "{label:?} {root:?}");
            }
            for pair in labels.windows(2) { assert!(pair[0].right() < pair[1].left()); }
        }
    }
}
