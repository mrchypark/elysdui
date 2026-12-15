use ely_gpui_component::{data_display::Sparkline, init_for_tests};
use gpui::{AppContext, Context, IntoElement, ParentElement, Render, TestAppContext, Window, div};

struct SparkHost { values: Vec<f32> }

impl Render for SparkHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(Sparkline::new(self.values.clone())).child(Sparkline::new(self.values.clone()).bars())
    }
}

#[gpui::test]
fn empty_and_single_point_series_render_without_panicking(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for values in [vec![], vec![40.0], vec![40.0, 40.0]] {
        let (_, cx) = cx.add_window_view(move |_, _| SparkHost { values });
        cx.run_until_parked();
    }
}
