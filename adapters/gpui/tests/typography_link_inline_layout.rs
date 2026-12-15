use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::{CatalogueRegistry, CatalogueView}, dashboard::Screen};
use gpui::{AppContext, Bounds, Modifiers, Pixels, TestAppContext, px, size};
use serde_json::json;

fn load<'a>(
    cx: &'a mut TestAppContext,
    width: f32,
    rem: f32,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "typography-link-inline-layout",
        "root": {"id": "inline-link", "type": "typography/Link", "props": {
            "before": "Caller before audit-typography-16",
            "label": "Caller use Link",
            "after": "Caller after audit-typography-16",
            "href": "https://example.com/caller-link"
        }}
    }))
    .expect("valid inline Link screen");
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(rem));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(width), px(874.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn contained(bounds: Bounds<Pixels>, width: f32, name: &str) {
    assert!(
        bounds.left() >= px(0.) && bounds.right() <= px(width),
        "{name} must stay inside the {width}px viewport: {bounds:?}"
    );
}

fn overlaps(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    a.left() < b.right() && b.left() < a.right() && a.top() < b.bottom() && b.top() < a.bottom()
}

fn follows(previous: Bounds<Pixels>, next: Bounds<Pixels>) -> bool {
    let same_row = next.top() < previous.bottom() && previous.top() < next.bottom();
    if same_row {
        next.left() >= previous.right()
    } else {
        next.top() >= previous.bottom()
    }
}

#[gpui::test]
fn inline_link_fragments_wrap_without_collapsing_or_overlapping(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (width, rem) in [(320., 16.), (390., 16.), (820., 16.), (320., 16. * 53. / 17.), (390., 16. * 53. / 17.), (820., 16. * 53. / 17.)] {
        let (_, vcx) = load(cx, width, rem);
        let before = vcx.debug_bounds("typography-link-before-inline-link").unwrap();
        let link = vcx.debug_bounds("typography-link-fragment-inline-link").unwrap();
        let after = vcx.debug_bounds("typography-link-after-inline-link").unwrap();
        for (name, bounds) in [("before", before), ("link", link), ("after", after)] {
            contained(bounds, width, name);
        }
        assert!(!overlaps(before, link) && !overlaps(link, after) && !overlaps(before, after), "inline fragments must not overlap: {before:?} {link:?} {after:?}");
        assert!(link.size.width > px(40.), "link must retain a usable inline width: {link:?}");
        assert!(follows(before, link) && follows(link, after), "fragments must preserve before/link/after reading order: {before:?} {link:?} {after:?}");
    }
}

#[gpui::test]
fn inline_link_click_uses_the_exact_caller_url(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, 320., 16. * 53. / 17.);
    let link = vcx.debug_bounds("typography-link-inline-link").unwrap();
    vcx.simulate_click(link.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().last().unwrap().value, json!("https://example.com/caller-link"));
    });
}

#[test]
fn typography_link_rejects_unsupported_disabled_property() {
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "typography-link-invalid-property",
        "root": {"id": "inline-link", "type": "typography/Link", "props": {
            "label": "Caller use Link",
            "href": "https://example.com/caller-link",
            "disabled": true
        }}
    }))
    .expect("screen syntax remains valid");
    let error = CatalogueRegistry::global()
        .validate_screen(&screen)
        .expect_err("Link must reject unsupported disabled");
    assert!(error.message.contains("unknown property 'disabled'"));
}
