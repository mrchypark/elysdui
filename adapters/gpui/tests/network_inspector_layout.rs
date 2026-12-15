use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    point, px, size, AppContext, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TestAppContext,
    TouchPhase,
};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "network-inspector-layout",
        "root": { "id": "network", "type": "debug/NetworkInspector", "props": {
            "requests": [
                { "method": "GET", "name": "ely.dev", "url": "https://ely.dev/", "status": 200, "kind": "document", "size": "18.4 KB", "start": 0, "duration": 120 },
                { "method": "GET", "name": "app.js", "url": "https://ely.dev/static/app.js", "status": 200, "kind": "script", "size": "212 KB", "start": 130, "duration": 240 },
                { "method": "GET", "name": "inter.woff2", "url": "https://ely.dev/static/inter.woff2", "status": 304, "kind": "font", "size": "0 B", "start": 140, "duration": 60 },
                { "method": "GET", "name": "quotes?symbol=ELY", "url": "https://api.ely.dev/v1/quotes?symbol=ELY", "status": 200, "kind": "fetch", "size": "2.3 KB", "start": 380, "duration": 95 },
                { "method": "POST", "name": "orders", "url": "https://api.ely.dev/v1/orders", "status": 503, "kind": "fetch", "size": "180 B", "start": 420, "duration": 310, "selected": true, "headers": [{ "name": "content-type", "value": "application/json" }], "body": "{ \"error\": \"orders are paused\" }" },
                { "method": "GET", "name": "stream", "url": "https://api.ely.dev/v1/stream", "kind": "fetch", "size": "0 B", "start": 500, "duration": 400 }
            ]
        }}
    }))
    .expect("valid NetworkInspector screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    width: f32,
    rem_size: f32,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let (view, vcx) = cx.add_window_view(move |window, _| {
        window.set_rem_size(px(rem_size));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(width), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn network_inspector_keeps_headers_reachable_and_rows_selectable_across_widths(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem_size) in [(390., 16.), (820., 16.), (390., 16. * 53. / 17.)] {
        let (view, vcx) = load(cx, width, rem_size);
        let scroll = vcx
            .debug_bounds("network-inspector-scroll")
            .expect("horizontal viewport");
        let name = vcx
            .debug_bounds("network-inspector-header-name")
            .expect("Name header");
        let status = vcx
            .debug_bounds("network-inspector-header-status")
            .expect("Status header");
        let waterfall = vcx
            .debug_bounds("network-inspector-header-waterfall")
            .expect("Waterfall header");
        assert!(
            name.size.width > px(0.),
            "Name keeps a column at {width}/{rem_size}"
        );
        assert!(
            name.size.height <= status.size.height + px(1.),
            "Name must remain one line at {width}/{rem_size}: {name:?} versus {status:?}"
        );
        assert!(vcx.debug_bounds("network-inspector-details").is_some());

        let needs_horizontal_scroll = waterfall.right() > scroll.right();
        if needs_horizontal_scroll {
            vcx.simulate_event(ScrollEvent {
                position: scroll.center(),
                delta: ScrollDelta::Pixels(point(px(-10000.), px(0.))),
                modifiers: Modifiers::none(),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Touch,
            });
            vcx.run_until_parked();
            let waterfall = vcx
                .debug_bounds("network-inspector-header-waterfall")
                .expect("Waterfall after horizontal scroll");
            if waterfall.size.width <= scroll.size.width {
                assert!(
                    waterfall.left() >= scroll.left() && waterfall.right() <= scroll.right(),
                    "horizontal scroll must expose Waterfall at {width}/{rem_size}: {waterfall:?} in {scroll:?}"
                );
            } else {
                assert!(
                    waterfall.right() <= scroll.right(),
                    "max horizontal scroll must expose Waterfall's far edge at {width}/{rem_size}: {waterfall:?} in {scroll:?}"
                );
            }

            vcx.simulate_event(ScrollEvent {
                position: scroll.center(),
                delta: ScrollDelta::Pixels(point(px(10000.), px(0.))),
                modifiers: Modifiers::none(),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Touch,
            });
            vcx.run_until_parked();
            let name = vcx
                .debug_bounds("network-inspector-header-name")
                .expect("Name header after reverse horizontal scroll");
            assert!(
                name.left() >= scroll.left() && name.left() < scroll.right(),
                "reverse horizontal scroll must expose the Name header at {width}/{rem_size}: {name:?} in {scroll:?}"
            );
        } else {
            assert!(
                waterfall.left() >= scroll.left() && waterfall.right() <= scroll.right(),
                "Waterfall must fit when horizontal overflow is unnecessary at {width}/{rem_size}: {waterfall:?} in {scroll:?}"
            );
        }
        let name = vcx
            .debug_bounds("network-inspector-name-4")
            .expect("selected request name");
        vcx.simulate_click(name.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert!(view
                .events()
                .iter()
                .any(|event| { event.event == "change" && event.value == json!(4) }));
        });
    }
}
