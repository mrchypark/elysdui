use ely_gpui_component::{feedback::Callout, init_for_tests, primitives::Severity};
use gpui::{AppContext as _, Context, IntoElement, ParentElement, Pixels, Render, Styled, TestAppContext, Window, div, px};

struct CalloutHost { width: Pixels }

impl Render for CalloutHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(self.width).child(
            Callout::new(Severity::Info)
                .title("Callout for Northwind review")
                .child("The message must remain below its title at every supported text size."),
        )
    }
}

#[gpui::test]
fn callout_title_wraps_inside_its_width_before_the_body(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for width in [px(402.), px(820.)] {
        for rem in [px(16.), px(50.)] {
            let (_, cx) = cx.add_window_view(move |window, _| {
                window.set_rem_size(rem);
                CalloutHost { width }
            });
            cx.run_until_parked();
            let root = cx.debug_bounds("callout-root").expect("callout");
            let title = cx.debug_bounds("callout-title").expect("title");
            let body = cx.debug_bounds("callout-body").expect("body");
            assert!(title.right() <= root.right(), "title must fit the callout width");
            assert!(body.top() >= title.bottom(), "body must follow the wrapped title");
            assert!(body.right() <= root.right(), "body must fit the callout width");
            if width == px(402.) && rem == px(50.) {
                assert!(title.size.height > rem, "large title must wrap to multiple lines");
            }
        }
    }
}
