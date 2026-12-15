use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(kind: &str, props: Value, ancestor_disabled: bool) -> Screen {
    let table = json!({"id": "table", "type": kind, "props": props});
    let root = if ancestor_disabled {
        json!({
            "id": "disabled-card",
            "type": "layout/Card",
            "props": {"disabled": true},
            "children": [table]
        })
    } else {
        table
    };
    serde_json::from_value(json!({"version": "1", "id": "disabled-table-aliases", "root": root}))
        .expect("valid disabled table alias fixture")
}

fn load(
    cx: &mut TestAppContext,
    screen: Screen,
) -> (gpui::Entity<CatalogueView>, &mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen, window, cx)
                .expect("load disabled table alias fixture")
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn assert_table_controls_are_inert(vcx: &mut gpui::VisualTestContext, labels: &[&str]) {
    let tree: Value = serde_json::from_str(
        &vcx.update(|window, _| window.debug_a11y_tree_json().expect("accessibility tree")),
    )
    .expect("valid accessibility JSON");
    let nodes = tree["nodes"].as_object().expect("a11y nodes");
    for &label in labels {
        let node = nodes
            .values()
            .find(|node| node["aria"]["label"] == label)
            .unwrap_or_else(|| panic!("missing table header {label}"));
        assert_eq!(node["aria"]["disabled"], true, "{label} is disabled");
        assert!(
            !node["aria"]["on_action"].as_array().is_some_and(|actions| {
                actions
                    .iter()
                    .any(|action| action == "Click" || action == "Focus")
            }),
            "{label} has no actionable accessibility operations"
        );
    }
    for row in nodes.values().filter(|node| node["aria"]["role"] == "Row") {
        assert!(
            !row["aria"]["on_action"].as_array().is_some_and(|actions| {
                actions
                    .iter()
                    .any(|action| action == "Click" || action == "Focus")
            }),
            "disabled table rows have no actionable accessibility operations"
        );
    }
}

#[gpui::test]
fn disabled_dataset_viewer_table_headers_and_rows_are_inert(cx: &mut TestAppContext) {
    let (view, vcx) = load(
        cx,
        screen(
            "generative/DatasetViewer",
            json!({
                "description": "",
                "disabled": true,
                "hideFilter": true,
                "items": [{
                    "content": "The launch moves to May.",
                    "label": "Summarize the meeting notes in two lines.",
                    "status": "Train",
                    "tokens": 38,
                    "value": "sample-0"
                }, {
                    "content": "Buenos dias.",
                    "label": "Translate good morning into Spanish.",
                    "status": "Train",
                    "tokens": 12,
                    "value": "sample-2"
                }],
                "label": "Training samples",
                "pageSize": 5,
                "title": "DatasetViewer audit instance"
            }),
            false,
        ),
    );
    assert_table_controls_are_inert(vcx, &["Prompt", "Answer", "Split", "Tokens"]);
    let header = vcx
        .debug_bounds("table-head prompt")
        .expect("Prompt header");
    vcx.simulate_click(header.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn disabled_ancestor_makes_virtual_table_headers_and_rows_inert(cx: &mut TestAppContext) {
    let (view, vcx) = load(
        cx,
        screen(
            "tables/VirtualTable",
            json!({
                "caption": "Caller supplied chart caption",
                "columns": [{"label": "Event"}, {"label": "Region"}, {"label": "Value"}],
                "label": "Caller label",
                "rows": [
                    {"cells": ["Event 1", "Europe", "873"]},
                    {"cells": ["Event 2", "Americas", "586"]}
                ],
                "tableSource": true,
                "virtualTotal": 100000
            }),
            true,
        ),
    );
    assert_table_controls_are_inert(vcx, &["Event", "Region", "Value"]);
    let header = vcx.debug_bounds("table-head col-0").expect("Event header");
    vcx.simulate_click(header.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn disabled_database_view_keeps_audit_rows_visible_and_inert(cx: &mut TestAppContext) {
    let (view, vcx) = load(
        cx,
        screen(
            "project/DatabaseView",
            json!({
                "disabled": true,
                "items": [{
                    "assignee": "Ana Lima",
                    "avatar": "AL",
                    "due": "2026-10-12",
                    "dueLabel": "Oct 12",
                    "priority": "Urgent",
                    "start": "2026-10-04",
                    "status": "In progress",
                    "title": "Write the client brief",
                    "value": "brief"
                }, {
                    "assignee": "Ben Ito",
                    "avatar": "BI",
                    "due": "2026-10-13",
                    "dueLabel": "Oct 13",
                    "priority": "High",
                    "start": "2026-10-10",
                    "status": "Todo",
                    "title": "Order plaster samples",
                    "value": "samples"
                }],
                "title": "",
                "today": "2026-10-13"
            }),
            false,
        ),
    );
    assert_table_controls_are_inert(vcx, &["Title", "Status", "Priority", "Assignee", "Due"]);
    let header = vcx.debug_bounds("table-head title").expect("Title header");
    let row = vcx
        .debug_bounds("table-row brief")
        .expect("visible audit row");
    vcx.simulate_click(header.center(), Modifiers::none());
    vcx.simulate_click(row.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("table-row brief").is_some());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn disabled_process_list_keeps_direct_audit_rows_visible_and_inert(cx: &mut TestAppContext) {
    let (view, vcx) = load(
        cx,
        screen(
            "terminal/ProcessList",
            json!({
                "disabled": true,
                "processes": [
                    {"cpu": 12.5, "memory": "48 MB", "name": "caller-worker", "pid": 4242, "user": "caller"},
                    {"cpu": 3.1, "memory": "24 MB", "name": "caller-indexer", "pid": 7123, "user": "caller"}
                ]
            }),
            false,
        ),
    );
    assert_table_controls_are_inert(
        vcx,
        &[
            "Select all rows",
            "Process",
            "PID",
            "User",
            "CPU %",
            "Memory",
            "Select 4242",
        ],
    );
    let header = vcx.debug_bounds("table-head name").expect("Name header");
    let row = vcx
        .debug_bounds("table-row 4242")
        .expect("visible audit process");
    vcx.simulate_click(header.center(), Modifiers::none());
    vcx.simulate_click(row.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("table-row 4242").is_some());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn disabled_ancestor_makes_process_list_audit_rows_inert(cx: &mut TestAppContext) {
    let (view, vcx) = load(
        cx,
        screen(
            "terminal/ProcessList",
            json!({
                "description": "",
                "processes": [
                    {"cpu": 41.8, "memory": "1240.0 MB", "name": "rust-analyzer", "pid": 733, "user": "ely"},
                    {"cpu": 23.4, "memory": "188.0 MB", "name": "gallery", "pid": 9001, "user": "ely"}
                ],
                "sourceLayout": true,
                "title": ""
            }),
            true,
        ),
    );
    assert_table_controls_are_inert(
        vcx,
        &[
            "Select all rows",
            "Process",
            "PID",
            "User",
            "CPU %",
            "Memory",
            "Select 733",
        ],
    );
    let header = vcx.debug_bounds("table-head name").expect("Name header");
    let row = vcx
        .debug_bounds("table-row 733")
        .expect("visible audit process");
    vcx.simulate_click(header.center(), Modifiers::none());
    vcx.simulate_click(row.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("table-row 733").is_some());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
