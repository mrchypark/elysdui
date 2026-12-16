//! Generated cases check protocol acceptance and rendering, not visual or behavior parity.
use ely_gpui_component::{
    init_for_tests,
    theme::{Mode, Theme},
};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    cell::RefCell,
    fs::File,
    io::{BufRead, BufReader, Write},
    rc::Rc,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    stable_id: String,
    contract: String,
    actual_props: BTreeMap<String, Value>,
    expected_oracle_category: String,
    environment: Value,
}

fn font_scale(name: &str) -> f32 {
    let points = match name {
        "extra-small" => 14.,
        "small" => 15.,
        "medium" => 16.,
        "extra-large" => 19.,
        "extra-extra-large" => 21.,
        "extra-extra-extra-large" => 23.,
        "accessibility-medium" => 28.,
        "accessibility-large" => 33.,
        "accessibility-extra-large" => 40.,
        "accessibility-extra-extra-large" => 47.,
        "accessibility-extra-extra-extra-large" => 53.,
        _ => 17.,
    };
    points / 17.
}

#[gpui::test]
#[ignore = "Run with SDUI_RISK_CASES and SDUI_RISK_REPORT after generating the accepted risk plan"]
fn generated_property_cases_validate_protocol_and_render(cx: &mut TestAppContext) {
    let cases = std::env::var("SDUI_RISK_CASES").expect("generated JSONL case path");
    let report = std::env::var("SDUI_RISK_REPORT").expect("JSONL evidence output path");
    let mut output = File::create(report).expect("create evidence");
    let offset = std::env::var("SDUI_RISK_OFFSET").ok().map(|value| value.parse::<usize>().expect("nonnegative case offset")).unwrap_or(0);
    let limit = std::env::var("SDUI_RISK_LIMIT").ok().map(|value| value.parse::<usize>().expect("positive case limit")).unwrap_or(usize::MAX);
    assert!(limit > 0, "case limit must be positive");
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);
    let bounds = Rc::new(RefCell::new(None));
    let observed_bounds = bounds.clone();
    let (view, vcx) = cx.add_window_view(move |_, _| CatalogueView::new().on_layout(move |id, rect| {
        if id == "risk-widget" { *observed_bounds.borrow_mut() = Some(rect); }
        false
    }));
    let mut rendered = 0usize;
    let mut rejected = 0usize;
    let mut failures = 0usize;
    let mut processed = 0usize;
    let file = File::open(&cases).expect("open generated cases");
    let input: Box<dyn std::io::Read> = if cases.ends_with(".gz") {
        Box::new(flate2::read::GzDecoder::new(file))
    } else {
        Box::new(file)
    };
    for (case_index, line) in BufReader::new(input).lines().enumerate().skip(offset).take(limit) {
        processed += 1;
        let case: Case = serde_json::from_str(&line.expect("read case")).expect("decode case");
        let source: Screen = serde_json::from_value(json!({"version":"1","id":"risk-screen","root":{
            "id":"risk-root","type":"basic/stack","children":[{"id":"risk-widget","type":case.contract,"props":case.actual_props}]
        }})).expect("case screen");
        *bounds.borrow_mut() = None;
        let wide = case.environment["width"].as_str() == Some("wide");
        let viewport = if wide { size(px(1024.), px(768.)) } else { size(px(390.), px(844.)) };
        vcx.simulate_resize(viewport);
        let result = vcx.update(|window, cx| {
            assert_eq!(window.viewport_size(), viewport, "the requested test viewport must actually apply");
            window.set_rem_size(px(
                16. * font_scale(case.environment["font"].as_str().unwrap_or("large"))
            ));
            Theme::set_mode_now(
                if case.environment["appearance"].as_str() == Some("dark") {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                cx,
            );
            Theme::update(cx, |theme| {
                theme.touch_mode = true;
                theme.reduced_motion = case.environment["reduceMotion"].as_bool().unwrap_or(true);
            });
            view.update(cx, |view, cx| view.load_screen(source, window, cx))
        });
        let mut record = match result {
            Err(error) => {
                rejected += 1;
                let expected = case.expected_oracle_category == "reject";
                failures += usize::from(!expected);
                json!({"case":case.stable_id,"contract":case.contract,"protocol":if expected {"rejected_as_expected"} else {"unexpected_rejection"},"error":error.message,"visual":"not_applicable","behavior":"not_applicable"})
            }
            Ok(()) => {
                let expected = case.expected_oracle_category != "reject";
                failures += usize::from(!expected);
                vcx.run_until_parked();
                vcx.read_entity(&view, |view, _| {
                    assert!(
                        view.last_error().is_none(),
                        "{} {} renderer error: {:?}",
                        case.stable_id,
                        case.contract,
                        view.last_error()
                    )
                });
                rendered += 1;
                let mut behavior = "exact_result_required";
                if case.expected_oracle_category == "inert" {
                    let before = vcx.read_entity(&view, |view, _| (view.values().clone(), view.events().len()));
                    let rect = *bounds.borrow();
                    if let Some(rect) = rect {
                        for fraction in [0.15, 0.5, 0.85] {
                            let at = gpui::point(rect.left() + rect.size.width * fraction, rect.top() + rect.size.height * 0.5);
                            vcx.simulate_click(at, Modifiers::none());
                            vcx.run_until_parked();
                        }
                        vcx.simulate_keystrokes("a escape");
                        vcx.run_until_parked();
                    }
                    let after = vcx.read_entity(&view, |view, _| (view.values().clone(), view.events().len()));
                    if before == after {
                        behavior = "inert_for_sampled_taps_and_text";
                    } else {
                        behavior = "inert_check_failed";
                        failures += 1;
                    }
                }
                json!({"case":case.stable_id,"contract":case.contract,"protocol":if expected {"accepted_and_rendered"} else {"unexpected_acceptance"},"visual":"review_required","behavior":behavior,"oracleCategory":case.expected_oracle_category})
            }
        };
        record["caseIndex"] = json!(case_index);
        record["actualViewport"] = json!({"width":f32::from(viewport.width),"height":f32::from(viewport.height)});
        record["requestedEnvironment"] = case.environment;
        writeln!(output, "{record}").expect("write case evidence");
    }
    let full_corpus = offset == 0 && limit == usize::MAX;
    let corpus_mix_guard = if full_corpus {
        assert!(
            rendered > 0 && rejected > 0,
            "full matrix must contain valid and invalid protocol cases"
        );
        "full_requires_rendered_and_rejected"
    } else {
        assert!(processed > 0, "partial matrix batch must process at least one case");
        if limit != usize::MAX {
            assert_eq!(processed, limit, "partial matrix batch must process its exact requested limit");
        }
        "partial_requires_processed_and_exact_finite_limit"
    };
    eprintln!(
        "PROPERTY_MATRIX offset={offset} limit={limit} processed={processed} corpusMixGuard={corpus_mix_guard} rendered={rendered} rejected={rejected} failures={failures}; visual and behavior review are separate"
    );
    assert_eq!(failures, 0, "Inspect all protocol discrepancies in SDUI_RISK_REPORT");
}
