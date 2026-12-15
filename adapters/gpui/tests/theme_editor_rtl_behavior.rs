use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, point, px, size};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"theme-editor-rtl", "root":{
            "id":"theme", "type":"theme/ThemeEditor", "props":{
                "rtl":true, "density":"standard", "radius":0.75, "fontScale":1.0,
                "highContrast":false, "reducedMotion":false
            }
        }
    }))
    .expect("valid RTL ThemeEditor screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn inside(bounds: gpui::Bounds<gpui::Pixels>, width: f32) {
    assert!(
        bounds.left() >= px(0.) && bounds.right() <= px(width),
        "control stays inside the viewport: {bounds:?}"
    );
}

#[gpui::test]
fn rtl_theme_editor_mirrors_rows_and_keeps_controls_contained(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem, segments) in [
        (402., 16., false),
        (820., 16., true),
        (402., 16. * 53. / 17., false),
        (820., 16. * 53. / 17., false),
    ] {
        let (view, vcx) = cx.add_window_view(|window, _| {
            window.set_rem_size(px(rem));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(4000.)));
        load(&view, vcx);

        for (label_selector, control_selector) in [
            ("settings-label-Density", "settings-control-Density"),
            ("settings-label-Corners", "settings-control-Corners"),
            ("settings-label-Text size", "settings-control-Text size"),
            ("settings-label-Background", "settings-control-Background"),
        ] {
            let label_bounds = vcx
                .debug_bounds(label_selector)
                .expect("RTL setting label");
            let control_bounds = vcx
                .debug_bounds(control_selector)
                .expect("RTL setting control");
            inside(label_bounds, width);
            inside(control_bounds, width);
            assert!(
                control_bounds.top() >= label_bounds.bottom(),
                "stacked RTL control follows its label: {label_bounds:?}, {control_bounds:?}"
            );
        }
        let density = vcx
            .debug_bounds("density-selector")
            .expect("density control");
        let slider = vcx.debug_bounds("slider-track").expect("corner slider");
        inside(density, width);
        inside(slider, width);
        if segments {
            let comfortable = vcx
                .debug_bounds("segment Comfortable")
                .expect("left-most RTL density");
            let standard = vcx
                .debug_bounds("segment Standard")
                .expect("middle density");
            let compact = vcx
                .debug_bounds("segment Compact")
                .expect("right-most RTL density");
            assert!(
                comfortable.center().x < standard.center().x
                    && standard.center().x < compact.center().x,
                "RTL segments run Comfortable, Standard, Compact from left to right"
            );
        }
    }
}

#[gpui::test]
fn rtl_theme_editor_compact_density_and_slider_keep_logical_values(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(402.), px(4000.)));
    load(&view, vcx);

    let density = vcx
        .debug_bounds("density-selector")
        .expect("RTL density select");
    vcx.simulate_click(density.center(), Modifiers::none());
    vcx.run_until_parked();
    let marker = vcx.debug_bounds("option-check-option-0").expect("RTL selection marker");
    let label = vcx.debug_bounds("option-label-option-0").expect("RTL option label");
    assert!(marker.left() >= label.right(), "RTL marker follows the label on the right");
    let first = vcx.debug_bounds("option-row-option-0").expect("Compact first");
    let second = vcx.debug_bounds("option-row-option-1").expect("Standard second");
    let comfortable = vcx
        .debug_bounds("option-row-option-2")
        .expect("logical Comfortable density choice");
    assert!(first.bottom() <= second.top() && second.bottom() <= comfortable.top(), "popup keeps logical vertical order");
    vcx.simulate_click(comfortable.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("density change");
        assert_eq!(event.value["density"], "comfortable");
    });

    let slider = vcx.debug_bounds("settings-control-Corners").expect("corner slider control");
    vcx.simulate_click(
        point(slider.left() + px(2.), slider.center().y),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("slider change");
        assert_eq!(event.value["radiusScale"], 2.0);
        assert_eq!(event.value["density"], "comfortable");
    });
}
