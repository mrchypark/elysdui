use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(processes: Value, disabled: bool) -> Screen {
    let process_list = json!({
        "id": "processes",
        "type": "terminal/ProcessList",
        "props": {"processes": processes}
    });
    let root = if disabled {
        json!({"id":"disabled-parent","type":"layout/Card","props":{"disabled":true},"children":[process_list]})
    } else {
        process_list
    };
    serde_json::from_value(json!({"version":"1","id":"process-list-contract","root":root}))
        .expect("valid ProcessList screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    processes: Value,
    disabled: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(1400.), px(820.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(processes, disabled), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn processes() -> Value {
    json!([
        {"pid":9007199254740993_i64,"name":"A process name that must remain fully available","user":"alice","cpu":12.5,"memory":"48 MB"},
        {"pid":17,"name":"Worker","user":"bob","cpu":3.1,"memory":"24 MB"},
        {"pid":17,"name":"Worker duplicate","user":"carol","cpu":0.5,"memory":"1 MB"},
        {"pid":3,"name":"Kilobyte worker","user":"dana","cpu":0.1,"memory":"1024 KB"}
    ])
}

#[gpui::test]
fn process_list_preserves_raw_values_and_emits_host_contract_events(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, processes(), false);
    assert!(vcx.debug_bounds("table-row 9007199254740993").is_some());
    assert!(vcx.debug_bounds("table-row 17").is_some());
    assert!(vcx.debug_bounds("table-row 17-1").is_some());
    assert!(
        vcx.debug_bounds("process-list-end-selected").is_some(),
        "End remains enabled with no selection"
    );
    let accessibility = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(
        accessibility.contains("Find a process"),
        "filter has a stable accessible label"
    );
    assert!(accessibility.contains("A process name that must remain fully available"));
    assert!(
        accessibility.contains("48 MB"),
        "memory keeps its caller label"
    );

    for (selector, column, upper, lower) in [
        (
            "table-head pid",
            1,
            "table-row 9007199254740993",
            "table-row 3",
        ),
        (
            "table-head user",
            3,
            "table-row 3",
            "table-row 9007199254740993",
        ),
        (
            "table-head cpu",
            4,
            "table-row 9007199254740993",
            "table-row 3",
        ),
    ] {
        for descending in [true, false] {
            click(vcx, selector);
            vcx.read_entity(&view, |view, _| {
                assert_eq!(
                    view.events().last().unwrap().value,
                    json!({"name":"processSort","value":{"column":column,"descending":descending}})
                );
            });
            let upper = vcx.debug_bounds(upper).unwrap();
            let lower = vcx.debug_bounds(lower).unwrap();
            assert_eq!(
                upper.top() < lower.top(),
                descending,
                "{selector}: numeric/text row order"
            );
        }
    }

    click(vcx, "table-head memory");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().last().unwrap().value,
            json!({"name":"processSort","value":{"column":5,"descending":true}})
        )
    });
    let forty_eight_mb = vcx.debug_bounds("table-row 9007199254740993").unwrap();
    let kilobyte = vcx.debug_bounds("table-row 3").unwrap();
    assert!(
        forty_eight_mb.top() < kilobyte.top(),
        "48 MB sorts above 1024 KB by bytes"
    );

    click(vcx, "table-head name");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().last().unwrap().event, "ely:change");
        assert_eq!(
            view.events().last().unwrap().value,
            json!({"name":"processSort","value":{"column":2,"descending":true}})
        );
    });

    click(vcx, "table-select-17");
    click(vcx, "table-select-9007199254740993");
    let accessibility = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(accessibility.contains("2 selected"));
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().last().unwrap().value,
            json!({"name":"processes","value":["17","9007199254740993"]}),
            "selection follows the current sorted table order and keeps raw PIDs"
        );
    });

    click(vcx, "process-list-end-selected");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().last().unwrap().event, "ely:action");
        assert_eq!(
            view.events().last().unwrap().value,
            json!({
                "action":"terminate-processes", "value":"", "formData":null, "values":[],
                "pids":["17","9007199254740993"]
            })
        );
    });
}

#[gpui::test]
fn process_list_filter_and_disabled_guard_are_observable(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, processes(), false);
    click(vcx, "process-list-filter");
    vcx.simulate_input("duplicate");
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("table-row 17-1").is_some(),
        "filter keeps matching full name reachable"
    );
    assert!(
        vcx.debug_bounds("table-row 9007199254740993").is_none(),
        "filter changes rendered rows"
    );
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().last().unwrap().value,
            json!({"name":"processFilter","value":"duplicate"})
        );
    });

    let (disabled_view, disabled_vcx) = load(cx, processes(), true);
    click(disabled_vcx, "table-row 9007199254740993");
    click(disabled_vcx, "process-list-end-selected");
    disabled_vcx.read_entity(&disabled_view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn process_list_keeps_an_explicit_empty_caller_list_empty(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, json!([]), false);
    assert!(
        vcx.debug_bounds("table-row 1000").is_none(),
        "no fabricated process defaults"
    );
    click(vcx, "process-list-end-selected");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().last().unwrap().value,
            json!({
                "action":"terminate-processes", "value":"", "formData":null, "values":[], "pids":[]
            })
        );
    });
}
