#![cfg(feature = "diagnostics")]

use std::{cell::RefCell, collections::BTreeMap, io::Read, rc::Rc};

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Pixels, Render, TestAppContext,
    Window, Styled, px, size,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Fixture {
    name: String,
    props: BTreeMap<String, Value>,
}

struct SweepHost(Entity<CatalogueView>);

impl Render for SweepHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div().size_full().child(self.0.clone())
    }
}

#[gpui::test]
#[ignore = "Run with SDUI_LAYOUT_REPORT for a phone-width overflow sweep"]
fn catalogue_phone_width_layout_sweep(cx: &mut TestAppContext) {
    let report = std::env::var("SDUI_LAYOUT_REPORT").expect("layout evidence output path");
    let width = std::env::var("SDUI_LAYOUT_WIDTH")
        .ok()
        .and_then(|raw| raw.parse::<f32>().ok())
        .unwrap_or(390.0);
    let rem = std::env::var("SDUI_LAYOUT_REM")
        .ok()
        .and_then(|raw| raw.parse::<f32>().ok())
        .unwrap_or(16.0);
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(
        &include_bytes!("../../gohtmx/testdata/catalogue_fixtures.json.gz")[..],
    )
    .read_to_end(&mut raw)
    .unwrap();
    let fixtures: Vec<Fixture> = serde_json::from_slice(&raw).unwrap();
    cx.update(init_for_tests);

    let observed = Rc::new(RefCell::new(BTreeMap::<String, Bounds<Pixels>>::new()));
    let sink = observed.clone();
    let view = cx.update(|cx| {
        cx.new(|_| {
            CatalogueView::new().on_layout(move |id, bounds| {
                sink.borrow_mut().insert(id.to_owned(), bounds);
                false
            })
        })
    });
    let (_, vcx) = cx.add_window_view({
        let view = view.clone();
        move |_, _| SweepHost(view)
    });
    vcx.simulate_resize(size(px(width), px(844.)));
    vcx.update(|window, _| window.set_rem_size(px(rem)));

    let mut records = Vec::new();
    for (index, fixture) in fixtures.iter().enumerate() {
        observed.borrow_mut().clear();
        let source: Screen = serde_json::from_value(json!({
            "version": "1", "id": "layout-sweep",
            "root": {"id": "root", "type": "basic/stack", "children": [{
                "id": "widget", "type": fixture.name, "props": fixture.props
            }]}
        }))
        .unwrap();
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
        });
        vcx.run_until_parked();
        let bounds = observed.borrow().clone();
        let mut violations = Vec::new();
        for (id, bounds) in &bounds {
            if id == "root" {
                continue;
            }
            let left = f32::from(bounds.origin.x);
            let right = f32::from(bounds.origin.x + bounds.size.width);
            let node_width = f32::from(bounds.size.width);
            if right > width + 0.5 || left < -0.5 || node_width <= 0.0 {
                violations.push(json!({
                    "id": id, "left": left, "right": right, "width": node_width
                }));
            }
        }
        if !violations.is_empty() {
            records.push(json!({
                "fixtureIndex": index,
                "contract": fixture.name,
                "violations": violations
            }));
        }
    }
    std::fs::write(report, serde_json::to_vec_pretty(&serde_json::json!({
        "width": width, "rem": rem, "fixtures": fixtures.len(), "violations": records
    })).unwrap())
    .unwrap();
    println!("fixtures={} violations={}", fixtures.len(), records.len());
}
