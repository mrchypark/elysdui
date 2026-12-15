use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{TestAppContext, px, size};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "billing-compact-layout",
        "root": {"id": "billing", "type": "account/BillingHistory", "props": {
            "items": [{
                "value": "sept",
                "description": "Professional monthly subscription",
                "date": "1 September 2026",
                "amount": "20.00",
                "status": "due"
            }]
        }}
    }))
    .expect("valid BillingHistory compact-layout screen")
}

fn contains(
    outer: gpui::Bounds<gpui::Pixels>,
    inner: gpui::Bounds<gpui::Pixels>,
    selector: &str,
) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{selector} must stay inside its invoice row: {inner:?} in {outer:?}"
    );
}

#[gpui::test]
fn billing_history_wraps_caller_details_without_covering_metadata_or_download(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem) in [
        (402., 16.),
        (820., 16.),
        (402., 16. * 53. / 17.),
        (820., 16. * 53. / 17.),
    ] {
        let (view, vcx) = cx.add_window_view(move |window, _| {
            window.set_rem_size(px(rem));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(844.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
        });
        vcx.run_until_parked();

        let row = vcx.debug_bounds("billing-history-row-sept").expect("invoice row");
        let details = vcx.debug_bounds("billing-history-details-sept").expect("invoice details");
        let description = vcx.debug_bounds("billing-history-description-sept").expect("description");
        let date = vcx.debug_bounds("billing-history-date-sept").expect("date");
        let metadata = vcx.debug_bounds("billing-history-metadata-sept").expect("amount and state");
        let download = vcx.debug_bounds("billing-history-download-sept").expect("download action");

        for (selector, bounds) in [
            ("billing-history-details-sept", details),
            ("billing-history-description-sept", description),
            ("billing-history-date-sept", date),
            ("billing-history-metadata-sept", metadata),
            ("billing-history-download-sept", download),
        ] {
            contains(row, bounds, selector);
            assert!(
                bounds.left() >= px(0.) && bounds.right() <= px(width),
                "{selector} must remain within the {width}px viewport: {bounds:?}"
            );
        }
        assert!(
            description.bottom() <= date.top(),
            "description must stack above the full date at {width}px/{rem}px: {description:?}, {date:?}"
        );
        assert!(
            details.right() <= metadata.left() || details.bottom() <= metadata.top(),
            "details and amount/state must not overlap at {width}px/{rem}px: {details:?}, {metadata:?}"
        );
        assert!(
            metadata.right() <= download.left() || metadata.bottom() <= download.top(),
            "amount/state and the download target must not overlap at {width}px/{rem}px: {metadata:?}, {download:?}"
        );
        if width == 402. && rem > 16. {
            assert!(
                description.size.height > px(rem),
                "maximum-font description must wrap instead of ellipsizing: {description:?}"
            );
            assert!(
                date.size.height > px(rem * 0.7),
                "maximum-font date must retain a readable line: {date:?}"
            );
        }
    }
}
