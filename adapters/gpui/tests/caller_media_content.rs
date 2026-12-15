use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn screen(kind: &str) -> Screen {
    let props = match kind {
        "data/Carousel" => json!({"items":[
            {"label":"First","imageURL":"/assets/sample.svg","imageAlt":"first"},
            {"label":"Selected","imageURL":"/assets/sample-before.svg","imageAlt":"selected","selected":true},
            {"label":"Third","imageURL":"/assets/ely/native-architecture.svg","imageAlt":"third"}
        ]}),
        "data/BeforeAfter" => json!({
            "label":"Comparison","beforeURL":"/assets/sample-before.svg","beforeAlt":"before image",
            "afterURL":"/assets/sample.svg","afterAlt":"after image","value":50
        }),
        _ => unreachable!("covered media caller contracts"),
    };
    serde_json::from_value(json!({"version":"1","id":"caller-media","root":{"id":"media","type":kind,"props":props}})).expect("valid media caller screen")
}

fn before_after_screen(value: i64) -> Screen {
    let mut screen = screen("data/BeforeAfter");
    screen.root.props.insert("value".into(), json!(value));
    screen
}

#[gpui::test]
fn carousel_keeps_selected_caller_slide_first_and_remains_actionable_at_phone_width(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| { theme.touch_mode = true; theme.reduced_motion = true; }));
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen("data/Carousel"), window, cx).unwrap()));
    vcx.run_until_parked();
    let selected = vcx.debug_bounds("cat-carousel-media-slide-0").expect("selected caller slide");
    let next = vcx.debug_bounds("carousel-arrow-next").expect("real carousel next action");
    assert!(selected.size.width > px(1.), "selected caller slide has media geometry");
    vcx.simulate_click(next.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("cat-carousel-media-slide-1").is_some(), "the next caller slide remains available after the real carousel action");
}

#[gpui::test]
fn before_after_keeps_both_caller_images_and_honors_zero_and_full_initial_values(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for (value, expects_full_before) in [(0, false), (100, true)] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, _| window.set_rem_size(px(16. * 53. / 17.)));
        vcx.simulate_resize(size(px(820.), px(844.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(before_after_screen(value), window, cx).unwrap()
            })
        });
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("cat-before-after-media-before").is_some(), "before caller image remains rendered");
        assert!(vcx.debug_bounds("cat-before-after-media-after").is_some(), "after caller image remains rendered");
        let root = vcx.debug_bounds("before-after-root").expect("comparison root");
        let pane = vcx.debug_bounds("before-after-before-pane").expect("before pane");
        if expects_full_before {
            assert!(
                pane.size.width >= root.size.width - px(2.),
                "100 renders the complete before pane"
            );
        } else {
            assert_eq!(pane.size.width, px(0.), "0 renders no before-pane sliver");
        }
    }
}

#[gpui::test]
fn before_after_pointer_change_emits_a_clamped_integer_percent(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(before_after_screen(50), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    let root = vcx.debug_bounds("before-after-root").expect("comparison root");
    vcx.simulate_click(gpui::point(root.left(), root.center().y), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("comparison change event");
        assert_eq!(event.event, "change");
        assert_eq!(event.value, json!(0));
        assert_eq!(view.value("media"), Some(&json!(0)));
    });
    vcx.simulate_click(
        gpui::point(root.right() - px(2.), root.center().y),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("comparison change event");
        assert_eq!(event.event, "change");
        assert_eq!(event.value, json!(100));
        assert_eq!(view.value("media"), Some(&json!(100)));
    });
}
