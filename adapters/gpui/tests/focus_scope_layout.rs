use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{TestAppContext, px, size};
use serde_json::json;

#[gpui::test]
fn focus_scope_and_trap_keep_all_caller_items_inside_the_viewport(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for component in ["primitives/FocusScope", "primitives/FocusTrap"] {
        for width in [390., 820.] {
            let mut normal_label_heights = [px(0.); 3];
            for rem in [16., 16. * 53. / 17.] {
                let (view, vcx) = cx.add_window_view(move |window, _| {
                    window.set_rem_size(px(rem));
                    CatalogueView::new()
                });
                vcx.simulate_resize(size(px(width), px(1180.)));
                let screen: Screen = serde_json::from_value(json!({
                    "version":"1", "id":"focus-wrap",
                    "root":{"id":"scope","type":component,"props":{"items":[
                        "Caller first FocusScope", "Caller second FocusScope", "Caller third FocusScope"
                    ]}}
                })).unwrap();
                vcx.update(|window, cx| {
                    view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
                });
                vcx.run_until_parked();
                let mut previous: Option<gpui::Bounds<gpui::Pixels>> = None;
                for selector in [
                    "focus-scope-item-0",
                    "focus-scope-item-1",
                    "focus-scope-item-2",
                ] {
                    let bounds = vcx.debug_bounds(selector).expect("caller focus item");
                    let idx = selector.rsplit('-').next().unwrap();
                    let label_selector = ["focus-scope-label-0", "focus-scope-label-1", "focus-scope-label-2"][idx.parse::<usize>().unwrap()];
                    let label = vcx
                        .debug_bounds(label_selector)
                        .expect("caller focus label");
                    assert!(
                        bounds.left() >= px(0.) && bounds.right() <= px(width),
                        "{component} at {width}/{rem}: {bounds:?}"
                    );
                    assert!(
                        label.left() >= bounds.left()
                            && label.right() <= bounds.right()
                            && label.top() >= bounds.top()
                            && label.bottom() <= bounds.bottom(),
                        "caller label must remain inside its focus item: {component} at {width}/{rem}: {label:?} / {bounds:?}"
                    );
                    let index = idx.parse::<usize>().unwrap();
                    if rem == 16. {
                        normal_label_heights[index] = label.size.height;
                    } else if width == 390. {
                        assert!(
                            label.size.height > normal_label_heights[index] * 4.,
                            "narrow max-font caller label must use multiple lines: {component} item {index}: {label:?}"
                        );
                    }
                    if let Some(previous) = previous {
                        assert!(
                            previous.right() <= bounds.left() || previous.bottom() <= bounds.top(),
                            "focus items must not overlap: {previous:?} / {bounds:?}"
                        );
                    }
                    previous = Some(bounds);
                }
            }
        }
    }
}
