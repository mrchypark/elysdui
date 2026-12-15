use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

#[gpui::test]
fn theme_controls_fit_phone_and_tablet_at_maximum_type(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    for width in [402., 820.] {
        let (view, vcx) = cx.add_window_view(|window, _| {
            window.set_rem_size(px(16. * 53. / 17.));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(4000.)));
        let screen: Screen = serde_json::from_value(json!({
            "version":"1", "id":"theme-layout", "root":{
                "id":"theme", "type":"theme/ThemeEditor",
                "props":{"density":"standard", "radius":0.75, "fontScale":1.25}
            }
        }))
        .unwrap();
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
        });
        vcx.run_until_parked();
        for (label, control) in [
            ("settings-label-Density", "settings-control-Density"),
            ("settings-label-Corners", "settings-control-Corners"),
            ("settings-label-Text size", "settings-control-Text size"),
        ] {
            let label = vcx.debug_bounds(label).expect("setting label");
            let control = vcx.debug_bounds(control).expect("setting control");
            assert!(
                control.left() >= px(0.) && control.right() <= px(width),
                "control stays in the viewport: {control:?}"
            );
            assert!(
                control.top() >= label.bottom() && control.top() - label.bottom() <= px(8.01),
                "touch spacing stays bounded when text grows: {label:?}, {control:?}"
            );
        }
        let track = vcx
            .debug_bounds("slider-track")
            .expect("text scale slider track");
        assert!(
            track.left() >= px(0.) && track.right() <= px(width),
            "the actual slider must fit, including its fixed-width wrapper: {track:?}"
        );
        assert!(
            vcx.debug_bounds("segment Comfortable").is_none(),
            "large density labels use a menu"
        );
        let density = vcx.debug_bounds("density-selector").expect("density menu");
        vcx.simulate_click(density.center(), Modifiers::none());
        vcx.run_until_parked();
        let option = vcx
            .debug_bounds("option-row-option-2")
            .expect("Comfortable is reachable");
        assert!(option.left() >= px(0.) && option.right() <= px(width));
        vcx.simulate_click(option.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.events().len(), 1);
            assert_eq!(view.events()[0].event, "change");
            assert_eq!(view.events()[0].value["density"], "comfortable");
            assert_eq!(view.events()[0].value["radiusScale"], 0.75);
        });
    }
}
