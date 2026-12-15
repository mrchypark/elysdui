use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(props: Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "theme-caller-contract",
        "root": {"id": "theme", "type": "theme/ThemeEditor", "props": props},
    }))
    .expect("valid ThemeEditor screen")
}

fn caller_props(
    density: &str,
    radius: f64,
    font_scale: f64,
    high_contrast: bool,
    reduced_motion: bool,
    accent: &str,
) -> Value {
    json!({
        "density": density,
        "radius": radius,
        "fontScale": font_scale,
        "highContrast": high_contrast,
        "reducedMotion": reduced_motion,
        "colors": [
            {"label": "Accent", "token": "--accent", "color": accent},
            {"label": "Unsupported", "token": "--caller-ink", "color": "#445566"},
        ],
    })
}

fn last_change(view: &CatalogueView) -> Value {
    view.events()
        .iter()
        .rev()
        .find(|event| event.event == "change" || event.event == "ely:change")
        .expect("ThemeEditor change event")
        .value
        .clone()
}

#[gpui::test]
fn theme_editor_seeds_supported_caller_draft_and_emits_the_complete_draft(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(600.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(caller_props("compact", 0.75, 1.25, true, true, "#112233")),
                window,
                cx,
            )
            .expect("valid ThemeEditor manifest screen loads")
        })
    });
    vcx.run_until_parked();

    let comfortable = vcx
        .debug_bounds("segment Comfortable")
        .expect("ThemeEditor density control");
    vcx.simulate_click(comfortable.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        let value = last_change(view);
        assert_eq!(value["density"], "comfortable");
        assert_eq!(value["radiusScale"], 0.75);
        assert_eq!(value["fontScale"], 1.25);
        assert_eq!(value["highContrast"], true);
        assert_eq!(value["reducedMotion"], true);
        assert_eq!(value["colors"]["accent"], "#112233");
        assert!(value["colors"].get("caller_ink").is_none());
    });
}

#[gpui::test]
fn theme_editor_replacement_uses_new_caller_props(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(600.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(caller_props("compact", 0.75, 1.25, true, true, "#112233")),
                window,
                cx,
            )
            .expect("valid ThemeEditor manifest screen loads")
        })
    });
    vcx.run_until_parked();

    let comfortable = vcx
        .debug_bounds("segment Comfortable")
        .expect("ThemeEditor density control");
    vcx.simulate_click(comfortable.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(caller_props("standard", 1.5, 0.9, false, false, "#AABBCC")),
                window,
                cx,
            )
            .expect("valid ThemeEditor manifest screen loads")
        })
    });
    vcx.run_until_parked();

    let compact = vcx
        .debug_bounds("segment Compact")
        .expect("ThemeEditor density control after rerender");
    vcx.simulate_click(compact.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        let value = last_change(view);
        assert_eq!(value["density"], "compact");
        assert_eq!(value["radiusScale"], 1.5);
        assert_eq!(value["fontScale"], 0.9);
        assert_eq!(value["highContrast"], false);
        assert_eq!(value["reducedMotion"], false);
        assert_eq!(value["colors"]["accent"], "#AABBCC");
    });
}

#[gpui::test]
fn theme_editor_same_supported_props_preserve_local_edits(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(600.)));
    let props = caller_props("compact", 0.75, 1.25, true, true, "#112233");
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(props.clone()), window, cx)
                .expect("valid ThemeEditor manifest screen loads")
        })
    });
    vcx.run_until_parked();

    let contrast = vcx.debug_bounds("switch-High contrast").expect("named high contrast switch");
    vcx.simulate_click(contrast.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert_eq!(last_change(view)["highContrast"], false, "the actual switch must change before testing rerender persistence"));

    vcx.update(|_, cx| view.update(cx, |_, cx| cx.notify()));
    vcx.run_until_parked();

    let comfortable = vcx
        .debug_bounds("segment Comfortable")
        .expect("ThemeEditor density control after same-prop rerender");
    vcx.simulate_click(comfortable.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        let value = last_change(view);
        assert_eq!(value["highContrast"], false);
        assert_eq!(value["reducedMotion"], true);
        assert_eq!(value["fontScale"], 1.25);
        assert_eq!(value["colors"]["accent"], "#112233");
    });
}

#[gpui::test]
fn theme_editor_clamps_out_of_range_slider_seeds_before_emitting(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(600.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(caller_props("standard", 1.0e300, -1.0e300, false, false, "#112233")),
                window,
                cx,
            )
            .expect("valid ThemeEditor manifest screen loads")
        })
    });
    vcx.run_until_parked();

    let compact = vcx
        .debug_bounds("segment Compact")
        .expect("ThemeEditor density control");
    vcx.simulate_click(compact.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        let value = last_change(view);
        assert_eq!(value["radiusScale"], 2.0);
        assert_eq!(value["fontScale"], 0.85);
    });
}
