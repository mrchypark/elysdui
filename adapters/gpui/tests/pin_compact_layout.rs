use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool, length: usize) -> Screen {
    let items: Vec<usize> = (0..length).collect();
    serde_json::from_value(json!({
        "version": "1", "id": "pin-compact-layout",
        "root": {"id": "pin", "type": "forms/PinInput", "props": {
            "label": "Authentication code", "disabled": disabled, "items": items
        }}
    }))
    .expect("valid PinInput screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    disabled: bool,
    length: usize,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled, length), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
}

fn assert_cells_contained(vcx: &mut gpui::VisualTestContext, width: f32) {
    for (index, selector) in [
        "pin-cell-0",
        "pin-cell-1",
        "pin-cell-2",
        "pin-cell-3",
        "pin-cell-4",
        "pin-cell-5",
    ]
    .into_iter()
    .enumerate()
    {
        let bounds = vcx
            .debug_bounds(selector)
            .expect("PinInput cell");
        assert!(bounds.left() >= px(0.), "cell {index} starts inside the viewport");
        assert!(
            bounds.right() <= px(width),
            "cell {index} ends inside the viewport: {bounds:?}"
        );
        assert!(bounds.size.width > px(0.), "cell {index} retains usable width");
    }
}

#[gpui::test]
fn pin_input_cells_stay_contained_at_normal_phone_max_phone_and_tablet_widths(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());

    vcx.simulate_resize(size(px(390.), px(844.)));
    load(&view, vcx, true, 6);
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("active accessibility tree")
    }))
    .expect("valid accessibility tree");
    assert!(tree["nodes"].as_object().expect("accessibility nodes").values().any(|node| {
        node["aria"]["label"] == "Authentication code" && node["aria"]["disabled"] == true
    }));
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());

    load(&view, vcx, false, 6);
    assert_cells_contained(vcx, 390.);
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_some());

    vcx.update(|window, _| window.set_rem_size(px(16. * 53. / 17.)));
    vcx.simulate_resize(size(px(402.), px(874.)));
    load(&view, vcx, false, 6);
    assert_cells_contained(vcx, 402.);

    vcx.update(|window, _| window.set_rem_size(px(16.)));
    vcx.simulate_resize(size(px(820.), px(1024.)));
    load(&view, vcx, false, 6);
    assert_cells_contained(vcx, 820.);
}

#[gpui::test]
fn twelve_digit_pin_wraps_at_max_phone_font_without_glyph_overflow(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(402.), px(874.)));
    load(&view, vcx, false, 12);

    let first = vcx.debug_bounds("pin-cell-0").expect("first pin cell");
    vcx.simulate_click(first.center(), gpui::Modifiers::none());
    vcx.simulate_keystrokes("1 2 3 4 5 6 7 8 9 0 1 2");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let values: Vec<_> = view.events().iter().map(|event| {
            assert_eq!(event.node_id, "pin");
            assert_eq!(event.event, "change");
            event.value.clone()
        }).collect();
        assert_eq!(values, vec![
            json!("1"), json!("12"), json!("123"), json!("1234"),
            json!("12345"), json!("123456"), json!("1234567"), json!("12345678"),
            json!("123456789"), json!("1234567890"), json!("12345678901"),
            json!("123456789012"),
        ]);
    });

    let first = vcx.debug_bounds("pin-cell-0").unwrap();
    let last = vcx.debug_bounds("pin-cell-11").unwrap();
    assert!(last.bottom() <= first.top() + first.size.height * 2. + px(8.),
        "numeric PIN should fit within two rows at max phone font: {first:?}, {last:?}");

    for (cell, glyph) in [
        ("pin-cell-0", "pin-glyph-0"),
        ("pin-cell-1", "pin-glyph-1"),
        ("pin-cell-2", "pin-glyph-2"),
        ("pin-cell-3", "pin-glyph-3"),
        ("pin-cell-4", "pin-glyph-4"),
        ("pin-cell-5", "pin-glyph-5"),
        ("pin-cell-6", "pin-glyph-6"),
        ("pin-cell-7", "pin-glyph-7"),
        ("pin-cell-8", "pin-glyph-8"),
        ("pin-cell-9", "pin-glyph-9"),
        ("pin-cell-10", "pin-glyph-10"),
        ("pin-cell-11", "pin-glyph-11"),
    ] {
        let cell_bounds = vcx.debug_bounds(cell).expect("pin cell");
        let glyph_bounds = vcx.debug_bounds(glyph).expect("digit glyph");
        assert!(glyph_bounds.left() >= cell_bounds.left());
        assert!(glyph_bounds.right() <= cell_bounds.right(), "{cell}: cell={cell_bounds:?} glyph={glyph_bounds:?}");
        assert!(glyph_bounds.top() >= cell_bounds.top());
        assert!(glyph_bounds.bottom() <= cell_bounds.bottom());
    }
}
