use base64::{Engine as _, engine::general_purpose::STANDARD};
use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Modifiers, TestAppContext, TouchDragEvent, TouchPhase, VisualTestContext, point,
    px, size,
};
use serde_json::json;

const PHONE_WIDTH: f32 = 390.0;
const PHONE_HEIGHT: f32 = 820.0;

fn screen(value: &str, disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "signature-behavior",
        "root": {
            "id": "form", "type": "form",
            "event": { "on": "submit", "action": "save-signature", "target": "result" },
            "children": [
                {
                    "id": "signature", "type": "forms/SignaturePad",
                    "event": { "on": "change", "action": "signature-change", "target": "result" },
                    "props": { "name": "signature", "value": value, "disabled": disabled }
                },
                { "id": "submit", "type": "basic/button", "props": { "type": "submit", "label": "Save" } },
                { "id": "result", "type": "region" }
            ]
        }
    }))
    .expect("valid SignaturePad screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    value: &str,
    disabled: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut VisualTestContext) {
    load_at_width(cx, value, disabled, PHONE_WIDTH)
}

fn load_at_width<'a>(
    cx: &'a mut TestAppContext,
    value: &str,
    disabled: bool,
    width: f32,
) -> (gpui::Entity<CatalogueView>, &'a mut VisualTestContext) {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(width), px(PHONE_HEIGHT)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(value, disabled), window, cx)
                .unwrap()
        })
    });
    settle(vcx);
    (view, vcx)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
    }
    cx.run_until_parked();
}

fn touch(
    cx: &mut VisualTestContext,
    phase: TouchPhase,
    start: gpui::Point<gpui::Pixels>,
    position: gpui::Point<gpui::Pixels>,
) {
    cx.simulate_event(TouchDragEvent {
        phase,
        start_position: start,
        position,
    });
    settle(cx);
}

fn draw(
    cx: &mut VisualTestContext,
    surface: gpui::Bounds<gpui::Pixels>,
    from: (f32, f32),
    to: (f32, f32),
) {
    let at = |(x, y): (f32, f32)| {
        point(
            surface.left() + px(f32::from(surface.size.width) * x),
            surface.top() + px(f32::from(surface.size.height) * y),
        )
    };
    let start = at(from);
    let end = at(to);
    touch(cx, TouchPhase::Started, start, start);
    touch(cx, TouchPhase::Moved, start, end);
    touch(cx, TouchPhase::Ended, start, end);
}

fn signature_value(vcx: &mut VisualTestContext, view: &gpui::Entity<CatalogueView>) -> String {
    let mut value = None;
    vcx.read_entity(view, |view, _| value = view.value("signature").cloned());
    value
        .and_then(|value| value.as_str().map(str::to_owned))
        .expect("SignaturePad value is a string")
}

fn decode_png(value: &str) -> image::RgbaImage {
    let bytes = STANDARD
        .decode(
            value
                .strip_prefix("data:image/png;base64,")
                .expect("SignaturePad emits a PNG data URL"),
        )
        .expect("valid base64 PNG");
    image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .expect("valid PNG")
        .to_rgba8()
}

fn has_ink_near(image: &image::RgbaImage, at: (f32, f32)) -> bool {
    let (x, y) = (
        (image.width() as f32 * at.0).round() as i32,
        (image.height() as f32 * at.1).round() as i32,
    );
    (-4..=4).any(|dy| {
        (-4..=4).any(|dx| {
            let (x, y) = (x + dx, y + dy);
            x >= 0
                && y >= 0
                && (x as u32) < image.width()
                && (y as u32) < image.height()
                && image.get_pixel(x as u32, y as u32)[3] != 0
        })
    })
}

#[gpui::test]
fn signature_touch_at_phone_and_tablet_widths_preserves_restored_ink(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for width in [390., 820.] {
        let (view, vcx) = load_at_width(cx, "", false, width);
        let surface = vcx
            .debug_bounds("signature-pad-surface")
            .expect("signature surface");
        assert!(surface.size.width > px(0.) && surface.size.width <= px(width));
        if width == 820. {
            assert!(surface.size.width > px(390.));
        }
        assert!(surface.bottom() <= px(PHONE_HEIGHT));

        draw(vcx, surface, (0.08, 0.20), (0.91, 0.78));
        let first = signature_value(vcx, &view);
        let first_png = decode_png(&first);
        let canvas = vcx
            .debug_bounds("signature-pad-canvas")
            .expect("measured signature canvas");
        assert_eq!(
            first_png.width(),
            f32::from(canvas.size.width).ceil() as u32
        );
        assert_eq!(
            first_png.height(),
            f32::from(canvas.size.height).ceil() as u32
        );
        assert!(
            has_ink_near(&first_png, (0.91, 0.78)),
            "ink reaches the far end"
        );

        vcx.update(|_, cx| {
            view.update(cx, |view, cx| view.set_value("signature", json!(first), cx))
        });
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        let surface = vcx
            .debug_bounds("signature-pad-surface")
            .expect("restored surface");
        draw(vcx, surface, (0.12, 0.80), (0.72, 0.18));
        let combined = decode_png(&signature_value(vcx, &view));
        assert!(
            has_ink_near(&combined, (0.91, 0.78)),
            "saved first stroke remains"
        );
        assert!(
            has_ink_near(&combined, (0.72, 0.18)),
            "second stroke is appended"
        );
    }
}

#[gpui::test]
fn typed_signature_clear_and_submit_use_the_named_string(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, "", false);
    let typed = vcx
        .debug_bounds("signature-pad-typed-input")
        .expect("typed signature input remains visible");
    vcx.simulate_click(typed.center(), Modifiers::none());
    vcx.simulate_input("Ada Lovelace");
    vcx.run_until_parked();
    assert_eq!(signature_value(vcx, &view), "Ada Lovelace");

    let surface = vcx
        .debug_bounds("signature-pad-surface")
        .expect("signature surface");
    draw(vcx, surface, (0.10, 0.25), (0.82, 0.75));
    assert!(signature_value(vcx, &view).starts_with("data:image/png;base64,"));
    let clear = vcx
        .debug_bounds("signature-pad-clear")
        .expect("clear button");
    vcx.simulate_click(clear.center(), Modifiers::none());
    vcx.run_until_parked();
    assert_eq!(
        signature_value(vcx, &view),
        "",
        "Clear removes saved ink and typed text"
    );

    let submit = vcx.debug_bounds("cat-btn-submit").expect("submit button");
    vcx.simulate_click(submit.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.update(|_, cx| {
        view.update(cx, |view, _| {
            let request = view.drain_actions().pop().expect("submit action");
            assert_eq!(request.action, "save-signature");
            assert_eq!(request.fields["signature"], vec![json!("")]);
        })
    });
}

#[gpui::test]
fn disabled_signature_pad_and_typed_input_are_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, "Locked", true);
    let surface = vcx
        .debug_bounds("signature-pad-surface")
        .expect("disabled surface");
    draw(vcx, surface, (0.10, 0.20), (0.85, 0.75));
    let typed = vcx
        .debug_bounds("signature-pad-typed-input")
        .expect("disabled typed input remains visible");
    vcx.simulate_click(typed.center(), Modifiers::none());
    vcx.simulate_input(" change");
    vcx.run_until_parked();
    assert_eq!(signature_value(vcx, &view), "Locked");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn invalid_saved_signature_png_reports_diagnostics_without_dropping_the_value(
    cx: &mut TestAppContext,
) {
    const INVALID_PNG: &str = "data:image/png;base64,not-base64";
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, INVALID_PNG, false);
    let surface = vcx
        .debug_bounds("signature-pad-surface")
        .expect("signature surface");
    draw(vcx, surface, (0.10, 0.20), (0.85, 0.75));

    assert_eq!(signature_value(vcx, &view), INVALID_PNG);
    assert!(
        vcx.debug_bounds("catalogue-validation").is_some(),
        "a PNG compositing failure is visible instead of silently dropping the draw"
    );
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.validation_error()
                .is_some_and(|error| error.contains("Saved signature PNG base64 decode failed")),
            "the displayed error identifies the failing PNG stage"
        );
        assert!(view.events().is_empty(), "failed encoding emits no change");
    });
}
