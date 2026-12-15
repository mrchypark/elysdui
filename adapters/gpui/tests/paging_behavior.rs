use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px};
use serde_json::{Value, json};
fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(
        json!({"version":"1","id":"paging-test","root":{"id":"paging","type":kind,"props":props}}),
    )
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
fn pagination_disabled_and_direction_flags_keep_state_unchanged(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (props, targets) in [
        (
            json!({"page":"2","total":"4","disabled":true,"jump":true}),
            vec![
                "pagination-next",
                "pagination-previous",
                "pagination-page-3",
            ],
        ),
        (
            json!({"page":"2","total":"4","previousDisabled":true,"nextDisabled":true}),
            vec!["pagination-next", "pagination-previous"],
        ),
    ] {
        let (view, vcx) = load(cx, "navigation/Pagination", props);
        for target in targets {
            let b = vcx.debug_bounds(target).unwrap();
            vcx.simulate_click(b.center(), Modifiers::none());
            vcx.run_until_parked();
        }
        vcx.read_entity(&view, |v, _| assert!(v.events().is_empty()));
    }
}
#[gpui::test]
fn load_more_reveals_exact_pages_and_stops_at_total(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "motion/LoadMore",
        json!({"shown":1,"pageSize":2,"items":[{"label":"one"},{"label":"two"},{"label":"three"},{"label":"four"}]}),
    );
    assert!(vcx.debug_bounds("load-more-row-0").is_some());
    assert!(vcx.debug_bounds("load-more-row-1").is_none());
    for (shown, selector) in [(3, "load-more-row-2"), (4, "load-more-row-3")] {
        let b = vcx.debug_bounds("load-more-button").unwrap();
        vcx.simulate_click(b.center(), Modifiers::none());
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds(selector).is_none(),
            "rows stay unchanged while loading"
        );
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(250));
        vcx.run_until_parked();
        assert!(vcx.debug_bounds(selector).is_some());
        vcx.read_entity(&view, |v, _| {
            assert_eq!(v.value("paging"), Some(&json!(shown)))
        });
    }
    assert!(vcx.debug_bounds("load-more-button").is_none());
}
#[gpui::test]
fn disabled_load_more_does_not_reveal_or_emit(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "motion/LoadMore",
        json!({"disabled":true,"items":[{"label":"one"}]}),
    );
    let b = vcx.debug_bounds("load-more-button").unwrap();
    vcx.simulate_click(b.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("load-more-row-0").is_none());
    vcx.read_entity(&view, |v, _| assert!(v.events().is_empty()));
}

#[gpui::test]
fn declared_page_entries_keep_gaps_disabled_values_and_custom_targets(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "navigation/Pagination",
        json!({"page":"2","total":"4","previousPage":"1","nextPage":"4","items":[{"value":"1","label":"First"},{"value":"2","label":"Second","selected":true},{"gap":true},{"value":"3","label":"Locked","disabled":true},{"value":"4","label":"Last"}]}),
    );
    vcx.read_entity(&view, |v, _| {
        assert_eq!(v.value("paging"), Some(&json!("2")))
    });
    assert!(vcx.debug_bounds("declared-pagination-gap-2").is_some());
    let locked = vcx.debug_bounds("declared-pagination-page-3").unwrap();
    vcx.simulate_click(locked.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |v, _| assert!(v.events().is_empty()));
    let next = vcx.debug_bounds("declared-pagination-next").unwrap();
    vcx.simulate_click(next.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |v, _| {
        assert_eq!(v.value("paging"), Some(&json!("4")))
    });
    let previous = vcx.debug_bounds("declared-pagination-previous").unwrap();
    vcx.simulate_click(previous.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |v, _| {
        assert_eq!(v.value("paging"), Some(&json!("1")))
    });
}

#[gpui::test]
fn load_more_honors_delay_and_blocks_duplicate_requests(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "motion/LoadMore",
        json!({"demoDelay":500,"pageSize":1,"shown":0,"value":"9","items":[{"value":"99","label":"Row"}]}),
    );
    assert!(vcx.debug_bounds("load-more-row-0").is_none());
    let b = vcx.debug_bounds("load-more-button").unwrap();
    vcx.simulate_click(b.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.simulate_click(b.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.executor()
        .advance_clock(std::time::Duration::from_millis(499));
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("load-more-row-0").is_none());
    vcx.executor()
        .advance_clock(std::time::Duration::from_millis(1));
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("load-more-row-0").is_some());
    vcx.read_entity(&view, |v, _| {
        assert_eq!(v.events().iter().filter(|e| e.event == "click").count(), 1);
        assert_eq!(v.events().iter().filter(|e| e.event == "change").count(), 1);
    });
}
