use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool, item_disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "billing-disabled",
        "root": {"id": "billing", "type": "account/BillingHistory", "props": {
            "disabled": disabled,
            "items": [{
                "disabled": item_disabled,
                "value": "invoice-2026-09", "label": "Pro monthly",
                "description": "Pro monthly", "date": "2026-09-01",
                "amount": "20.00", "status": "paid"
            }]
        }}
    }))
    .expect("valid BillingHistory screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    disabled: bool,
    item_disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled, item_disabled), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
}

fn click_download(vcx: &mut gpui::VisualTestContext) {
    let download = vcx
        .debug_bounds("billing-history-download-invoice-2026-09")
        .expect("Download action");
    vcx.simulate_click(download.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn assert_download_disabled(vcx: &mut gpui::VisualTestContext) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("run with GPUI_A11Y_ACTIVE=1")
    }))
    .expect("valid accessibility tree");
    let disabled: Vec<_> = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .filter(|node| node["aria"]["label"] == "Download")
        .map(|node| node["aria"]["disabled"].as_bool())
        .collect();
    assert_eq!(disabled, vec![Some(true)]);
}

#[gpui::test]
fn billing_history_download_honors_disabled_state_and_reenables_once(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, false, false);
    click_download(vcx);
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "ely:action" && event.value == json!("invoice-2026-09")
        }));
    });

    load(&view, vcx, true, false);
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click_download(vcx);
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), before));

    assert_download_disabled(vcx);

    load(&view, vcx, false, false);
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click_download(vcx);
    vcx.read_entity(&view, |view, _| {
        let fresh = &view.events()[before..];
        assert_eq!(fresh.len(), 1);
        assert_eq!(fresh[0].event, "ely:action");
        assert_eq!(fresh[0].value, json!("invoice-2026-09"));
    });

    load(&view, vcx, true, true);
    load(&view, vcx, false, true);
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click_download(vcx);
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), before));
    assert_download_disabled(vcx);
}
