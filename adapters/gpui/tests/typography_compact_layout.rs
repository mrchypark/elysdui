use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: serde_json::Value,
) -> &'a mut gpui::VisualTestContext {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "typography-compact-layout",
        "root": {"id": "typography", "type": kind, "props": props}
    }))
    .expect("valid typography screen");
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(402.), px(874.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    vcx
}

fn stays_in_phone(bounds: gpui::Bounds<gpui::Pixels>, name: &str) {
    assert!(
        bounds.left() >= px(0.) && bounds.right() <= px(402.),
        "{name} must not escape the 402px max-font phone viewport: {bounds:?}"
    );
}

#[gpui::test]
fn kbd_combo_wraps_later_chords_at_max_rem(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let vcx = load(cx, "typography/KbdCombo", json!({"keyCombos":[{
        "label":"second chord", "groups":[
            {"keys":["Ctrl","Shift","P"]},
            {"keys":["Ctrl","K","Ctrl","S"]}
        ]
    }]}));
    stays_in_phone(
        vcx.debug_bounds("typography-kbd-combo-typography-0-second chord-group-1")
            .expect("last KbdCombo chord"),
        "last KbdCombo chord",
    );
}

#[gpui::test]
fn plural_text_wraps_the_unit_at_max_rem(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let vcx = load(
        cx,
        "typography/PluralText",
        json!({"formats":[
            {"label":"one file", "value":"1", "unit":"file", "otherUnit":"files"},
            {"label":"long count", "value":"12345", "unit":"file", "otherUnit":"files"}
        ]}),
    );
    for selector in [
        "typography-format-run-typography-0",
        "typography-format-run-typography-1",
        "typography-format-value-typography-1",
        "typography-format-label-typography-1",
    ] {
        stays_in_phone(vcx.debug_bounds(selector).expect(selector), selector);
    }
}

#[gpui::test]
fn kbd_combo_caption_wraps_without_hiding_the_second_shortcut(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let vcx = load(cx, "typography/KbdCombo", json!({"keyCombos":[{
        "label":"secondary-k secondary-s", "groups":[
            {"keys":["Ctrl","K"]}, {"keys":["Ctrl","S"]}
        ]
    }]}));
    let caption = vcx.debug_bounds("typography-kbd-combo-typography-0-caption").unwrap();
    stays_in_phone(caption, "complete shortcut caption");
    assert!(caption.size.height > px(80.), "caption must wrap to show both shortcuts: {caption:?}");
}
