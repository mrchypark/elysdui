use ely_gpui_component::{init_for_tests, theme::Theme, typography::Typewriter};
use gpui::{Context, IntoElement, ParentElement, Render, TestAppContext, Window, div};

struct Host { text: &'static str }
impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(Typewriter::new("typing", self.text))
    }
}
#[gpui::test]
fn empty_and_reduced_motion_typewriter_do_not_animate_zero_duration(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for reduced in [false, true] {
        cx.update(|cx| Theme::update(cx, |theme| theme.reduced_motion = reduced));
        for text in ["", "Hello 한글 ✨"] {
            let (_, vcx) = cx.add_window_view(move |_, _| Host { text });
            vcx.run_until_parked();
        }
    }
}
