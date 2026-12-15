use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, TestAppContext};
use serde_json::json;

const MAX_REM: f32 = 16.0 * 53.0 / 17.0;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "carousel-layout", "root": {
            "id": "media", "type": "data/Carousel", "props": {"items": [
                {"label": "Editorial geometry study", "imageURL": "/assets/sample.svg"},
                {"label": "Second slide", "imageURL": "/assets/sample-before.svg"},
                {"label": "Third slide", "imageURL": "/assets/sample.svg"}
            ]}
        }
    }))
    .expect("valid carousel screen")
}

#[gpui::test]
fn caller_carousel_keeps_a_slide_viewport_at_maximum_font_size(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| {
        theme.touch_mode = true;
        theme.reduced_motion = true;
    }));
    let (view, mut vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(MAX_REM));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
    });
    vcx.run_until_parked();

    let viewport = vcx
        .debug_bounds("carousel-viewport")
        .expect("carousel slide viewport");
    let next = vcx
        .debug_bounds("carousel-arrow-next")
        .expect("carousel next arrow");
    assert!(
        viewport.size.height >= px(MAX_REM * 3.0),
        "the scaled caller carousel must retain room for max-font slide content: {viewport:?}"
    );
    assert!(
        next.top() >= viewport.bottom(),
        "the touch next arrow must not cover the caller slide: viewport={viewport:?}, next={next:?}"
    );
    let image = vcx.debug_bounds("cat-carousel-media-image-0").unwrap();
    let caption = vcx.debug_bounds("cat-carousel-media-caption-0").unwrap();
    assert!(caption.top() >= image.bottom(), "the caption must follow the image instead of covering it: {image:?}, {caption:?}");
    assert!(caption.bottom() <= viewport.bottom() && caption.right() <= viewport.right(), "the full caption stays inside its slide: {caption:?}, {viewport:?}");
    let active = vcx.debug_bounds("carousel-slide-0").unwrap();
    let next_slide = vcx.debug_bounds("carousel-slide-1").unwrap();
    let previous_slide = vcx.debug_bounds("carousel-slide-2").unwrap();
    assert!(next_slide.left() >= active.right(), "next slide must not bleed into the active slide: {next_slide:?}, {active:?}");
    assert!(previous_slide.right() <= active.left(), "previous slide must not bleed into the active slide: {previous_slide:?}, {active:?}");
    assert!(previous_slide.right() <= viewport.left(), "offscreen content must not show through the viewport border: {previous_slide:?}, {viewport:?}");
    assert!(next_slide.left() >= viewport.right(), "next slide must stay outside the complete clipped viewport: {next_slide:?}, {viewport:?}");
}
