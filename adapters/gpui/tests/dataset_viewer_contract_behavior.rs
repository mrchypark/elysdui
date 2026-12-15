use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(
    hide_filter: bool,
    disabled_ancestor: bool,
    page_size: Value,
    items: Vec<Value>,
    bind_page: bool,
) -> Screen {
    let mut viewer = json!({
        "id": "samples",
        "type": "generative/DatasetViewer",
        "props": {
            "label": "Caller samples",
            "placeholder": "Find caller text",
            "hideFilter": hide_filter,
            "pageSize": page_size,
            "items": items
        }
    });
    if bind_page {
        viewer["events"] = json!([{
            "on": "ely:change",
            "action": "record-dataset",
            "target": "result",
            "payload": {"page":{"path":"/page","type":"number"}}
        }]);
    }
    let root = if disabled_ancestor {
        json!({
            "id": "locked",
            "type": "layout/Card",
            "props": {"disabled": true},
            "children": [viewer]
        })
    } else {
        viewer
    };
    serde_json::from_value(json!({
        "version": "1",
        "id": "dataset-viewer-contract",
        "root": {"id":"root", "type":"basic/stack", "children":[
            {"id":"result", "type":"region"}, root
        ]}
    }))
    .expect("valid DatasetViewer fixture")
}

fn samples() -> Vec<Value> {
    vec![
        json!({"value":"sample-a", "label":"Alpha prompt", "content":"Zebra answer", "status":"Train", "tokens":123}),
        json!({"value":"duplicate", "label":"Beta prompt", "content":"Needle answer", "status":"Held out", "tokens":9}),
        json!({"value":"duplicate", "label":"Gamma prompt", "content":"Other answer", "status":"Train", "tokens":10}),
        json!({"value":"sample-d", "label":"Delta prompt", "content":"Fourth answer", "status":"Train", "tokens":2}),
        json!({"value":"sample-e", "label":"Epsilon prompt", "content":"Fifth answer", "status":"Held out", "tokens":20}),
        json!({"value":"sample-f", "label":"Zeta prompt", "content":"Sixth answer", "status":"Train", "tokens":3}),
    ]
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    hide_filter: bool,
    disabled_ancestor: bool,
    page_size: Value,
    items: Vec<Value>,
    bind_page: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(hide_filter, disabled_ancestor, page_size, items, bind_page),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str, modifiers: Modifiers) {
    let bounds = vcx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    vcx.simulate_click(bounds.center(), modifiers);
    vcx.run_until_parked();
}

fn values(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext) -> Vec<Value> {
    vcx.read_entity(view, |view, _| {
        view.events()
            .iter()
            .map(|event| event.value.clone())
            .collect()
    })
}

#[gpui::test]
fn dataset_viewer_filters_raw_fields_without_event_and_honors_primary_page_boundaries(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load(cx, false, false, json!(0), samples(), false);
    let initial_values = vcx.read_entity(&view, |view, _| view.values().clone());
    assert!(vcx.debug_bounds("dataset-viewer-filter").is_some());
    assert!(vcx.debug_bounds("table-head prompt").is_some());
    assert!(vcx.debug_bounds("table-head answer").is_some());
    assert!(vcx.debug_bounds("table-head split").is_some());
    assert!(vcx.debug_bounds("table-head tokens").is_some());
    assert!(vcx.debug_bounds("table-cell sample-a tokens").is_some());
    assert!(
        vcx.debug_bounds("table-row sample-f").is_none(),
        "zero page size falls back to five"
    );

    click(vcx, "dataset-viewer-filter", Modifiers::none());
    vcx.simulate_input("123");
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("table-row sample-a").is_some(),
        "numeric text is searchable"
    );
    assert!(vcx.debug_bounds("table-row duplicate").is_none());
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("Needle answer");
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("table-row duplicate").is_some(),
        "answer text is searchable"
    );
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("Held out");
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("table-row duplicate").is_some(),
        "split text is searchable"
    );
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("Alpha prompt");
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("table-row sample-a").is_some(),
        "prompt text is searchable"
    );
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty(), "filter remains primary-local");
        assert!(
            *view.values() == initial_values,
            "filter does not change initial node values"
        );
    });
}

#[gpui::test]
fn dataset_viewer_sort_shift_page_and_detail_keep_raw_contracts(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, false, false, json!(2), samples(), false);
    click(vcx, "pagination-next", Modifiers::none());
    assert!(vcx.debug_bounds("table-row duplicate-2").is_some());
    click(vcx, "table-head prompt", Modifiers::none());
    assert!(
        vcx.debug_bounds("table-row sample-a").is_some(),
        "sort resets to page zero"
    );
    click(
        vcx,
        "table-head tokens",
        Modifiers {
            shift: true,
            ..Modifiers::none()
        },
    );
    vcx.simulate_resize(size(px(402.), px(844.)));
    vcx.run_until_parked();
    click(vcx, "table-expand duplicate", Modifiers::none());
    let answer = vcx
        .debug_bounds("dataset-answer-duplicate")
        .expect("full sample answer");
    assert!(
        answer.size.width <= px(402.),
        "expanded answer wraps inside the phone viewport"
    );
    assert!(
        vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())
            .contains("Full answer: Needle answer"),
        "the expanded answer remains available without the table-cell ellipsis"
    );
    assert_eq!(
        values(&view, vcx),
        vec![
            json!({"page":2}),
            json!({"sorts":[{"key":"prompt","direction":1}]}),
            json!({"sorts":[
                {"key":"prompt","direction":1},
                {"key":"tokens","direction":1}
            ]}),
            json!({"sample":"duplicate","open":true})
        ]
    );
}

#[gpui::test]
fn dataset_viewer_dispatches_raw_page_detail_to_declared_host_binding(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, false, false, json!(2), samples(), true);
    click(vcx, "pagination-next", Modifiers::none());
    let actions = vcx.update(|_, cx| view.update(cx, |view, _| view.drain_actions()));
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].action, "record-dataset");
    assert_eq!(
        serde_json::to_value(&actions[0].payload).unwrap(),
        json!({"page": 2})
    );
}

#[gpui::test]
fn dataset_viewer_hides_filter_but_keeps_headers_and_empty_table_valid(cx: &mut TestAppContext) {
    let (_, vcx) = load(cx, true, false, json!(-1), Vec::new(), false);
    assert!(vcx.debug_bounds("dataset-viewer-filter").is_none());
    for selector in [
        "table-head prompt",
        "table-head answer",
        "table-head split",
        "table-head tokens",
        "table-pager",
    ] {
        assert!(
            vcx.debug_bounds(selector).is_some(),
            "{selector} remains available"
        );
    }
}

#[gpui::test]
fn dataset_viewer_disabled_ancestor_keeps_rows_but_blocks_events_and_details(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load(cx, false, true, json!(2), samples(), false);
    let initial_values = vcx.read_entity(&view, |view, _| view.values().clone());
    assert!(vcx.debug_bounds("table-row sample-a").is_some());
    click(vcx, "table-head prompt", Modifiers::none());
    click(vcx, "table-expand sample-a", Modifiers::none());
    click(vcx, "pagination-next", Modifiers::none());
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().is_empty(),
            "disabled DatasetViewer emits no events"
        );
        assert!(
            *view.values() == initial_values,
            "disabled DatasetViewer does not change initial node values"
        );
    });
}

#[gpui::test]
fn dataset_integer_tokens_keep_exact_order_at_the_platform_boundary(cx: &mut TestAppContext) {
    let items = vec![
        json!({"value":"larger", "label":"Same", "content":"Same", "tokens":i64::MAX}),
        json!({"value":"smaller", "label":"Same", "content":"Same", "tokens":i64::MAX-1}),
    ];
    let (_, vcx) = load(cx, true, false, json!(2), items, false);
    click(vcx, "table-head tokens", Modifiers::none());
    assert!(
        vcx.debug_bounds("table-row smaller").unwrap().top()
            < vcx.debug_bounds("table-row larger").unwrap().top()
    );
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(tree.contains("9223372036854775807"));
    assert!(tree.contains("9223372036854775806"));
}

#[gpui::test]
fn dataset_fractional_tokens_are_rejected_by_the_declared_integer_contract(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let invalid = screen(
        false,
        false,
        json!(2),
        vec![json!({"tokens":123.45})],
        false,
    );
    let result =
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(invalid, window, cx)));
    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("Expected exact platform integer")
    );
}
