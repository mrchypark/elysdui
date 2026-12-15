use ely_gpui_component::{buttons::Button, init_for_tests, motion::Flip};
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Pixels, Render,
    StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext, Window, div, px, size,
};

struct FlipHost {
    order: Vec<&'static str>,
    heights: [f32; 3],
    row_clicks: usize,
    adds: usize,
}

impl FlipHost {
    fn height(&self, key: &str) -> f32 {
        match key {
            "a" => self.heights[0],
            "b" => self.heights[1],
            "c" => self.heights[2],
            _ => unreachable!("fixture keys are fixed"),
        }
    }
}

impl Render for FlipHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut flip = Flip::new("flip-layout-regression");
        for key in self.order.clone() {
            let height = self.height(key);
            flip = flip.row(
                key,
                div()
                    .id((gpui::ElementId::from("flip-row"), key))
                    .debug_selector(move || format!("flip-row-{key}"))
                    .w_full()
                    .h(px(height))
                    .on_click(cx.listener(|view, _, _, _| view.row_clicks += 1)),
            );
        }
        div()
            .id("flip-layout-root")
            .debug_selector(|| "flip-layout-root".into())
            .w(px(320.))
            .flex()
            .flex_col()
            .child(flip)
            .child(
                Button::new("flip-end-add", "Add row")
                    .debug_selector(|| "flip-end-add".into())
                    .on_click(cx.listener(|view, _, _, _| view.adds += 1)),
            )
    }
}

fn bounds(vcx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<Pixels> {
    vcx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
}

fn draw(vcx: &mut VisualTestContext) {
    for _ in 0..3 {
        vcx.run_until_parked();
        vcx.update(|window, _| window.refresh());
    }
    vcx.run_until_parked();
}

fn assert_contained(vcx: &mut VisualTestContext) {
    let root = bounds(vcx, "flip-layout-root");
    let end = bounds(vcx, "flip-end-add");
    let mut bottom = root.top();
    for selector in ["flip-row-a", "flip-row-b", "flip-row-c"] {
        let row = bounds(vcx, selector);
        assert!(
            row.top() >= root.top() && row.bottom() <= root.bottom(),
            "{selector} {row:?} escapes {root:?}"
        );
        if row.bottom() > bottom {
            bottom = row.bottom();
        }
    }
    assert!(
        end.top() >= bottom && end.bottom() <= root.bottom(),
        "end control {end:?} overlaps rows ending at {bottom:?} in {root:?}"
    );
}

fn assert_stacked(vcx: &mut VisualTestContext) {
    let a = bounds(vcx, "flip-row-a");
    let b = bounds(vcx, "flip-row-b");
    let c = bounds(vcx, "flip-row-c");
    assert_eq!(a.bottom(), b.top(), "same-order rows must not interpolate");
    assert_eq!(b.bottom(), c.top(), "same-order rows must not interpolate");
}

#[gpui::test]
fn flip_contains_rows_and_never_routes_a_row_press_to_the_end_control(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| FlipHost {
        order: vec!["a", "b", "c"],
        heights: [56., 44., 36.],
        row_clicks: 0,
        adds: 0,
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    assert_contained(vcx);
    assert_stacked(vcx);
    draw(vcx);
    assert_contained(vcx);

    vcx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.heights = [24., 20., 18.];
            cx.notify();
        });
    });
    draw(vcx);
    assert_contained(vcx);
    assert_stacked(vcx);

    vcx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.order = vec!["c", "a", "b"];
            view.heights = [22., 16., 48.];
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    assert_contained(vcx);

    for selector in ["flip-row-a", "flip-row-b", "flip-row-c"] {
        let position = bounds(vcx, selector).center();
        vcx.simulate_click(position, gpui::Modifiers::none());
        vcx.run_until_parked();
    }
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.row_clicks, 3);
        assert_eq!(view.adds, 0, "row presses must not reach Add row");
    });
}
