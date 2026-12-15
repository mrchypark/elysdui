use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, Modifiers, TestAppContext};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    id: &str,
    node: serde_json::Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version":"1","id":id,"root":node
    }))
    .expect("data display screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn tag_rows_preserve_precedence_and_remove_only_the_selected_tag(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let tag = || {
        json!({"id":"tags","type":"data/Tag","props":{"tagRows":[[
            {"label":"Research","value":"research"},{"label":"Design","value":"design","removable":true}
        ], [{"label":"Next row","value":"next"}]], "items":[{"label":"Ignored fallback","value":"ignored"}]}})
    };
    let (view, vcx) = load(cx, "tag-enabled", tag());
    let remove = vcx
        .debug_bounds("tag-remove cat-node-1-0-tags-tag-1")
        .expect("removable caller tag close control");
    assert!(remove.size.width >= px(48.) && remove.size.height >= px(48.));
    let first = vcx.debug_bounds("cat-tag-tags-0").unwrap();
    let next = vcx.debug_bounds("cat-tag-tags-2").unwrap();
    assert!(next.top() >= first.bottom(), "declared tag rows must remain separate");
    assert!(vcx.debug_bounds("cat-tag-tags-3").is_none(), "tagRows take precedence over fallback items");
    vcx.simulate_click(
        remove.center(),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("cat-tag-tags-1").is_none(), "the removed caller tag must disappear");
    assert!(vcx.debug_bounds("cat-tag-tags-0").is_some(), "other caller tags must remain");
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("tag remove event");
        assert_eq!(event.event, "tag-remove");
        assert_eq!(event.value, json!({"value":"design"}));
    });
}

#[gpui::test]
fn property_grid_and_timeline_render_caller_groups_and_items_at_phone_width(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (_, vcx) = load(
        cx,
        "property-grid-screen",
        json!({"id":"properties","type":"data/PropertyGrid","props":{"groups":[
            {"label":"Layout","fields":[{"label":"Direction","name":"direction","options":[{"value":"row","label":"Row","selected":true},{"value":"column","label":"Column"}]},{"label":"Visible","name":"visible","switch":true,"checked":true}]},
            {"label":"Export","collapsed":true,"fields":[{"label":"Scale","name":"scale","value":"2"}]}
        ]}}),
    );
    let grid_field = vcx
        .debug_bounds("cat-property-properties-0-0")
        .expect("first caller property field");
    assert!(
        grid_field.size.width > px(0.) && grid_field.size.height > px(0.),
        "grid must expose a visible caller property field"
    );

    let (_, vcx) = load(
        cx,
        "timeline-screen",
        json!({"id":"timeline","type":"data/Timeline","props":{"timelines":[
            {"items":[{"label":"Build started","time":"14:02","detail":"main","tone":"success"},{"label":"Tests passed","time":"14:06"}]},
            {"items":[{"label":"Launch","time":"Apr 30"}]}
        ]}}),
    );
    assert!(
        vcx.debug_bounds("cat-timeline-timeline").is_some(),
        "timeline must have a visible rendered root"
    );
}
