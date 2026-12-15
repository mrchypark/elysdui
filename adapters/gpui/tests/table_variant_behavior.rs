use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, Modifiers, TestAppContext};
use serde_json::json;

fn table_node(kind: &str) -> serde_json::Value {
    json!({
        "id":"table", "type":kind,
        "props":{
            "columns":[
                {"label":"Owner"}, {"label":"Status"}, {"label":"Region"},
                {"label":"Revenue"}, {"label":"Growth"}, {"label":"Trend"},
                {"label":"Quota"}
            ],
            "filterOptions":[{"label":"Live", "value":"Live"}, {"label":"Draft", "value":"Draft"}],
            "rows":[{
                "cells":["Ada", "Live", "APAC", "$83,221", "10.5%", "", ""],
                "trend":"0,19 16,5 32,14 48,7 64,12 80,2",
                "quota":42
            }, {
                "cells":["Bea", "Draft", "EMEA", "$12,000", "2.0%", "", ""],
                "trend":"0,12 16,18 32,7 48,14 64,5 80,10",
                "quota":73
            }]
        }
    })
}

#[gpui::test]
fn table_toolbar_search_filter_density_and_export_follow_the_go_controls(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, "tables/TableToolbar");
    for selector in [
        "table-status-filter",
        "table-columns-trigger",
        "table-density-trigger",
        "table-export-trigger",
    ] {
        assert!(vcx.debug_bounds(selector).is_some(), "{selector}");
    }

    let search = vcx.debug_bounds("input-root").expect("search field");
    vcx.simulate_click(search.center(), Modifiers::none());
    vcx.simulate_input("Ada");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.values().get("table:search"), Some(&json!("Ada")));
    });
    assert!(vcx.debug_bounds("table-row row-0").is_some());
    assert!(vcx.debug_bounds("table-row row-1").is_none());

    let filter = vcx
        .debug_bounds("table-status-filter")
        .expect("status filter");
    vcx.simulate_click(filter.center(), Modifiers::none());
    vcx.simulate_keystrokes("down enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.values().get("table:filter"), Some(&json!("Live")));
        assert!(view.events().iter().any(|event| {
            event.event == "ely:change"
                && event.value == json!({"action":"filter", "column":1, "value":"Live"})
        }));
    });

    let density = vcx.debug_bounds("table-density-trigger").unwrap();
    vcx.simulate_click(density.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.values().get("table:density"), Some(&json!("compact")));
    });

    let export = vcx.debug_bounds("table-export-trigger").unwrap();
    vcx.simulate_click(export.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "ely:action" && event.value == json!({"action":"export"})
        }));
    });
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"semantic-table",
        "root":table_node(kind)
    }))
    .expect("semantic table screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn table_aliases_render_caller_trend_and_quota_in_their_declared_columns(cx: &mut TestAppContext) {
    for kind in [
        "tables/Sparkline",
        "tables/TableDensity",
        "tables/TableToolbar",
    ] {
        let (_, vcx) = load(cx, kind);
        let trend = vcx
            .debug_bounds("table-cell row-0 col-5")
            .expect("Trend must use column 5");
        let quota = vcx
            .debug_bounds("table-cell row-0 col-6")
            .expect("Quota must use column 6");
        assert!(trend.size.width > px(0.), "{kind}");
        assert!(quota.size.width > px(0.), "{kind}");
    }
}

#[gpui::test]
fn grouped_table_keeps_spark_and_progress_cells_at_the_go_template_indices(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"grouped-semantic-table",
        "root":{"id":"table","type":"tables/RowGrouping","props":{
            "columns":[
                {"label":"Owner"}, {"label":"Status"}, {"label":"Region"},
                {"label":"Revenue"}, {"label":"Growth"}, {"label":"Trend"},
                {"label":"Quota"}
            ],
            "groups":[{"label":"East","value":"east","rows":[{
                "cells":["Ada", "Live", "East", "$10", "4%", "", ""],
                "trend":"0,19 40,5 80,12", "quota":73
            }]}]
        }}
    }))
    .expect("grouped semantic table screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap());
    });
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("table-cell g0-r0 col-5").is_some());
    assert!(vcx.debug_bounds("table-cell g0-r0 col-6").is_some());
}
