#![cfg(feature = "diagnostics")]

use std::{collections::BTreeMap, io::Read};
use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Fixture { name: String, props: BTreeMap<String, Value> }

#[gpui::test]
#[ignore = "Run with SDUI_DISPATCH_REPORT to audit specific versus generic family rendering"]
fn catalogue_dispatch_audit_records_every_fixture(cx: &mut TestAppContext) {
    let report = std::env::var("SDUI_DISPATCH_REPORT").expect("dispatch evidence output path");
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../../gohtmx/testdata/catalogue_fixtures.json.gz")[..])
        .read_to_end(&mut raw).unwrap();
    let fixtures: Vec<Fixture> = serde_json::from_slice(&raw).unwrap();
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
    let mut records = Vec::new();
    for (index, fixture) in fixtures.iter().enumerate() {
        let source: Screen = serde_json::from_value(json!({"version":"1","id":"dispatch-audit",
            "root":{"id":"root","type":"basic/stack","children":[{
                "id":"widget","type":fixture.name,"props":fixture.props
            }]}
        })).unwrap();
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap()));
        vcx.run_until_parked();
        let generic = vcx.read_entity(&view, |view, _| view.used_family_renderer());
        records.push(json!({"fixtureIndex":index,"contract":fixture.name,
            "genericFamilyRenderer":generic,"hidden":fixture.props.get("hidden").and_then(Value::as_bool).unwrap_or(false)}));
    }
    assert_eq!(records.len(), fixtures.len());
    let generic: Vec<_> = records.iter().filter(|r| r["genericFamilyRenderer"] == true).collect();
    std::fs::write(report, serde_json::to_vec_pretty(&records).unwrap()).unwrap();
    assert!(generic.is_empty(), "Missing dedicated mappings: {generic:?}");
}
