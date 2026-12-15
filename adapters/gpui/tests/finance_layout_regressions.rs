use std::rc::Rc;

use ely_gpui_component::{
    finance::{Candle, CandlestickChart},
    init_for_tests,
};
use gpui::{
    AppContext as _, Context, IntoElement, ParentElement, Pixels, Render, Styled, TestAppContext,
    Window, div, px,
};
use jiff::Timestamp;

struct ChartHost {
    width: Pixels,
}

impl Render for ChartHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let candles = Rc::new(
            (0..30_i64)
                .map(|day| {
                    Candle::new(
                        Timestamp::from_second(day * 86_400).expect("day timestamp"),
                        (99.0, 100.0, 0.0, 100.0),
                        1_000.0,
                    )
                })
                .collect::<Vec<_>>(),
        );
        div().w(self.width).child(
            CandlestickChart::new("long-readout", candles)
                .title("A deliberately long market caption that must wrap before the plot begins")
                .h(px(240.)),
        )
    }
}

#[gpui::test]
fn candlestick_readout_flows_above_the_plot_at_phone_and_wide_widths(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for width in [px(402.), px(800.)] {
        let (_, cx) = cx.add_window_view(move |_, _| ChartHost { width });
        cx.run_until_parked();
        let header = cx.debug_bounds("chart-readout").expect("readout header");
        let plot = cx.debug_bounds("chart-root").expect("chart plot");
        assert!(
            header.bottom() <= plot.top(),
            "readout must finish before the plot"
        );
        assert!(
            plot.size.height > px(0.),
            "plot must retain positive height"
        );
        assert!(
            plot.bottom() <= header.top() + px(240.),
            "overall styled height is preserved"
        );
        let last_price = cx
            .debug_bounds("chart-last-price")
            .expect("last price pill");
        assert!(
            header.bottom() <= last_price.top(),
            "last price pill must not enter the readout header"
        );
    }
}
