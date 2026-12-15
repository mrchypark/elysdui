use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px};
use serde_json::json;

fn typewriter_screen(id: &str, props: serde_json::Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "typewriter-behavior",
        "root": {
            "id": "root", "type": "layout/Stack",
            "children": [{ "id": id, "type": "typography/Typewriter", "props": props }]
        }
    }))
    .expect("valid typewriter screen")
}

fn bounds(vcx: &mut gpui::VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    vcx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("rendered selector: {selector}"))
}

fn load_typewriter<'a>(
    cx: &'a mut TestAppContext,
    id: &str,
    props: serde_json::Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let screen = typewriter_screen(id, props);
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn declared_typewriter_lines_cycle_by_rendered_glyph_geometry(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = load_typewriter(
        cx,
        "cycle",
        json!({
            "typewriterLines": ["I", "A substantially wider second line"],
            "nextLabel": "Next line",
            "duration": -1
        }),
    );

    let initial = bounds(&mut vcx, "typewriter-line");
    let next = bounds(&mut vcx, "cat-typewriter-next-cycle");
    assert!(
        next.size.width > px(1.),
        "declared nextLabel must render a control"
    );
    vcx.simulate_click(next.center(), Modifiers::none());
    vcx.run_until_parked();
    let advanced = bounds(&mut vcx, "typewriter-line");
    assert!(
        advanced.size.width > initial.size.width,
        "next control must change the actual rendered glyph-line geometry"
    );
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().is_empty(),
            "Typewriter line cycling emits no SDUI event"
        );
    });
}

#[gpui::test]
fn disabled_typewriter_next_control_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (_view, mut vcx) = load_typewriter(
        cx,
        "disabled",
        json!({
            "typewriterLines": ["I", "A substantially wider second line"],
            "nextLabel": "Do not advance",
            "duration": -1,
            "disabled": true
        }),
    );
    let disabled_before = bounds(&mut vcx, "typewriter-line");
    let disabled_next = bounds(&mut vcx, "cat-typewriter-next-disabled");
    vcx.simulate_click(disabled_next.center(), Modifiers::none());
    vcx.run_until_parked();
    let disabled_after = bounds(&mut vcx, "typewriter-line");
    assert_eq!(
        disabled_after, disabled_before,
        "disabled Typewriter next control must leave its rendered glyph line unchanged"
    );
}

#[gpui::test]
fn missing_next_label_keeps_the_template_control(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (_view, mut vcx) = load_typewriter(
        cx,
        "empty-label",
        json!({ "typewriterLines": ["Only line"], "duration": -1 }),
    );
    assert!(
        bounds(&mut vcx, "cat-typewriter-next-empty-label")
            .size
            .width
            > px(1.),
        "missing nextLabel follows the template and still renders an empty control"
    );
}
