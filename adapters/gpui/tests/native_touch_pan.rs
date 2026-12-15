use std::path::PathBuf;

use ely_gpui_component::{
    canvas::{InfiniteCanvas, Viewport},
    init_for_tests,
    media::ImageViewer,
};
use gpui::{
    AppContext as _, Context, InteractiveElement, IntoElement, KeyUpEvent, Keystroke,
    ParentElement, Render, Styled, TestAppContext, TouchDragEvent, TouchPhase, VisualTestContext,
    Window, div, point, px,
};

const VIEWPORT_WIDTH: f32 = 390.0;

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
    }
    cx.run_until_parked();
}

fn native_png(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("elysdui-native-touch-{name}.png"));
    // Preserve the original pan fixture dimensions without a sibling checkout.
    image::RgbImage::from_fn(2400, 1260, |x, y| image::Rgb([x as u8, y as u8, 128]))
        .save(&path)
        .expect("writes the native pan fixture");
    path
}

fn press(key: &str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(key);
    settle(cx);
    let os = cx.update(|_, app| app.platform_info().os);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse_with_os(key, os).expect("a key"),
    });
    settle(cx);
}

struct ImageHost {
    source: PathBuf,
}

impl Render for ImageHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(VIEWPORT_WIDTH))
            .h(px(360.0))
            .child(ImageViewer::new("native-touch-viewer", self.source.clone()))
    }
}

fn touch(
    cx: &mut VisualTestContext,
    phase: TouchPhase,
    start: gpui::Point<gpui::Pixels>,
    position: gpui::Point<gpui::Pixels>,
) {
    cx.update(|window, app| {
        window.dispatch_event(
            gpui::PlatformInput::TouchDrag(TouchDragEvent {
                phase,
                start_position: start,
                position,
            }),
            app,
        )
    });
    settle(cx);
}

#[gpui::test]
fn native_touch_drag_moves_image_picture_at_a_390_point_viewport(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (_, cx) = cx.add_window_view(|_, _| ImageHost {
        source: native_png("viewer"),
    });
    settle(cx);

    let stage = cx
        .debug_bounds("image-viewer-stage")
        .expect("the public ImageViewer renders its stage");
    assert_eq!(
        stage.size.width,
        px(VIEWPORT_WIDTH),
        "the test uses a 390-point viewport"
    );
    cx.simulate_click(stage.center(), gpui::Modifiers::none());
    for _ in 0..3 {
        press("=", cx);
    }

    let start = stage.center();
    let end = start - point(px(40.0), px(0.0));
    let before = cx
        .debug_bounds("image-viewer-picture")
        .expect("the decoded PNG renders as a picture");
    assert!(
        before.size.width > stage.size.width,
        "the test picture must overhang before a pan can change its bounds"
    );
    touch(cx, TouchPhase::Started, start, start);
    touch(cx, TouchPhase::Moved, start, end);
    touch(cx, TouchPhase::Ended, start, end);
    let moved = cx
        .debug_bounds("image-viewer-picture")
        .expect("the picture remains rendered");
    assert!(
        moved.left() < before.left(),
        "TouchDrag Started/Moved/Ended must move the rendered picture"
    );

    let cancel_start = stage.center();
    let cancel_move = cancel_start - point(px(12.0), px(0.0));
    touch(cx, TouchPhase::Started, cancel_start, cancel_start);
    touch(cx, TouchPhase::Moved, cancel_start, cancel_move);
    touch(cx, TouchPhase::Cancelled, cancel_start, cancel_move);
    let after_cancel = cx
        .debug_bounds("image-viewer-picture")
        .expect("cancelling keeps the rendered picture");
    touch(
        cx,
        TouchPhase::Moved,
        cancel_start,
        cancel_start - point(px(100.0), px(0.0)),
    );
    assert_eq!(
        cx.debug_bounds("image-viewer-picture"),
        Some(after_cancel),
        "a cancelled touch drag must not continue panning the picture"
    );
}

struct CanvasHost {
    heard: Vec<Viewport>,
}

impl Render for CanvasHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.entity();
        div()
            .debug_selector(|| "native-touch-canvas-viewport".into())
            .w(px(VIEWPORT_WIDTH))
            .h(px(300.0))
            .child(
                InfiniteCanvas::new("native-touch-canvas", Viewport::new(0.0, 0.0, 1.0))
                    .on_viewport(move |viewport, _, app| {
                        owner.update(app, |host, app| {
                            host.heard.push(viewport);
                            app.notify();
                        });
                    }),
            )
    }
}

#[gpui::test]
fn native_touch_drag_pans_canvas_at_a_390_point_viewport_and_stops_after_cancel(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (host, cx) = cx.add_window_view(|_, _| CanvasHost { heard: Vec::new() });
    settle(cx);
    let viewport = cx
        .debug_bounds("native-touch-canvas-viewport")
        .expect("the public InfiniteCanvas renders its 390-point viewport");
    assert_eq!(viewport.size.width, px(VIEWPORT_WIDTH));

    let start = point(px(200.0), px(150.0));
    let end = point(px(150.0), px(130.0));
    touch(cx, TouchPhase::Started, start, start);
    touch(cx, TouchPhase::Moved, start, end);
    touch(cx, TouchPhase::Ended, start, end);
    cx.read_entity(&host, |host, _| {
        let view = host.heard.last().expect("a public viewport callback");
        assert_eq!(
            (view.x, view.y),
            (50.0, 20.0),
            "TouchDrag Started/Moved/Ended must pan the public canvas geometry"
        );
    });

    let cancel_start = point(px(200.0), px(150.0));
    let cancel_move = point(px(180.0), px(140.0));
    touch(cx, TouchPhase::Started, cancel_start, cancel_start);
    touch(cx, TouchPhase::Moved, cancel_start, cancel_move);
    touch(cx, TouchPhase::Cancelled, cancel_start, cancel_move);
    let after_cancel = cx.read_entity(&host, |host, _| host.heard.clone());
    touch(
        cx,
        TouchPhase::Moved,
        cancel_start,
        point(px(100.0), px(100.0)),
    );
    assert_eq!(
        cx.read_entity(&host, |host, _| host.heard.clone()),
        after_cancel,
        "a cancelled touch drag must not continue emitting canvas viewport changes"
    );
}
