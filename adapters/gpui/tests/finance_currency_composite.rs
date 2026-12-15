use std::{collections::BTreeMap, fs, io::Read, path::PathBuf};

use ely_gpui_component::{init_for_tests, theme::{ActiveTheme, Theme}};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use flate2::read::GzDecoder;
use gpui::{AppContext, Modifiers, TestAppContext, TextRun, px, size};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Fixture {
    name: String,
    props: BTreeMap<String, Value>,
}

fn composite_fixtures() -> Vec<Fixture> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("gohtmx")
        .join("testdata")
        .join("catalogue_fixtures.json.gz");
    let compressed = fs::read(path).expect("read catalogue fixtures");
    let mut raw = Vec::new();
    GzDecoder::new(&compressed[..])
        .read_to_end(&mut raw)
        .expect("decompress catalogue fixtures");
    serde_json::from_slice::<Vec<Fixture>>(&raw)
        .expect("parse catalogue fixtures")
        .into_iter()
        .filter(|fixture| {
            matches!(
                fixture.name.as_str(),
                "finance/CurrencyConverter"
                    | "finance/CryptoWalletCard"
                    | "finance/TransactionList"
                    | "finance/Candle Countdown"
            )
        })
        .collect()
}

fn screen(name: &str, props: BTreeMap<String, Value>) -> Screen {
    let props: serde_json::Map<String, Value> = props.into_iter().collect();
    serde_json::from_value(json!({
        "version":"1", "id":"currency-composite",
        "root":{"id":"converter", "type":name, "props": props}
    }))
    .expect("valid composite screen")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, screen: Screen) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn a11y(vcx: &mut gpui::VisualTestContext) -> String {
    vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())
}

#[gpui::test]
fn all_currency_composite_aliases_render_the_shared_caller_content(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let fixtures = composite_fixtures();
    assert_eq!(fixtures.len(), 4, "all composite aliases retain fixtures");
    for fixture in fixtures {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));
        load(&view, vcx, screen(&fixture.name, fixture.props));
        assert!(vcx.debug_bounds("currency-converter-result").is_some());
        assert!(vcx.debug_bounds("currency-composite-converted").is_none());
        assert!(vcx.debug_bounds("currency-composite-wallet").is_some());
        assert!(vcx.debug_bounds("currency-composite-transfers").is_some());
        for selector in [
            "currency-transfer-label-0",
            "currency-transfer-value-0",
            "currency-transfer-state-0",
            "currency-transfer-label-4",
            "currency-transfer-value-4",
            "currency-transfer-state-4",
        ] {
            assert!(vcx.debug_bounds(selector).is_some(), "{} renders {selector}", fixture.name);
        }
    }
}

#[gpui::test]
fn composite_omits_absent_sections_and_keeps_zero_and_empty_caller_values(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    let mut bare = BTreeMap::new();
    bare.insert("value".into(), json!(0));
    bare.insert("from".into(), json!("USD"));
    bare.insert("to".into(), json!("EUR"));
    bare.insert(
        "currencies".into(),
        json!([
            {"value":"USD", "label":"US dollar", "rate":1},
            {"value":"EUR", "label":"Euro", "rate":1.09}
        ]),
    );
    load(&view, vcx, screen("finance/CurrencyConverter", bare));
    assert!(
        vcx.debug_bounds("number-root").is_some(),
        "zero amount renders"
    );
    assert!(vcx.debug_bounds("currency-converter-result").is_some());
    assert!(vcx.debug_bounds("currency-composite-converted").is_none());
    assert!(vcx.debug_bounds("currency-composite-wallet").is_none());
    assert!(vcx.debug_bounds("currency-composite-transfers").is_none());

    let mut empty = BTreeMap::new();
    empty.insert("value".into(), json!(0));
    empty.insert("from".into(), json!("USD"));
    empty.insert("to".into(), json!("EUR"));
    empty.insert("currencies".into(), json!([]));
    empty.insert("converted".into(), json!(""));
    empty.insert(
        "wallet".into(),
        json!({"label":"", "value":"", "detail":""}),
    );
    empty.insert("transfers".into(), json!([]));
    load(&view, vcx, screen("finance/CryptoWalletCard", empty));
    assert!(vcx.debug_bounds("currency-converter-result").is_some());
    assert!(vcx.debug_bounds("currency-composite-converted").is_none());
    assert!(vcx.debug_bounds("currency-composite-wallet").is_some());
    assert!(vcx.debug_bounds("currency-composite-transfers").is_none());
    let to = vcx
        .debug_bounds("currency-to-slot")
        .expect("empty caller currency picker");
    vcx.simulate_click(to.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("option-row-option-0").is_none(),
        "explicit empty currencies do not fall back to ISO choices"
    );

    let mut supplied = BTreeMap::new();
    supplied.insert("value".into(), json!(0));
    supplied.insert("from".into(), json!("USD"));
    supplied.insert("to".into(), json!("EUR"));
    supplied.insert("converted".into(), json!("Caller-owned converted result"));
    load(&view, vcx, screen("finance/CurrencyConverter", supplied));
    assert!(vcx.debug_bounds("currency-converter-result").is_some());
    assert!(vcx.debug_bounds("currency-composite-converted").is_none());
}

#[gpui::test]
fn caller_currency_labels_options_rates_and_selection_reach_the_converter(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    let mut props = BTreeMap::new();
    props.insert("value".into(), json!(100));
    props.insert("from".into(), json!("JPY"));
    props.insert("to".into(), json!("USD"));
    props.insert(
        "currencies".into(),
        json!([
            {"value":"JPY", "label":"Caller yen", "rate":0.0062},
            {"value":"USD", "label":"Caller dollar", "rate":1},
            {"value":"CHF", "label":"Caller franc", "rate":1.11}
        ]),
    );
    load(&view, vcx, screen("finance/CurrencyConverter", props));
    let tree = a11y(vcx);
    assert!(tree.contains("Caller yen") && tree.contains("Caller dollar"));
    assert!(vcx.debug_bounds("currency-converter-result").is_some());

    let to = vcx
        .debug_bounds("currency-to-slot")
        .expect("caller currency picker");
    vcx.simulate_click(to.center(), Modifiers::none());
    vcx.run_until_parked();
    let tree = a11y(vcx);
    assert!(tree.contains("Caller franc"));
    assert!(
        !tree.contains("US dollar"),
        "no ISO fallback options are added"
    );
    let franc = vcx
        .debug_bounds("option-row-option-2")
        .expect("third caller currency option");
    vcx.simulate_click(franc.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let change = view
            .events()
            .iter()
            .find(|event| event.event == "change")
            .expect("caller currency selection emits one change");
        assert_eq!(
            change.value,
            json!({"amount":100.0,"from":"JPY","to":"CHF"})
        );
    });
}

#[gpui::test]
fn transfer_rows_stack_without_word_breaks_at_maximum_font_and_keep_normal_columns(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let font_family = cx.update(|cx| cx.theme().font_family.clone());
    let fixture = composite_fixtures()
        .into_iter()
        .find(|fixture| fixture.name == "finance/CurrencyConverter")
        .expect("primary currency fixture");

    for width in [402., 820.] {
        let (view, vcx) = cx.add_window_view(|window, _| {
            window.set_rem_size(px(16. * 53. / 17.));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(4_000.)));
        load(&view, vcx, screen(&fixture.name, fixture.props.clone()));
        let card_content = vcx
            .debug_bounds("currency-composite-transfers")
            .expect("transfer card content");
        let word_width = vcx.update(|window, _| window.text_system().shape_line(
            "withdrawal".into(),
            px(16. * 53. / 17.),
            &[TextRun {
                len: "withdrawal".len(),
                font: gpui::font(font_family.clone()),
                ..Default::default()
            }],
            None,
        ).width);
        for (label_selector, value_selector, state_selector) in [
            ("currency-transfer-label-0", "currency-transfer-value-0", "currency-transfer-state-0"),
            ("currency-transfer-label-1", "currency-transfer-value-1", "currency-transfer-state-1"),
            ("currency-transfer-label-2", "currency-transfer-value-2", "currency-transfer-state-2"),
            ("currency-transfer-label-3", "currency-transfer-value-3", "currency-transfer-state-3"),
            ("currency-transfer-label-4", "currency-transfer-value-4", "currency-transfer-state-4"),
        ] {
            let label = vcx.debug_bounds(label_selector).expect("label");
            let value = vcx.debug_bounds(value_selector).expect("value");
            let state = vcx.debug_bounds(state_selector).expect("state");
            for bounds in [label, value, state] {
                assert!(bounds.left() >= card_content.left() && bounds.right() <= card_content.right());
            }
            assert!(label.size.width >= word_width, "label fits the longest word at {width}px");
            assert!(label.bottom() <= value.top() && value.bottom() <= state.top(), "compact row stacks without overlap");
        }
    }
    for width in [390., 820.] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(width), px(4_000.)));
        load(&view, vcx, screen(&fixture.name, fixture.props.clone()));
        let label = vcx.debug_bounds("currency-transfer-label-0").unwrap();
        let value = vcx.debug_bounds("currency-transfer-value-0").unwrap();
        let state = vcx.debug_bounds("currency-transfer-state-0").unwrap();
        assert!(label.right() <= value.left() && value.right() <= state.left(), "normal row retains three columns at {width}px");
    }
}

#[gpui::test]
fn converter_change_event_remains_single_and_keeps_its_payload(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let fixture = composite_fixtures()
        .into_iter()
        .find(|fixture| fixture.name == "finance/CurrencyConverter")
        .expect("primary currency fixture");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    load(&view, vcx, screen(&fixture.name, fixture.props));
    let input = vcx
        .debug_bounds("number-root")
        .expect("converter amount input");
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("7");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let changes: Vec<_> = view
            .events()
            .iter()
            .filter(|event| event.event == "change")
            .collect();
        assert_eq!(
            changes.len(),
            1,
            "the converter emits one unchanged callback"
        );
        assert_eq!(changes[0].value["from"], "USD");
        assert_eq!(changes[0].value["to"], "EUR");
        assert_eq!(changes[0].value["amount"], 7.0);
    });
}
