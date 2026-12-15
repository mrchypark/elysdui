use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

#[gpui::test]
fn maximum_phone_tool_permissions_scroll_into_view_and_honor_disabled(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for disabled in [false, true] {
        let screen: Screen = serde_json::from_value(json!({
            "version":"1", "id":"large-permissions", "root": {
                "id":"registry", "type":"agent/ToolRegistry Panel", "props": {
                    "disabled":disabled,
                    "tools":[{"value":"read-file","label":"Read file","content":"Read source","access":"allow"}]
                }
            }
        })).unwrap();
        let (view, vcx) = cx.add_window_view(|window, _| {
            window.set_rem_size(px(16. * 53. / 17.));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(390.), px(844.)));
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
        vcx.run_until_parked();
        let first = vcx.debug_bounds("segment allow").expect("first permission");
        assert!(first.left() >= px(0.) && first.right() <= px(390.), "first permission fits: {first:?}");
        vcx.simulate_event(gpui::ScrollEvent {
            position: first.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(-10000.), px(0.))),
            modifiers: Modifiers::none(), touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Touch,
        });
        vcx.run_until_parked();
        let last = vcx.debug_bounds("segment deny").expect("last permission");
        assert!(last.left() >= px(0.) && last.right() <= px(390.), "last permission is reachable: {last:?}");
        vcx.simulate_click(last.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.events().iter().filter(|event| event.event == "ely:change").count(), usize::from(!disabled));
        });
        let tree: serde_json::Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())).unwrap();
        let deny = tree["nodes"].as_object().unwrap().values().find(|node| node["aria"]["label"] == "Deny").expect("named permission");
        assert_eq!(deny["aria"]["disabled"], disabled);
    }
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    props: serde_json::Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version":"1", "id":"tool-registry-behavior",
        "root":{"id":"registry","type":"agent/ToolRegistry Panel","props":props}
    }))
    .unwrap();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

#[gpui::test]
fn tool_registry_filters_once_per_edit_and_emits_access_change_and_action(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        json!({
            "placeholder":"Find caller tools",
            "tools":[
                {"value":"read-file","label":"Read file","content":"Read source","access":"ask"},
                {"value":"write-file","title":"Write file","content":"Write source","access":"deny"}
            ]
        }),
    );
    click(vcx, "tool-registry-search");
    vcx.simulate_input("write");
    vcx.run_until_parked();
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("read");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let filters: Vec<_> = view
            .events()
            .iter()
            .filter(|event| event.event == "ely:change" && event.value["name"] == "tool-filter")
            .map(|event| event.value.clone())
            .collect();
        assert_eq!(
            filters,
            vec![
                json!({"name":"tool-filter","value":"w","type":"search"}),
                json!({"name":"tool-filter","value":"wr","type":"search"}),
                json!({"name":"tool-filter","value":"wri","type":"search"}),
                json!({"name":"tool-filter","value":"writ","type":"search"}),
                json!({"name":"tool-filter","value":"write","type":"search"}),
                json!({"name":"tool-filter","value":"r","type":"search"}),
                json!({"name":"tool-filter","value":"re","type":"search"}),
                json!({"name":"tool-filter","value":"rea","type":"search"}),
                json!({"name":"tool-filter","value":"read","type":"search"})
            ]
        );
    });
    click(vcx, "segment deny");
    vcx.read_entity(&view, |view, _| {
        let events = view.events();
        assert!(events.iter().any(|event| {
            event.event == "ely:change"
                && event.value
                    == json!({"name":"tool-access","value":"read-file","access":"deny"})
        }));
        assert!(events.iter().any(|event| {
            event.event == "ely:action"
                && event.value
                    == json!({"action":"set-tool-access","toolId":"read-file","access":"deny"})
        }));
    });
}

#[gpui::test]
fn disabled_tool_registry_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        json!({
            "disabled":true,
            "tools":[{"value":"read-file","label":"Read file","access":"ask"}]
        }),
    );
    click(vcx, "tool-registry-search");
    vcx.simulate_input("read");
    vcx.run_until_parked();
    click(vcx, "segment deny");
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
