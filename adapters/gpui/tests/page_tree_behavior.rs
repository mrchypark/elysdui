use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn screen(items: serde_json::Value, favorites: serde_json::Value, disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "page-tree-behavior",
        "root": { "id": "pages", "type": "documents/PageTree", "props": {
            "items": items, "favorites": favorites, "disabled": disabled
        }}
    }))
    .expect("valid PageTree fixture")
}

#[gpui::test]
fn page_tree_favorites_use_value_label_and_unpin_the_local_list(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(
                    json!([]),
                    json!([
                        { "value": "guide", "label": "Caller guide" },
                        { "value": "notes", "label": "" }
                    ]),
                    false,
                ),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();

    let guide_open = vcx
        .debug_bounds("favorite-open-guide")
        .expect("PageTree value renders a favorite open control");
    vcx.simulate_click(guide_open.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events()
                .iter()
                .any(|event| { event.event == "change" && event.value == json!("guide") })
        );
    });

    // Opening a favorite emits a change and rerenders CatalogueView. Refresh the
    // native button bound before a second, independent gesture.
    let guide_remove = vcx
        .debug_bounds("favorite-remove-guide")
        .expect("favorite remains available after opening");
    vcx.simulate_click(guide_remove.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "ely:action"
                && event.value
                    == json!({
                        "action": "unpin-favorite", "value": "guide", "order": ["notes"]
                    })
        }));
        assert!(view.events().iter().any(|event| {
            event.event == "change"
                && event.value == json!({ "name": "favorites", "value": ["notes"] })
        }));
    });
    assert!(vcx.debug_bounds("favorite-remove-guide").is_none());
    assert!(
        vcx.debug_bounds("favorite-open-notes").is_some(),
        "missing labels fall back to Value on the actual open control"
    );

    let tree = vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("run with GPUI_A11Y_ACTIVE=1")
    });
    assert!(!tree.contains("Caller guide"));
    assert!(tree.contains("notes"), "missing labels fall back to Value");
    assert!(!tree.contains("Home"));
}

#[gpui::test]
fn disabled_page_tree_favorites_do_not_open_or_unpin(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(
                    json!([]),
                    json!([{ "value": "guide", "label": "Caller guide" }]),
                    true,
                ),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();

    let remove = vcx
        .debug_bounds("favorite-remove-guide")
        .expect("disabled favorite remains visible");
    vcx.simulate_click(remove.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("favorite-remove-guide").is_some());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
