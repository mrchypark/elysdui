use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px};
use serde_json::{Value, json};

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({"version":"1","id":"alias-behavior",
        "root":{"id":"field","type":kind,"props":props}}))
    .unwrap();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn quarter_alias_uses_four_quarters_and_returns_raw_quarter_value(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "forms/QuarterPicker",
        json!({"value":"Q1","year":"2026"}),
    );
    let field = vcx.debug_bounds("field-root").unwrap();
    vcx.simulate_click(field.center(), Modifiers::none());
    vcx.run_until_parked();
    let fourth = vcx.debug_bounds("period-cell-3").expect("fourth quarter");
    assert!(
        vcx.debug_bounds("period-cell-4").is_none(),
        "quarter alias must not show twelve months"
    );
    vcx.simulate_click(fourth.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("field"), Some(&json!("Q4")))
    });
}

#[gpui::test]
fn quarter_year_field_is_visible_and_seeded_separately(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "forms/QuarterPicker",
        json!({"name":"period","value":"Q1","year":"1700","yearLabel":"Fiscal year"}),
    );
    assert!(vcx.debug_bounds("quarter-year-label").is_some());
    assert!(vcx.debug_bounds("quarter-year-input").is_some());
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("field:year"), Some(&json!("1700")));
    });
}

#[gpui::test]
fn year_and_week_aliases_use_their_actual_period_controls(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind, value, popup) in [
        ("forms/YearPicker", "2026", "period-popup"),
        ("forms/WeekPicker", "2026-W42", "week-popup"),
    ] {
        let (_, vcx) = load(cx, kind, json!({"value":value}));
        let field = vcx.debug_bounds("field-root").unwrap();
        vcx.simulate_click(field.center(), Modifiers::none());
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds(popup).is_some(),
            "{kind} must open its own period control"
        );
    }
}

#[gpui::test]
fn year_aliases_preserve_i16_years_and_select_from_native_popup(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (value, cell) in [
        ("1700", "period-cell-8"),
        ("9999", "period-cell-3"),
        ("-32768", "period-cell-0"),
        ("32767", "period-cell-11"),
    ] {
        let (view, vcx) = load(cx, "forms/YearPicker", json!({"value":value}));
        let field = vcx.debug_bounds("field-root").expect("year field");
        vcx.simulate_click(field.center(), Modifiers::none());
        vcx.run_until_parked();
        let selected = vcx.debug_bounds(cell).expect("selected native year cell");
        vcx.simulate_click(selected.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.value("field"), Some(&json!(value)));
        });
    }
}

#[gpui::test]
fn invalid_year_strings_leave_the_native_picker_safe(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind, props) in [
        ("forms/YearPicker", json!({"value":"not-a-year"})),
        ("forms/MonthPicker", json!({"value":"not-a-month"})),
        (
            "forms/QuarterPicker",
            json!({"value":"Q1","year":"not-a-year"}),
        ),
    ] {
        let (_, vcx) = load(cx, kind, props);
        let field = vcx.debug_bounds("field-root").expect("safe period field");
        vcx.simulate_click(field.center(), Modifiers::none());
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds("period-popup").is_some(),
            "{kind} must remain usable after an unsupported year string"
        );
    }
}

#[gpui::test]
fn month_and_quarter_aliases_accept_unbounded_i16_years(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind, props, cell, expected) in [
        (
            "forms/MonthPicker",
            json!({"value":"1700-02"}),
            "period-cell-1",
            json!("1700-02"),
        ),
        (
            "forms/MonthPicker",
            json!({"value":"9999-12"}),
            "period-cell-11",
            json!("9999-12"),
        ),
        (
            "forms/QuarterPicker",
            json!({"value":"Q4","year":"9999"}),
            "period-cell-3",
            json!("Q4"),
        ),
    ] {
        let (view, vcx) = load(cx, kind, props);
        let field = vcx.debug_bounds("field-root").expect("period field");
        vcx.simulate_click(field.center(), Modifiers::none());
        vcx.run_until_parked();
        let selected = vcx.debug_bounds(cell).expect("native period cell");
        vcx.simulate_click(selected.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.value("field"), Some(&expected));
        });
    }
}

#[gpui::test]
fn month_and_year_aliases_reject_outside_declared_bounds(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (year_view, year_vcx) = load(
        cx,
        "forms/YearPicker",
        json!({"value":"2026","min":"2026","max":2026}),
    );
    let year_field = year_vcx.debug_bounds("field-root").expect("year field");
    year_vcx.simulate_click(year_field.center(), Modifiers::none());
    year_vcx.run_until_parked();
    let outside_year = year_vcx.debug_bounds("period-cell-11").expect("year 2027");
    year_vcx.simulate_click(outside_year.center(), Modifiers::none());
    year_vcx.run_until_parked();
    year_vcx.read_entity(&year_view, |view, _| {
        assert!(view.events().is_empty());
    });

    let (month_view, month_vcx) = load(
        cx,
        "forms/MonthPicker",
        json!({"value":"2026-02","min":"2026-02","max":2026}),
    );
    let month_field = month_vcx.debug_bounds("field-root").expect("month field");
    month_vcx.simulate_click(month_field.center(), Modifiers::none());
    month_vcx.run_until_parked();
    let outside_month = month_vcx.debug_bounds("period-cell-0").expect("January");
    month_vcx.simulate_click(outside_month.center(), Modifiers::none());
    month_vcx.run_until_parked();
    month_vcx.read_entity(&month_view, |view, _| {
        assert!(view.events().is_empty());
    });
}

#[gpui::test]
fn disabled_period_aliases_do_not_open(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in [
        "forms/MonthPicker",
        "forms/QuarterPicker",
        "forms/YearPicker",
        "forms/WeekPicker",
    ] {
        for flag in ["disabled"] {
            let (_, vcx) = load(cx, kind, json!({flag:true}));
            let field = vcx.debug_bounds("field-root").unwrap();
            vcx.simulate_click(field.center(), Modifiers::none());
            vcx.run_until_parked();
            assert!(vcx.debug_bounds("period-popup").is_none());
            assert!(vcx.debug_bounds("week-popup").is_none());
        }
    }
}

#[gpui::test]
fn percent_suffix_is_visible_without_fabricated_currency_unit(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (_, vcx) = load(cx, "forms/PercentInput", json!({"value":"8","suffix":"%"}));
    assert!(
        vcx.debug_bounds("formatted-input-suffix")
            .unwrap()
            .size
            .width
            > px(1.)
    );
    assert!(
        vcx.debug_bounds("unit-input-unit").is_none(),
        "percent without units must not invent USD/EUR cycling"
    );
}

#[gpui::test]
fn declared_units_cycle_and_disabled_units_are_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for blocked in [false, true] {
        let (view, vcx) = load(
            cx,
            "forms/UnitInput",
            json!({"value":"16","suffix":"px","units":["px","%","em"],"disabled":blocked}),
        );
        for _ in 0..2 {
            let unit = vcx.debug_bounds("unit-input-unit").unwrap();
            vcx.simulate_click(unit.center(), Modifiers::none());
            vcx.run_until_parked();
        }
        vcx.read_entity(&view, |view, _| {
            let values: Vec<_> = view.events().iter().map(|e| e.value.clone()).collect();
            assert_eq!(
                values,
                if blocked {
                    vec![]
                } else {
                    vec![json!("%"), json!("em")]
                }
            );
        });
    }
}
