use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(kind: &str, props: Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "palette-behavior",
        "root": {"id": "root", "type": "layout/Stack", "children": [{
            "id": "palette", "type": kind, "props": props
        }]}
    }))
    .expect("valid palette screen")
}

fn open<'a>(
    kind: &str,
    props: Value,
    cx: &'a mut TestAppContext,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(kind, props), window, cx).unwrap();
        })
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, _| {
        assert_eq!(window.viewport_size(), size(px(390.), px(844.)));
    });
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    (view, vcx)
}

fn item_props(disabled: bool) -> Value {
    json!({
        "items": [
            {"label": "Blocked", "value": "blocked", "disabled": true},
            {"label": "Selected", "value": "selected", "selected": true},
            {"label": "Other", "value": "other"}
        ],
        "disabled": disabled
    })
}

fn open_enabled_palette(vcx: &mut gpui::VisualTestContext) {
    let trigger = vcx
        .debug_bounds("catalogue-palette-open-palette")
        .expect("enabled palette trigger");
    vcx.simulate_click(trigger.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
}

fn open_disabled_palette(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext) {
    vcx.update(|_, cx| {
        view.update(cx, |view, cx| view.set_value("palette", json!(true), cx));
    });
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
}

#[gpui::test]
fn open_palette_root_disabled_suppresses_item_activation(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    for kind in [
        "navigation/CommandPalette",
        "navigation/QuickOpen",
        "navigation/QuickSwitcher",
        "navigation/SearchPalette",
    ] {
        let (view, vcx) = open(kind, item_props(true), cx);
        open_disabled_palette(&view, vcx);
        let card = vcx.debug_bounds("palette-card");
        let blocked = vcx.debug_bounds("palette-row-0");
        let selected = vcx.debug_bounds("palette-row-1");
        let events = vcx.read_entity(&view, |view, _| format!("{:?}", view.events()));
        eprintln!(
            "disabled palette {kind}: card={card:?} blocked={blocked:?} selected={selected:?} events={events}"
        );
        let row = vcx
            .debug_bounds("palette-row-1")
            .expect("selected palette item is rendered");
        vcx.simulate_click(row.center(), Modifiers::none());
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds("palette-card").is_some(),
            "{kind} remains open"
        );
        vcx.read_entity(&view, |view, _| {
            assert!(
                !view
                    .events()
                    .iter()
                    .any(|event| event.event == "ely:action"),
                "{kind} disabled item emitted an activation: {:?}",
                view.events()
            );
        });
    }
}

#[gpui::test]
fn palette_items_skip_disabled_and_enter_uses_declared_selected(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    for kind in [
        "navigation/CommandPalette",
        "navigation/QuickOpen",
        "navigation/QuickSwitcher",
        "navigation/SearchPalette",
    ] {
        let (view, vcx) = open(kind, item_props(false), cx);
        open_enabled_palette(vcx);
        let opened_events = vcx.read_entity(&view, |view, _| format!("{:?}", view.events()));
        eprintln!("enabled palette {kind}: opened events={opened_events}");
        let blocked = vcx
            .debug_bounds("palette-row-0")
            .expect("disabled palette item is rendered");
        vcx.simulate_click(blocked.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert!(
                !view
                    .events()
                    .iter()
                    .any(|event| event.event == "ely:action"),
                "{kind} disabled item emitted an activation: {:?}",
                view.events()
            );
        });

        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert!(
                view.events().iter().any(|event| {
                    event.event == "ely:action" && event.value == json!("selected")
                }),
                "{kind} did not activate its declared selected item: {:?}",
                view.events()
            );
        });
    }
}

#[gpui::test]
fn search_palette_filters_and_footer_close_work(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let props = json!({
        "filters": [
            {"value": "all", "label": "All", "selected": true},
            {"value": "api", "label": "API"}
        ],
        "items": [
            {"label": "Design guide", "value": "guide", "group": "Docs", "kind": "docs", "icon": "book"},
            {"label": "SearchPalette API", "value": "api-item", "group": "API", "kind": "api", "icon": "search"}
        ]
    });
    let (view, vcx) = open("navigation/SearchPalette", props, cx);
    open_enabled_palette(vcx);

    let api_chip = vcx
        .debug_bounds("palette-filter-1")
        .expect("API filter chip is rendered");
    vcx.simulate_click(api_chip.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events()
                .iter()
                .any(|event| event.event == "filter" && event.value == json!("api")),
            "filter click did not emit filter event: {:?}",
            view.events()
        );
    });

    // Only the API item remains after selecting the "api" filter chip.
    assert!(vcx.debug_bounds("palette-row-0").is_some());
    assert!(vcx.debug_bounds("palette-row-1").is_none());

    // Footer close button dismisses the palette cleanly.
    let footer_close = vcx
        .debug_bounds("palette-footer-close")
        .expect("desktop footer close button is rendered");
    vcx.simulate_click(footer_close.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("palette-card").is_none());
}
