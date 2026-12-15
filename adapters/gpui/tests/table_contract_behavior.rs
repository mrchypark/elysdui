use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    let rows: Vec<Value> = (0..17)
        .map(|index| {
            let (owner, initials, status, revenue) = if index == 0 {
                ("Ada Lovelace".to_owned(), "AL", "Live", "90")
            } else if index == 1 {
                ("Bea Stone".to_owned(), "BS", "Draft", "10")
            } else {
                (
                    format!("Customer {index:02}"),
                    "CU",
                    if index % 2 == 0 { "Live" } else { "Draft" },
                    "50",
                )
            };
            json!({
                "id": format!("order-{index}"),
                "initials": initials,
                "cells": [owner, status, "Americas", revenue, "4.5%", "", ""],
                "trend": "0,19 16,5 32,14 48,7 64,12 80,2",
                "quota": 42,
                "growthTone": "success"
            })
        })
        .collect();
    let table = json!({
        "id": "orders",
        "type": "tables/DataTable",
        "props": {
            "paged": true,
            "pageSize": 8,
            "filterColumn": 2,
            "filterOptions": [
                {"value": "Live", "label": "Live"},
                {"value": "Draft", "label": "Draft"}
            ],
            "columns": [
                {"label": "Owner"}, {"label": "Status"}, {"label": "Region"},
                {"label": "Revenue"}, {"label": "Growth"}, {"label": "Trend"},
                {"label": "Quota"}
            ],
            "rows": rows,
            "footer": ["Sum $1,286,800", "Avg 6.4%", "Avg 49"]
        }
    });
    let root = if disabled {
        json!({
            "id": "disabled-table-card",
            "type": "layout/Card",
            "props": {"disabled": true},
            "children": [table]
        })
    } else {
        table
    };
    serde_json::from_value(json!({
        "version": "1",
        "id": "table-contract",
        "root": root
    }))
    .expect("valid primary paged DataTable fixture")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    disabled: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    load_at(cx, disabled, 820., 844., 16.)
}

fn load_at<'a>(
    cx: &'a mut TestAppContext,
    disabled: bool,
    width: f32,
    height: f32,
    rem: f32,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(move |window, _| {
        window.set_rem_size(px(rem));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(width), px(height)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn load_with_filter_column<'a>(
    cx: &'a mut TestAppContext,
    filter_column: f64,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let mut source = serde_json::to_value(screen(false)).expect("screen serializes");
    source["root"]["props"]["filterColumn"] = json!(filter_column);
    let source = serde_json::from_value(source).expect("valid filter-column screen");
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn paged_data_table_controls_wrap_inside_phone_and_max_font_viewports(cx: &mut TestAppContext) {
    for (width, rem) in [
        (320., 16.),
        (320., 16. * 53. / 17.),
        (402., 16.),
        (402., 16. * 53. / 17.),
    ] {
        let (_, vcx) = load_at(cx, false, width, 844., rem);
        for selector in [
            "data-table-search",
            "data-table-status-filter",
            "data-table-page-size",
            "data-table-density",
            "table-pager",
            "pagination-root",
        ] {
            let bounds = vcx.debug_bounds(selector).expect("table control");
            assert!(
                bounds.left() >= px(0.) && bounds.right() <= px(width),
                "{selector} escapes {width}px at rem {rem}: {bounds:?}"
            );
        }
    }
}

fn a11y(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
        .expect("accessibility tree JSON")
}

fn named<'a>(tree: &'a Value, label: &str) -> &'a Value {
    tree["nodes"]
        .as_object()
        .expect("a11y nodes")
        .values()
        .find(|node| node["aria"]["label"] == label)
        .unwrap_or_else(|| panic!("missing accessible control {label}"))
}

#[gpui::test]
fn paged_data_table_renders_primary_metadata_footer_and_accessible_controls(
    cx: &mut TestAppContext,
) {
    let (_, vcx) = load(cx, false);
    for selector in [
        "data-table-search",
        "data-table-status-filter",
        "data-table-page-size",
        "data-table-density",
        "table-columns-trigger",
        "data-table-paged",
        "table-footer col-3",
        "table-footer col-4",
        "table-footer col-5",
        "table-cell order-0 col-4",
    ] {
        assert!(vcx.debug_bounds(selector).is_some(), "{selector}");
    }
    let table = vcx.debug_bounds("data-table-paged").expect("paged table");
    for selector in [
        "data-table-search",
        "data-table-status-filter",
        "data-table-page-size",
    ] {
        let bounds = vcx.debug_bounds(selector).expect("primary control");
        assert!(
            bounds.left() >= table.left() && bounds.right() <= table.right(),
            "{selector}"
        );
    }
    let tree = a11y(vcx);
    for label in ["Search rows", "Status", "Rows per page", "Density"] {
        assert!(named(&tree, label)["aria"]["disabled"] != true, "{label}");
    }
    for (body_selector, footer_selector, label) in [
        (
            "table-cell order-0 col-3",
            "table-footer col-3",
            "Sum $1,286,800",
        ),
        ("table-cell order-0 col-4", "table-footer col-4", "Avg 6.4%"),
        ("table-cell order-0 col-5", "table-footer col-5", "Avg 49"),
    ] {
        let body = vcx.debug_bounds(body_selector).expect("body column");
        let footer = vcx
            .debug_bounds(footer_selector)
            .expect("aligned footer cell");
        assert_eq!(
            body.left(),
            footer.left(),
            "{footer_selector} starts with its body column"
        );
        assert_eq!(
            body.right(),
            footer.right(),
            "{footer_selector} keeps its body width"
        );
        assert_eq!(named(&tree, label)["aria"]["role"], "Cell", "{label}");
    }
}

#[gpui::test]
fn paged_data_table_uses_filter_column_selection_sort_paging_and_local_state(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load(cx, false);
    let status = vcx
        .debug_bounds("table-head col-1")
        .expect("sortable Status header");
    vcx.simulate_click(status.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("table-row order-1").is_some(),
        "Status ascending shows the first Draft row on page one"
    );
    assert!(
        vcx.debug_bounds("table-row order-0").is_none(),
        "Status ascending puts all eight Draft rows before Ada's Live row"
    );

    let row = vcx.debug_bounds("table-row order-1").unwrap();
    vcx.simulate_click(row.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events(),
            &[elysdui_gpui::catalogue::CatalogueEvent {
                node_id: "orders".into(),
                component_type: "tables/DataTable".into(),
                event: "ely:change".into(),
                value: json!({"action": "select-rows", "count": 1}),
            }],
            "primary selection reports every checked row"
        );
    });

    let next = vcx
        .debug_bounds("pagination-next")
        .expect("native next page");
    vcx.simulate_click(next.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("table-row order-8").is_some(),
        "page two renders after Next"
    );
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().last().map(|event| &event.value),
            Some(&json!({"action": "page", "page": 2, "pageSize": 8})),
            "primary pager reports its one-based page and active size"
        );
    });
    let next = vcx
        .debug_bounds("pagination-next")
        .expect("native next page");
    vcx.simulate_click(next.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("table-row order-16").is_some(),
        "page three renders before the page-size reset"
    );
    let page_size = vcx.debug_bounds("data-table-page-size").unwrap();
    vcx.simulate_click(page_size.center(), Modifiers::none());
    vcx.simulate_keystrokes("down enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 3, "page size remains local");
    });
    assert!(
        vcx.debug_bounds("table-row order-0").is_some()
            && vcx.debug_bounds("table-row order-16").is_none(),
        "primary page-size changes reset to the first page instead of clamping"
    );
    let density = vcx.debug_bounds("data-table-density").expect("Density");
    vcx.simulate_click(density.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 3, "density remains local");
    });

    let filter = vcx
        .debug_bounds("data-table-status-filter")
        .expect("primary Status filter");
    vcx.simulate_click(filter.center(), Modifiers::none());
    vcx.simulate_keystrokes("down enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().last().map(|event| &event.value),
            Some(&json!({"action": "filter", "column": 2, "value": "Live"})),
            "primary filter reports its raw table-cell index"
        );
    });
    assert!(
        vcx.debug_bounds("table-row order-0").is_some(),
        "Status column keeps Live row"
    );
    assert!(
        vcx.debug_bounds("table-row order-1").is_none(),
        "filterColumn 2 maps past the selection cell to Status, not Region"
    );

    let search = vcx.debug_bounds("data-table-search").expect("Search rows");
    vcx.simulate_click(search.center(), Modifiers::none());
    vcx.simulate_input("Ada");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 4, "search remains local");
    });
    assert!(vcx.debug_bounds("table-row order-0").is_some());
}

#[gpui::test]
fn paged_data_table_invalid_primary_filter_cell_matches_no_rows(cx: &mut TestAppContext) {
    for raw_index in [0., 999.] {
        let (view, vcx) = load_with_filter_column(cx, raw_index);
        let filter = vcx
            .debug_bounds("data-table-status-filter")
            .expect("primary Status filter");
        vcx.simulate_click(filter.center(), Modifiers::none());
        vcx.simulate_keystrokes("down enter");
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds("table-row order-0").is_none()
                && vcx.debug_bounds("table-row order-16").is_none(),
            "nonempty primary filter at DOM cell {raw_index} must not clamp to a data column"
        );
        vcx.read_entity(&view, |view, _| {
            assert_eq!(
                view.events().last().map(|event| &event.value),
                Some(&json!({"action": "filter", "column": raw_index as usize, "value": "Live"})),
            );
        });
    }
}

#[gpui::test]
fn paged_data_table_disambiguates_colliding_row_keys_without_dropping_rows(
    cx: &mut TestAppContext,
) {
    let mut source = serde_json::to_value(screen(false)).expect("screen serializes");
    let rows = source["root"]["props"]["rows"]
        .as_array_mut()
        .expect("fixture rows");
    rows[0]["id"] = json!("raw-2");
    rows[1]["id"] = json!("raw");
    rows[2]["id"] = json!("raw");
    rows[2]["cells"] = json!(["", "Live", "Americas", "1.25", "", "", ""]);
    let source = serde_json::from_value(source).expect("valid colliding-row screen");
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
    });
    vcx.run_until_parked();

    for selector in ["table-row raw-2", "table-row raw", "table-row raw-2-1"] {
        let row = vcx.debug_bounds(selector).expect("unique rendered row");
        vcx.simulate_click(row.center(), Modifiers::none());
        vcx.run_until_parked();
    }
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), 3));
}

#[gpui::test]
fn paged_data_table_local_state_is_excluded_from_form_submit(cx: &mut TestAppContext) {
    let table = serde_json::to_value(screen(false)).expect("screen serializes")["root"].clone();
    let source: Screen = serde_json::from_value(json!({
        "version": "1", "id": "table-form",
        "root": {"id": "form", "type": "form", "children": [table]}
    }))
    .expect("valid form table screen");
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let row = vcx
        .debug_bounds("table-row order-0")
        .expect("selectable row");
    vcx.simulate_click(row.center(), Modifiers::none());
    let search = vcx.debug_bounds("data-table-search").expect("Search rows");
    vcx.simulate_click(search.center(), Modifiers::none());
    vcx.simulate_input("Ada");
    vcx.run_until_parked();
    vcx.update(|_, cx| view.update(cx, |view, cx| view.submit("form", cx)));
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().last().map(|event| &event.value),
            Some(&json!({}))
        );
        assert!(view.value("orders:search").is_none());
        assert!(view.value("orders:selection").is_none());
    });
}

#[gpui::test]
fn disabled_paged_data_table_keeps_primary_controls_accessible_and_inert(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, true);
    let tree = a11y(vcx);
    for label in [
        "Search rows",
        "Status",
        "Rows per page",
        "Density",
        "Previous page",
        "Next page",
    ] {
        let control = named(&tree, label);
        assert_eq!(control["aria"]["disabled"], true, "{label}");
    }
    for selector in [
        "data-table-status-filter",
        "data-table-page-size",
        "table-head col-1",
    ] {
        let target = vcx
            .debug_bounds(selector)
            .expect("visible disabled table control");
        vcx.simulate_click(target.center(), Modifiers::none());
        vcx.run_until_parked();
    }
    for selector in ["pagination-previous", "pagination-next"] {
        assert!(
            vcx.debug_bounds(selector).is_some(),
            "disabled table keeps {selector} visible and inert"
        );
    }
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty());
        assert!(view.value("orders:filter").is_none());
        assert!(view.value("orders:page-size").is_none());
    });
}
