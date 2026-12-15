use ely_gpui_component::{init_for_tests, theme::ActiveTheme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext};
use serde_json::json;

fn screen(kind: &str) -> Screen {
    let points = if kind == "bar" {
        json!([{"x":20,"y":40,"height":60,"label":"Q1"},{"x":100,"y":20,"width":0,"height":80,"label":"Q2"}])
    } else {
        json!([{"x":20,"y":40,"label":"Q1"},{"x":100,"y":20,"label":"Q2"}])
    };
    serde_json::from_value(json!({"version":"1","id":"basic-chart-screen","root":{"id":"chart","type":"basic/chart","props":{"type":kind,"label":"Quarterly revenue","points":points}}})).unwrap()
}

#[gpui::test]
fn basic_chart_switches_real_geometry_mode_and_keeps_caption_and_labels_visible(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for (kind, selector) in [
        ("bar", "basic-chart-chart-bar"),
        ("line", "basic-chart-chart-line"),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen(kind), window, cx).unwrap()
            })
        });
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds(selector).is_some(),
            "{kind} mode must render its own canvas host"
        );
        assert!(vcx.debug_bounds("basic-chart-chart-caption").is_some());
        assert!(vcx.debug_bounds("basic-chart-chart-label-0").is_some());
        assert!(vcx.debug_bounds("basic-chart-chart-label-1").is_some());
        let frame = vcx.debug_bounds(selector).unwrap();
        let (mut quads, scale) = vcx.update(|window, cx| {
            let accent: gpui::Background = cx.theme().colors.accent.into();
            (window.painted_quads().into_iter().filter(|quad| quad.background == accent).collect::<Vec<_>>(), window.scale_factor())
        });
        quads.sort_by(|left, right| left.bounds.origin.x.0.total_cmp(&right.bounds.origin.x.0));
        let sx = f32::from(frame.size.width) / 320. * scale;
        let sy = f32::from(frame.size.height) / 120. * scale;
        if kind == "bar" {
            assert_eq!(quads.len(), 2, "both bars must be painted");
            // GPUI snaps each painted rectangle edge to a device pixel.
            assert!((quads[0].bounds.origin.x.0 - (f32::from(frame.left()) * scale + 20. * sx)).abs() < 0.6, "frame={frame:?}, painted={:?}, scale={scale}", quads[0]);
            assert!((quads[0].bounds.origin.y.0 - (f32::from(frame.top()) * scale + 40. * sy)).abs() < 0.6);
            assert!((quads[0].bounds.size.width.0 - 16. * sx).abs() < 1.1);
            assert!((quads[0].bounds.size.height.0 - 60. * sy).abs() < 1.1);
            assert!((quads[1].bounds.size.width.0 - 16. * sx).abs() < 1.1, "zero width uses the documented default");
        } else {
            assert!(!quads.is_empty(), "line points must be painted even without bar heights");
            assert!(quads.iter().any(|quad| quad.corner_radii.top_left.0 > 0.), "line point markers must be round");
            // Rounded quads may be split into several paint primitives. Check
            // their complete visible extent instead of an internal piece count.
            let left = quads.iter().map(|q| q.bounds.left().0).fold(f32::INFINITY, f32::min);
            let right = quads.iter().map(|q| q.bounds.right().0).fold(f32::NEG_INFINITY, f32::max);
            let top = quads.iter().map(|q| q.bounds.top().0).fold(f32::INFINITY, f32::min);
            let bottom = quads.iter().map(|q| q.bounds.bottom().0).fold(f32::NEG_INFINITY, f32::max);
            assert!((left - (f32::from(frame.left()) * scale + 20. * sx - 3. * scale)).abs() < 1.1);
            assert!((right - (f32::from(frame.left()) * scale + 100. * sx + 3. * scale)).abs() < 1.1);
            assert!((top - (f32::from(frame.top()) * scale + 20. * sy - 3. * scale)).abs() < 1.1);
            assert!((bottom - (f32::from(frame.top()) * scale + 40. * sy + 3. * scale)).abs() < 1.1);
        }

    }
}
