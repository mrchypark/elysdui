use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{Bounds, Modifiers, Pixels, TestAppContext, px, size};
use serde_json::json;

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "calculator-compact-layout",
        "root": {
            "id": "calculator",
            "type": "misc/Calculator",
            "props": {"disabled": disabled}
        }
    }))
    .expect("valid Calculator fixture")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, disabled: bool) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(disabled), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn contains(outer: Bounds<Pixels>, inner: Bounds<Pixels>, selector: &str) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{selector} must stay within the Calculator body: {inner:?} in {outer:?}"
    );
}

fn overlaps(left: Bounds<Pixels>, right: Bounds<Pixels>) -> bool {
    left.left() < right.right()
        && left.right() > right.left()
        && left.top() < right.bottom()
        && left.bottom() > right.top()
}

#[gpui::test]
fn calculator_touch_keypad_keeps_all_keys_contained_without_splitting_ac(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem) in [
        (320., 16.),
        (402., 16.),
        (820., 16.),
        (320., 16. * 53. / 17.),
        (402., 16. * 53. / 17.),
        (820., 16. * 53. / 17.),
    ] {
        let (view, vcx) = cx.add_window_view(move |window, _| {
            window.set_rem_size(px(rem));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(874.)));
        load(&view, vcx, false);

        let body = vcx.debug_bounds("calculator-body").expect("Calculator body");
        let keypad = vcx.debug_bounds("calculator-keypad").expect("Calculator keypad");
        contains(body, keypad, "calculator-keypad");
        let selectors = [
            "key-AC", "key-±", "key-Delete", "key-÷", "key-7", "key-8", "key-9", "key-×",
            "key-4", "key-5", "key-6", "key-−", "key-1", "key-2", "key-3", "key-+", "key-0",
            "key-.", "key-=",
        ];
        let mut keys = Vec::with_capacity(selectors.len());
        for selector in selectors {
            let key = vcx.debug_bounds(selector).expect("Calculator key");
            contains(body, key, selector);
            assert!(
                key.left() >= px(0.) && key.right() <= px(width),
                "{selector} must remain inside the {width}px viewport: {key:?}"
            );
            keys.push((selector, key));
        }
        for (index, (left_name, left)) in keys.iter().enumerate() {
            for (right_name, right) in keys.iter().skip(index + 1) {
                assert!(
                    !overlaps(*left, *right),
                    "Calculator keys must not overlap: {left_name}={left:?}, {right_name}={right:?}"
                );
            }
        }

        let clear = vcx.debug_bounds("key-AC").expect("AC key");
        let clear_label = vcx
            .debug_bounds("key-AC-button-label")
            .expect("AC label");
        let sign = vcx.debug_bounds("key-±").expect("sign key");
        contains(clear, clear_label, "AC label");
        assert!(
            clear.size.height <= sign.size.height + px(1.),
            "AC must remain one row rather than wrapping: AC={clear:?}, sign={sign:?}"
        );
    }
}

#[gpui::test]
fn calculator_pointer_input_remains_enabled_and_disabled_keys_remain_inert(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(402.), px(874.)));

    load(&view, vcx, true);
    let one = vcx.debug_bounds("key-1").expect("disabled Calculator key");
    vcx.simulate_click(one.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("calculator-0").is_some());
    assert!(vcx.debug_bounds("calculator-1").is_none(), "disabled key must be inert");

    load(&view, vcx, false);
    for selector in ["key-1", "key-+", "key-2", "key-="] {
        let key = vcx.debug_bounds(selector).expect("enabled Calculator key");
        vcx.simulate_click(key.center(), Modifiers::none());
    }
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("calculator-3").is_some(), "1 + 2 must equal 3");
}
