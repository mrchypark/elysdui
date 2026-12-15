use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    let options: Vec<Value> = (0..13)
        .map(|ix| {
            json!({
                "label": format!("Swatch {ix}"),
                "value": format!("#{ix:06x}"),
            })
        })
        .collect();
    serde_json::from_value(json!({
        "version": "1", "id": "color-swatch-behavior",
        "root": {
            "id": "root", "type": "layout/Stack",
            "children": [{
                "id": "palette", "type": "forms/ColorSwatch",
                "props": {
                    "name": "accent", "value": "#000000", "disabled": disabled,
                    "options": options
                }
            }]
        }
    }))
    .expect("valid ColorSwatch screen")
}

fn load(vcx: &mut gpui::VisualTestContext, view: &gpui::Entity<CatalogueView>, disabled: bool) {
    let screen = screen(disabled);
    vcx.simulate_resize(size(px(390.0), px(844.0)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap());
    });
    vcx.run_until_parked();
}

fn events(view: &CatalogueView) -> usize {
    view.events()
        .iter()
        .filter(|event| event.node_id == "palette")
        .count()
}

#[gpui::test]
fn color_swatch_renders_all_declared_options_and_the_last_changes_value_on_phone(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    load(&mut vcx, &view, false);

    let mut last = None;
    for ix in 0..13 {
        let swatch = vcx
            .debug_bounds(
                [
                    "cat-color-swatch-palette-0",
                    "cat-color-swatch-palette-1",
                    "cat-color-swatch-palette-2",
                    "cat-color-swatch-palette-3",
                    "cat-color-swatch-palette-4",
                    "cat-color-swatch-palette-5",
                    "cat-color-swatch-palette-6",
                    "cat-color-swatch-palette-7",
                    "cat-color-swatch-palette-8",
                    "cat-color-swatch-palette-9",
                    "cat-color-swatch-palette-10",
                    "cat-color-swatch-palette-11",
                    "cat-color-swatch-palette-12",
                ][ix],
            )
            .unwrap_or_else(|| panic!("declared swatch {ix} is rendered"));
        assert!(
            swatch.size.width > px(0.0) && swatch.size.height > px(0.0),
            "swatch {ix} has stable rendered geometry"
        );
        assert!(
            swatch.right() <= px(390.0),
            "swatch {ix} remains in the 390-point viewport"
        );
        last = Some(swatch);
    }
    vcx.simulate_click(last.expect("thirteenth swatch").center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("accent"), Some(&json!("#00000c")));
        assert_eq!(events(view), 1, "last declared swatch emits one change");
    });
}

#[gpui::test]
fn root_disabled_color_swatches_are_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());

    load(&mut vcx, &view, true);
    let last = vcx
        .debug_bounds("cat-color-swatch-palette-12")
        .expect("root-disabled swatch remains rendered");
    vcx.simulate_click(last.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("accent"), Some(&json!("#000000")));
        assert_eq!(events(view), 0, "root disabled swatches emit no change");
    });
}

#[gpui::test]
fn static_swatches_do_not_change_the_named_value(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    let source: Screen = serde_json::from_value(json!({
        "version":"1","id":"static-swatch-screen","root":{
            "id":"palette","type":"forms/ColorSwatch","props":{
                "name":"accent","value":"#123456","caption":"Caller palette",
                "swatches":[{"label":"Selected red","value":"#ff0000","selected":true},{"label":"Blue","value":"#0000ff"}]
            }
        }
    })).unwrap();
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
    });
    vcx.run_until_parked();
    for index in 0..2 {
        let bounds = vcx
            .debug_bounds(["cat-static-swatch-palette-0", "cat-static-swatch-palette-1"][index])
            .expect("static swatch rendered");
        vcx.simulate_click(bounds.center(), Modifiers::none());
        vcx.run_until_parked();
    }
    assert!(
        vcx.debug_bounds("cat-color-swatch-palette-0").is_none(),
        "static swatches expose no interactive choices"
    );
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("accent"), Some(&json!("#123456")));
        assert_eq!(events(view), 0);
    });
}
