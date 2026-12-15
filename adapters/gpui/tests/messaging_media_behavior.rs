use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    props: serde_json::Value,
) -> (&'a mut gpui::VisualTestContext, gpui::Entity<CatalogueView>) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "messaging-media",
        "root": {"id": "share", "type": "messaging/ScreenShareView", "props": props}
    }))
    .expect("valid ScreenShareView screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (vcx, view)
}

#[gpui::test]
fn screen_share_keeps_caller_participant_tiles(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (vcx, _) = load(
        cx,
        json!({
            "presenter": "Ana Lima",
            "ratio": 1.6,
            "items": [
                {"label":"Ben Ito","avatar":"BI","muted":true,"ratio":"1.5"},
                {"label":"Chloé Martin","avatar":"CM","speaking":true,"ratio":"1.25"}
            ]
        }),
    );

    let first = vcx
        .debug_bounds("catalogue-screen-share-screen-share-share-tile-0")
        .expect("first caller item renders as a ScreenShareView child");
    let second = vcx
        .debug_bounds("catalogue-screen-share-screen-share-share-tile-1")
        .expect("second caller item renders as a ScreenShareView child");
    assert!(
        first.size.height < second.size.height,
        "caller ratios 1.5 and 1.25 produce distinct native ParticipantTile heights"
    );
    assert!(
        vcx.debug_bounds("tile-muted screen-share-share-tile-0")
            .is_some(),
        "muted is passed to the first native ParticipantTile"
    );
    assert!(
        vcx.debug_bounds("tile-speaking screen-share-share-tile-1")
            .is_some(),
        "speaking is passed to the second native ParticipantTile"
    );
    assert!(
        vcx.debug_bounds("tile-speaking screen-share-share-tile-0")
            .is_none(),
        "the muted-only tile does not invent speaking"
    );
    assert!(
        vcx.debug_bounds("tile-muted screen-share-share-tile-1")
            .is_none(),
        "the speaking-only tile does not invent muted"
    );
}
