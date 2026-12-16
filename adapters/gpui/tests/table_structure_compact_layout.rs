use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, Styled, InteractiveElement, StatefulInteractiveElement, Modifiers, Pixels, ScrollDelta, ScrollEvent, ScrollSource,
    TestAppContext, TouchPhase, point, px, size,
};
use serde_json::{Value, json};

struct Host(Entity<CatalogueView>, gpui::ScrollHandle);
impl Render for Host {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div().id("test-scroll").debug_selector(|| "table-test-scroll".into())
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.1)
            // Match the iOS host: the scroll container measures a content div.
            .child(gpui::div().w_full().flex_none().child(self.0.clone()))
    }
}

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "table-structure-compact-layout",
        "root": {"id": "table", "type": "devtools/TableStructureEditor", "props": {
            "devtools": {
                "fields": [
                    {"name": "organization_membership_external_reference_identifier", "type": "varchar(255)", "nullable": true, "default": "caller_default_membership_reference"},
                    {"name": "audit_event_correlation_identifier", "type": "uuid", "nullable": false, "primary": true}
                ],
                "indexes": [
                    {"name": "organization_membership_external_reference_identifier_idx", "fields": ["organization_membership_external_reference_identifier"], "unique": true, "method": "btree"},
                    {"name": "audit_event_correlation_identifier_lookup_idx", "fields": ["audit_event_correlation_identifier"], "unique": false, "method": "hash"}
                ]
            }
        }}
    }))
    .expect("valid lower-camel TableStructureEditor compact screen")
}

fn contains(outer: Bounds<Pixels>, inner: Bounds<Pixels>, name: &str) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{name} must stay within its containing flow: {inner:?} in {outer:?}"
    );
}

fn labelled(tree: &Value, label: &str) -> usize {
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter(|node| node["aria"]["label"] == label)
        .count()
}

#[gpui::test]
fn table_structure_compact_touch_layout_keeps_controls_distinct_and_scrollable(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem) in [
        (402., 17.),
        (820., 17.),
        (402., 53.),
        (820., 53.),
    ] {
        let (host, vcx) = cx.add_window_view(move |window, cx| {
            window.set_rem_size(px(rem));
            Host(cx.new(|_| CatalogueView::new()), gpui::ScrollHandle::new())
        });
        let view = vcx.read_entity(&host, |host, _| host.0.clone());
        vcx.simulate_resize(size(px(width), px(844.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
        });
        vcx.run_until_parked();

        let scroll = vcx
            .debug_bounds("table-test-scroll")
            .expect("TableStructure scroll surface");
        let fields = vcx
            .debug_bounds("table-structure-fields")
            .expect("TableStructure field editor");
        assert!(
            fields.left() >= scroll.left() && fields.right() <= scroll.right(),
            "field editor must use the available {width}px flow without overflowing it: {fields:?} in {scroll:?}"
        );
        if width == 820. && rem == 17. {
            let remove = vcx
                .debug_bounds("table-structure-remove-0")
                .expect("normal iPad first field remove");
            assert!(
                remove.left() > fields.left() + fields.size.width * 0.85,
                "normal iPad keeps the remove action in the right table column instead of an unnecessary stack: {remove:?} in {fields:?}"
            );
        }
        let indexes = vcx
            .debug_bounds("table-structure-indexes")
            .expect("index manager flow");
        for (name, bounds) in [
            ("first field remove", vcx.debug_bounds("table-structure-remove-0").expect("first remove")),
            ("second field remove", vcx.debug_bounds("table-structure-remove-1").expect("second remove")),
            ("add field", vcx.debug_bounds("table-structure-add").expect("Add field")),
            ("indexes", indexes),
            (
                "long unique index",
                vcx.debug_bounds("table-structure-index-organization_membership_external_reference_identifier_idx")
                    .expect("long unique index row"),
            ),
            (
                "long lookup index",
                vcx.debug_bounds("table-structure-index-audit_event_correlation_identifier_lookup_idx")
                    .expect("long lookup index row"),
            ),
        ] {
            assert!(
                bounds.left() >= px(0.) && bounds.right() <= px(width),
                "{name} must fit the {width}px touch width at {rem}px rem: {bounds:?}"
            );
        }

        let first_remove = vcx.debug_bounds("table-structure-remove-0").unwrap();
        let second_remove = vcx.debug_bounds("table-structure-remove-1").unwrap();
        assert!(
            first_remove.bottom() <= second_remove.top() || second_remove.bottom() <= first_remove.top(),
            "separate field rows must not overlap their remove controls at {width}px/{rem}px: {first_remove:?}, {second_remove:?}"
        );

        let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
            window.debug_a11y_tree_json().expect("TableStructure accessibility tree")
        }))
        .expect("valid accessibility JSON");
        for label in ["Type", "Empty", "Key"] {
            assert_eq!(
                labelled(&tree, label),
                2,
                "{label} must appear once per field, without a duplicate stacked caption at {width}px/{rem}px"
            );
        }

        vcx.simulate_event(ScrollEvent {
            position: scroll.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-10_000.))),
            modifiers: Modifiers::none(),
            source: ScrollSource::Touch,
            touch_phase: TouchPhase::Moved,
        });
        vcx.run_until_parked();
        vcx.read_entity(&host, |host, _| {
            assert_eq!(host.1.offset().y, -host.1.max_offset().y,
                "scroll must reach the end at {width}px/{rem}px");
        });
        let create = vcx
            .debug_bounds("table-structure-create-index")
            .expect("final Create index control");
        let scrolled = vcx
            .debug_bounds("table-test-scroll")
            .expect("TableStructure scroll surface after scroll");
        contains(scrolled, create, "final Create index control after scroll");
    }
}
