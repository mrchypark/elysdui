use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

fn provider_props(locale: &str) -> serde_json::Value {
    json!({
        "locale": locale, "rtl": if locale == "de-DE" { "true" } else { "false" },
        "options": [{"value":"en-US","label":"English"},{"value":"de-DE","label":"Deutsch"}],
        "catalogs": "{\"en-US\":{\"welcome\":\"Welcome {name}\",\"files\":\"{count} files in {folder}\",\"saved\":\"Last saved {date}\"},\"de-DE\":{\"welcome\":\"Willkommen {name}\",\"files\":\"{count} Dateien in {folder}\",\"saved\":\"Zuletzt gespeichert {date}\"}}",
        "messageItems": [
            {"key":"welcome","args":"{\"name\":\"Ada\"}","content":"wrong fallback"},
            {"key":"files","args":"{\"count\":{\"number\":1204,\"decimals\":0},\"folder\":\"Docs\"}"},
            {"key":"saved","args":"{\"date\":{\"date\":\"2026-09-01T00:00:00Z\",\"timeZone\":\"UTC\"}}"}
        ],
        "messages": ["must not render when MessageItems exist"],
        "value": 1234567.89, "decimals": "1",
        "date": "2026-09-01T00:00:00Z", "timeZone": "UTC",
        "items": [{"label":"Docs","content":"12 KB","icon":"file-text"}]
    })
}

fn screen_with_props(kind: &str, props: serde_json::Value) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "i18n-provider",
        "root": {"id": "i18n", "type": kind, "props": props}
    }))
    .expect("valid i18n provider screen")
}

fn screen(kind: &str, locale: &str) -> Screen {
    screen_with_props(kind, provider_props(locale))
}

#[gpui::test]
fn provider_uses_catalog_messages_arguments_caller_formats_and_file_rows(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen("i18n/I18nProvider", "en-US"), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();

    assert!(vcx.debug_bounds("locale-resolved-en-US-ltr").is_some());
    assert!(vcx
        .debug_bounds("locale-display-en-US-1,234,567.9-9/1/26")
        .is_some());
    assert!(vcx.debug_bounds("i18n-message-0-Welcome Ada").is_some());
    assert!(vcx
        .debug_bounds("i18n-message-1-1,204 files in Docs")
        .is_some());
    assert!(vcx
        .debug_bounds("i18n-message-2-Last saved 9/1/26")
        .is_some());
    assert!(vcx.debug_bounds("i18n-file-0-Docs-12 KB").is_some());
    assert!(vcx.debug_bounds("i18n-message-0-wrong fallback").is_none());
}

#[gpui::test]
fn provider_uses_the_selected_catalogue_locale_and_forced_rtl(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen("i18n/I18nProvider", "de-DE"), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();

    assert!(vcx.debug_bounds("locale-resolved-de-DE-rtl").is_some());
    assert!(vcx.debug_bounds("i18n-message-0-Willkommen Ada").is_some());
    assert!(vcx
        .debug_bounds("i18n-message-1-1.204 Dateien in Docs")
        .is_some());
}

#[gpui::test]
fn provider_uses_icu_script_direction_outside_the_legacy_language_list(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for (locale, selector) in [
        ("az-Arab", "locale-resolved-az-Arab-rtl"),
        ("az-Latn", "locale-resolved-az-Latn-ltr"),
    ] {
        let mut props = provider_props(locale);
        props["rtl"] = json!("false");
        props["messageItems"] = json!([]);
        props["messages"] = json!([]);
        let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen_with_props("i18n/I18nProvider", props), window, cx)
                    .unwrap()
            })
        });
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds(selector).is_some(),
            "{locale} must use ICU script direction"
        );
    }
}

#[gpui::test]
fn trans_and_localized_text_use_the_i18n_provider_contract(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in ["i18n/Trans", "i18n/LocalizedText"] {
        let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen(kind, "en-US"), window, cx).unwrap()
            })
        });
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds("i18n-message-0-Welcome Ada").is_some(),
            "{kind}"
        );
    }
}

#[gpui::test]
fn provider_select_commits_exact_locale_event_and_rolls_back_invalid_catalogue(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let mut props = provider_props("en-US");
    props["rtl"] = json!("false");
    props["options"] = json!([
        {"value":"en-US","label":"English"},
        {"value":"de-DE","label":"Deutsch"},
        {"value":"hi-IN","label":"हिन्दी"},
        {"value":"fr-FR","label":"Français"}
    ]);
    props["catalogs"] = json!("{\"en-US\":{\"welcome\":\"Welcome {name}\",\"files\":\"{count} files in {folder}\",\"saved\":\"Last saved {date}\"},\"de-DE\":{\"welcome\":\"Willkommen {name}\",\"files\":\"{count} Dateien in {folder}\",\"saved\":\"Zuletzt gespeichert {date}\"},\"hi-IN\":{\"welcome\":\"Namaste {name}\",\"files\":\"{count} files in {folder}\",\"saved\":\"Last saved {date}\"}}");
    props["value"] = json!(-2.5);
    props["decimals"] = json!("0");
    props["date"] = json!("2026-01-01T00:30:00Z");
    props["timeZone"] = json!("America/Los_Angeles");
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen_with_props("i18n/I18nProvider", props), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();

    let select = vcx.debug_bounds("field-root").expect("locale select");
    vcx.simulate_click(select.center(), Modifiers::none());
    vcx.run_until_parked();
    let hindi = vcx
        .debug_bounds("option-row-option-2")
        .expect("outside-seven locale option");
    vcx.simulate_click(hindi.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("locale-resolved-hi-IN-ltr").is_some());
    assert!(vcx
        .debug_bounds("locale-display-hi-IN-−3-31/12/25")
        .is_some());
    assert!(vcx.debug_bounds("i18n-message-0-Namaste Ada").is_some());
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("locale event");
        assert_eq!(event.event, "ely:change");
        assert_eq!(
            event.value,
            json!({
                "locale":"hi-IN", "direction":"ltr", "messages":[
                    "Namaste Ada", "1,204 files in Docs", "Last saved 1/9/26"
                ]
            })
        );
    });

    let select = vcx.debug_bounds("field-root").expect("locale select");
    vcx.simulate_click(select.center(), Modifiers::none());
    vcx.run_until_parked();
    let french = vcx
        .debug_bounds("option-row-option-3")
        .expect("invalid catalog option");
    vcx.simulate_click(french.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("locale-resolved-hi-IN-ltr").is_some());
    assert!(vcx.debug_bounds("i18n-provider-error").is_some());
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), 1));

    let select = vcx.debug_bounds("field-root").expect("locale select");
    vcx.simulate_click(select.center(), Modifiers::none());
    vcx.run_until_parked();
    let english = vcx
        .debug_bounds("option-row-option-0")
        .expect("English option");
    vcx.simulate_click(english.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("locale-resolved-en-US-ltr").is_some());
    assert!(vcx.debug_bounds("i18n-provider-error").is_none());
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), 2));
}

#[gpui::test]
fn provider_rejects_invalid_top_level_formatting_and_disables_its_select(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (field, invalid) in [
        ("decimals", json!("21")),
        ("date", json!("not-a-date")),
        ("timeZone", json!("Not/AZone")),
    ] {
        let mut props = provider_props("en-US");
        props[field] = invalid;
        let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen_with_props("i18n/I18nProvider", props), window, cx)
                    .unwrap()
            })
        });
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("i18n-provider-error").is_some(), "{field}");
        assert!(
            vcx.debug_bounds("i18n-message-0-Welcome Ada").is_none(),
            "{field}"
        );
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    }

    let mut props = provider_props("en-US");
    props["disabled"] = json!(true);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen_with_props("i18n/I18nProvider", props), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
    let select = vcx
        .debug_bounds("field-root")
        .expect("disabled locale select");
    vcx.simulate_click(select.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("option-list").is_none());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
