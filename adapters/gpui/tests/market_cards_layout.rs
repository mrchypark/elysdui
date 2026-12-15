use ely_gpui_component::{finance::MarketOverview, init_for_tests};
use gpui::{
    div, px, AppContext as _, Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window,
};

struct MarketCardsHost;

impl Render for MarketCardsHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(402.)).child(
            MarketOverview::new("phone-market-overview")
                .index(
                    ("EGX 500", "Broad market"),
                    (5_812.40, 5_771.42),
                    [5_760., 5_812.],
                )
                .index(
                    ("EGX Tech", "Technology"),
                    (19_440.10, 19_397.43),
                    [19_360., 19_440.],
                )
                .index(
                    ("EGX Small", "Small companies"),
                    (2_231.80, 2_235.38),
                    [2_220., 2_236.],
                ),
        )
    }
}

#[gpui::test]
fn market_overview_stacks_quote_cards_at_phone_width(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (_, cx) = cx.add_window_view(|_, _| MarketCardsHost);
    cx.run_until_parked();

    let cards = ["market-overview-card-0", "market-overview-card-1", "market-overview-card-2"].into_iter()
        .map(|selector| cx.debug_bounds(selector).expect("market card"))
        .collect::<Vec<_>>();
    for card in &cards {
        assert!(
            card.size.width >= px(240.),
            "phone cards keep enough width for their content"
        );
    }
    for pair in cards.windows(2) {
        assert!(
            pair[0].bottom() <= pair[1].top(),
            "phone cards occupy separate rows instead of overlapping"
        );
    }
}
