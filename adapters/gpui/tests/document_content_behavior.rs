use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn screen(node_type: &str, props: serde_json::Value) -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"document-content",
        "root":{"id":"document","type":node_type,"props":props}
    }))
    .unwrap()
}

#[gpui::test]
fn document_and_pdf_text_pages_render_and_select_real_caller_content(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for node_type in [
        "documents/DocumentViewer",
        "documents/PDFViewer",
        "documents/PageThumbnailList",
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(
                    screen(
                        node_type,
                        json!({"pages":[
                            {"title":"Caller overview","content":"Caller text one"},
                            {"title":"Caller details","content":"Caller text two"}
                        ]}),
                    ),
                    window,
                    cx,
                )
                .unwrap()
            })
        });
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds("document-page-content-0").is_some(),
            "{node_type} renders text stage"
        );
        let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap_or_default());
        assert!(
            tree.contains("Caller overview") && tree.contains("Caller text one"),
            "{node_type} preserves caller page title and text"
        );
        let second = vcx
            .debug_bounds("document-page-select-1")
            .expect("second caller page control");
        vcx.simulate_click(second.center(), Modifiers::none());
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds("document-page-content-1").is_some(),
            "{node_type} selects second caller page"
        );
        let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap_or_default());
        assert!(
            tree.contains("Caller details") && tree.contains("Caller text two"),
            "{node_type} exposes selected caller page title and text"
        );
    }
}

#[gpui::test]
fn page_thumbnail_list_keeps_declared_text_page_content_in_a_bounded_viewport(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen("documents/PageThumbnailList", json!({"pages":[
                    {"title":"Thumbnail caller page","content":"Thumbnail caller text"}
                ]})),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();
    let stage = vcx
        .debug_bounds("document-page-content-0")
        .expect("declared text page stage");
    assert!(stage.bottom() <= px(844.));
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap_or_default());
    assert!(
        tree.contains("Thumbnail caller page") && tree.contains("Thumbnail caller text"),
        "declared thumbnail text page remains available to accessibility"
    );
}

#[gpui::test]
fn document_favorites_and_pins_render_caller_values_and_disabled_controls_are_inert(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(
                    "documents/Favorites",
                    json!({"favorites":[{"value":"lift","label":"Caller Lift"}]}),
                ),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();
    let favorite = vcx
        .debug_bounds("document-favorite-0")
        .expect("caller favorite");
    vcx.simulate_click(favorite.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| event.event == "ely:action"
            && event.value == json!({"action":"open-favorite","value":"lift"})))
    });

    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(
                screen(
                    "documents/Pinned",
                    json!({"disabled":true,"pinned":[{"value":"design","label":"Caller Design"}]}),
                ),
                window,
                cx,
            )
            .unwrap()
        })
    });
    vcx.run_until_parked();
    let pin = vcx.debug_bounds("document-pinned-0").expect("caller pin");
    vcx.simulate_click(pin.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
