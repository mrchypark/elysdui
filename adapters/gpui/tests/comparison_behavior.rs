use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Modifiers, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, point, px,
};
use serde_json::json;

fn comparison_screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "comparison-behavior",
        "root": {"id": "root", "type": "layout/Stack", "children": [{
            "id": "comparison", "type": "data/Comparison",
            "props": {
                "plans": [
                    {"label": "Starter"},
                    {"label": "Growth", "featured": true},
                    {"label": "Scale"},
                    {"label": "Enterprise"}
                ],
                "features": [
                    {"label": "Storage", "values": ["1 GB", "100 GB", "1 TB", "Unlimited"]},
                    {"label": "Priority support", "values": ["—", "—", "✓", "✓"]}
                ]
            }
        }]}
    }))
    .expect("valid comparison screen")
}

#[gpui::test]
fn comparison_keeps_all_declared_plans_and_feature_values_at_phone_width(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(comparison_screen(), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();

    let scroll = vcx
        .debug_bounds("cat-comparison-comparison-scroll")
        .expect("comparison has a horizontally-scrollable rendered container");
    let last_plan = vcx
        .debug_bounds("cat-comparison-comparison-plan-3")
        .expect("the fourth caller plan is rendered");
    assert!(
        last_plan.right() > scroll.right(),
        "the fourth caller plan begins outside the phone viewport"
    );
    let last_value = vcx
        .debug_bounds("cat-comparison-comparison-value-1-3")
        .expect("the fourth caller feature value is rendered");
    assert!(
        last_value.right() > scroll.right(),
        "the fourth caller feature value begins outside the phone viewport"
    );

    vcx.simulate_event(ScrollEvent {
        position: scroll.center(),
        delta: ScrollDelta::Pixels(point(px(-2_000.), px(0.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
        source: Default::default(),
    });
    vcx.run_until_parked();

    let reached_plan = vcx
        .debug_bounds("cat-comparison-comparison-plan-3")
        .expect("the fourth caller plan remains rendered after horizontal scroll");
    let reached_value = vcx
        .debug_bounds("cat-comparison-comparison-value-1-3")
        .expect("the fourth caller feature value remains rendered after horizontal scroll");
    assert!(
        reached_plan.left() >= scroll.left() && reached_plan.right() <= scroll.right(),
        "horizontal scrolling makes the fourth caller plan reachable"
    );
    assert!(
        reached_value.left() >= scroll.left() && reached_value.right() <= scroll.right(),
        "horizontal scrolling makes the fourth caller feature value reachable"
    );
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().is_empty(),
            "declared comparison data has no action"
        );
    });
}
