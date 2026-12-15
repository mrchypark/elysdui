use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    point, px, size, AppContext, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TestAppContext,
    TouchPhase,
};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: serde_json::Value,
    width: f32,
    rem: f32,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "navigation-compact",
        "root": {"id": "flow", "type": kind, "props": props}
    }))
    .expect("valid compact navigation screen");
    let (view, vcx) = cx.add_window_view(move |window, _| {
        window.set_rem_size(px(rem));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(width), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn contains(outer: gpui::Bounds<gpui::Pixels>, inner: gpui::Bounds<gpui::Pixels>, name: &str) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{name} must be reachable in its root: {inner:?} in {outer:?}"
    );
}

fn in_viewport(bounds: gpui::Bounds<gpui::Pixels>, width: f32, name: &str) {
    assert!(
        bounds.left() >= px(0.)
            && bounds.right() <= px(width)
            && bounds.top() >= px(0.)
            && bounds.bottom() <= px(844.),
        "{name} must not rely on an unavailable host scroll: {bounds:?} at width {width}"
    );
}

#[gpui::test]
fn compact_navigation_keeps_toc_steps_and_wizard_controls_reachable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem) in [
        (390., 16.),
        (820., 16.),
        (390., 16. * 53. / 17.),
        (820., 16. * 53. / 17.),
    ] {
        let (_, vcx) = load(
            cx,
            "navigation/Anchor",
            json!({"items": [
                {"value":"overview","label":"Overview","content":"Overview content."},
                {"value":"details","label":"Details","content":"Details content."},
                {"value":"review","label":"Review","content":"Review content."}
            ]}),
            width,
            rem,
        );
        let root = vcx.debug_bounds("cat-screen-root").expect("screen root");
        in_viewport(root, width, "TOC root");
        let toc = vcx.debug_bounds("anchor-toc-flow").expect("TOC links");
        let body = vcx
            .debug_bounds("anchor-body-flow")
            .expect("TOC document viewport");
        contains(root, toc, "TOC links");
        contains(root, body, "TOC document viewport");
        vcx.simulate_event(ScrollEvent {
            position: body.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-10000.))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Touch,
        });
        vcx.run_until_parked();
        contains(
            body,
            vcx.debug_bounds("anchor-section-flow-2")
                .expect("last document section after scroll"),
            "last TOC destination",
        );

        let (view, vcx) = load(
            cx,
            "navigation/Steps",
            json!({"items": [
                {"label":"Account setup","value":"account","selected":true},
                {"label":"Review plan details","value":"review"},
                {"label":"Confirm purchase","value":"confirm"}
            ]}),
            width,
            rem,
        );
        let root = vcx.debug_bounds("cat-screen-root").expect("screen root");
        in_viewport(root, width, "Steps root");
        let steps = vcx.debug_bounds("steps-root").expect("steps header");
        let review = vcx
            .debug_bounds("steps-step-flow-1")
            .expect("review step link");
        contains(root, steps, "steps header");
        contains(steps, review, "review step link");
        vcx.simulate_click(review.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.value("flow"), Some(&json!("review")));
            assert!(view
                .events()
                .iter()
                .any(|event| { event.event == "change" && event.value == json!("review") }));
        });

        let (view, vcx) = load(
            cx,
            "navigation/Wizard",
            json!({"actionLabel":"Continue", "items": [
                {"label":"Account setup","value":"account","selected":true,"stageContent":"Account content"},
                {"label":"Review plan details","value":"review","stageContent":"Review content"},
                {"label":"Confirm purchase","value":"confirm","stageContent":"Confirm content"}
            ]}),
            width,
            rem,
        );
        let root = vcx.debug_bounds("cat-screen-root").expect("screen root");
        in_viewport(root, width, "Wizard root");
        let wizard = vcx.debug_bounds("wizard-root-flow").expect("wizard");
        let next = vcx.debug_bounds("wizard-next-flow").expect("wizard action");
        let step = vcx
            .debug_bounds("steps-step-flow-0")
            .expect("wizard header link");
        contains(root, wizard, "wizard");
        contains(wizard, step, "wizard header link");
        contains(wizard, next, "wizard action");
        vcx.simulate_click(next.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.value("flow"), Some(&json!("review")));
            assert!(view
                .events()
                .iter()
                .any(|event| { event.event == "change" && event.value == json!("review") }));
        });
    }
}
