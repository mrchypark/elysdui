use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::TestAppContext;
use serde_json::json;

fn screen(kind: &str, locale: &str, value: f64) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "locale-boundaries",
        "root": { "id": "locale", "type": kind, "props": {
            "locale": locale, "value": value
        }}
    }))
    .expect("valid locale screen")
}

fn render<'a>(
    kind: &str,
    locale: &str,
    value: f64,
    cx: &'a mut TestAppContext,
) -> &'a mut gpui::VisualTestContext {
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(kind, locale, value), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    vcx
}

#[gpui::test]
fn i18n_provider_empty_falls_back_to_en_us(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let mut vcx = render("i18n/I18nProvider", "", 12345.67, cx);
    assert!(vcx.debug_bounds("locale-resolved-en-US-ltr").is_some());
    assert!(vcx.debug_bounds("locale-fallback-notice").is_none());
    assert!(vcx
        .debug_bounds("locale-display-en-US-12,345.67-")
        .is_some());
}

#[gpui::test]
fn i18n_provider_de_de_keeps_supported_formatting(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let mut vcx = render("i18n/I18nProvider", "de-DE", 12345.67, cx);
    assert!(vcx.debug_bounds("locale-resolved-de-DE-ltr").is_some());
    assert!(vcx.debug_bounds("locale-fallback-notice").is_none());
    assert!(vcx
        .debug_bounds("locale-display-de-DE-12.345,67-")
        .is_some());
}

#[gpui::test]
fn locale_number_unknown_falls_back_without_panicking(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let mut vcx = render("i18n/LocaleNumber", "zz-ZZ", 1234.56, cx);
    assert!(vcx.debug_bounds("locale-resolved-en-US").is_some());
    assert!(vcx.debug_bounds("locale-fallback-notice").is_some());
    assert!(vcx.debug_bounds("locale-number-1,234.56").is_some());
}

#[gpui::test]
fn i18n_provider_he_il_keeps_supported_formatting(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let mut vcx = render("i18n/I18nProvider", "he-IL", 12345.67, cx);
    assert!(vcx.debug_bounds("locale-resolved-he-IL-rtl").is_some());
    assert!(vcx.debug_bounds("locale-fallback-notice").is_none());
    assert!(vcx
        .debug_bounds("locale-display-he-IL-12,345.67-")
        .is_some());
}
