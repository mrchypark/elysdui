//! Exhaustive schema-edge checks for the 34 native catalogue contracts.
use ely_gpui_component::init_for_tests;
use elysdui_gpui::{
    catalogue::{CatalogueRegistry, CatalogueView},
    dashboard::Screen,
};
use gpui::{AppContext, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, px, size};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NativeContract {
    name: String,
    properties: BTreeMap<String, Value>,
}

#[derive(Deserialize)]
struct NativeCase {
    root: NativeCaseRoot,
}

#[derive(Deserialize)]
struct NativeCaseRoot {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    props: BTreeMap<String, Value>,
}

fn contracts() -> Vec<NativeContract> {
    serde_json::from_str(include_str!("../src/native_contracts.json")).unwrap()
}

fn baselines() -> BTreeMap<String, BTreeMap<String, Value>> {
    let cases: Vec<NativeCase> =
        serde_json::from_str(include_str!("../examples/ios_validation/native_cases.json")).unwrap();
    cases
        .into_iter()
        .map(|case| (case.root.kind, case.root.props))
        .collect()
}

fn screen(kind: &str, props: &BTreeMap<String, Value>) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "native-edge",
        "root": {"id": "fixture", "type": kind, "props": props}
    }))
    .unwrap()
}

fn valid(kind: &str, props: &BTreeMap<String, Value>) -> bool {
    CatalogueRegistry::global()
        .validate_node(&screen(kind, props).root)
        .is_ok()
}

fn replace_path(props: &mut BTreeMap<String, Value>, path: &[String], value: Value) {
    let mut value_root = serde_json::to_value(&*props).unwrap();
    fn apply(current: &mut Value, path: &[String], value: Value) {
        let Some((head, rest)) = path.split_first() else {
            *current = value;
            return;
        };
        if let Some(index) = head.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            let index: usize = index.parse().unwrap();
            apply(&mut current.as_array_mut().unwrap()[index], rest, value);
        } else {
            let object = current.as_object_mut().unwrap();
            if rest.is_empty() {
                if value.is_null() {
                    object.remove(head);
                } else {
                    object.insert(head.clone(), value);
                }
            } else {
                apply(object.get_mut(head).unwrap(), rest, value);
            }
        }
    }
    apply(&mut value_root, path, value);
    *props = serde_json::from_value(value_root).unwrap();
}

fn mutate(base: &BTreeMap<String, Value>, path: &[String], value: Value) -> BTreeMap<String, Value> {
    let mut props = base.clone();
    replace_path(&mut props, path, value);
    props
}

fn path_value<'a>(base: &'a BTreeMap<String, Value>, path: &[String]) -> Option<&'a Value> {
    let mut current = base.get(&path[0])?;
    for part in path.iter().skip(1) {
        current = if let Some(index) = part.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            current.as_array()?.get(index.parse::<usize>().ok()?)
        } else {
            current.as_object()?.get(part)
        }?;
    }
    Some(current)
}

fn schema_at<'a>(schema: &'a Value, path: &[String]) -> Option<&'a Value> {
    let mut current = schema;
    for part in path.iter().skip(1) {
        current = if part.starts_with('[') {
            current.get("items")?
        } else {
            current.get("properties")?.get(part)?
        };
    }
    Some(current)
}

fn invalid_type_value(schema: &Value) -> Value {
    match schema.get("type").and_then(Value::as_str) {
        Some("string") => json!(7),
        Some("number") | Some("integer") => json!("not-a-number"),
        Some("boolean") => json!("not-a-boolean"),
        Some("array") => json!({}),
        Some("object") => json!([]),
        _ => json!(null),
    }
}

fn collect_invalid_paths(
    schema: &Value,
    path: Vec<String>,
    depth: usize,
    out: &mut Vec<Vec<String>>,
) {
    out.push(path.clone());
    if depth >= 4 {
        return;
    }
    let Some(kind) = schema.get("type").and_then(Value::as_str) else {
        return;
    };
    if matches!(kind, "array" | "object") {
        if let Some(item_schema) = schema.get("items").or_else(|| schema.get("properties")) {
            if kind == "array" {
                let mut child = path.clone();
                child.push("[0]".into());
                collect_invalid_paths(item_schema, child, depth + 1, out);
            } else {
                for (name, child_schema) in item_schema.as_object().unwrap() {
                    let mut child = path.clone();
                    child.push(name.clone());
                    collect_invalid_paths(child_schema, child, depth + 1, out);
                }
            }
        }
    }
}

fn collect_rejects(
    contract: &NativeContract,
    baseline: &BTreeMap<String, Value>,
    out: &mut Vec<(String, BTreeMap<String, Value>)>,
) {
    for (name, schema) in &contract.properties {
        let mut paths = Vec::new();
        collect_invalid_paths(schema, vec![name.clone()], 0, &mut paths);
        for path in &paths {
            if path_value(baseline, path).is_none() {
                continue;
            }
            let nested_schema = schema_at(schema, path).unwrap();
            out.push((format!("wrong type {path:?}"), mutate(baseline, path, invalid_type_value(nested_schema))));
        }
        let value_type = schema.get("type").and_then(Value::as_str);
        if let Some(enum_values) = schema.get("enum").and_then(Value::as_array) {
            out.push((format!("invalid enum {name}"), mutate(baseline, std::slice::from_ref(name), json!("__not_in_enum__"))));
            let _ = enum_values;
        }
        match value_type {
            Some("integer") => {
                if let Some(min) = schema.get("min").and_then(Value::as_i64) {
                    out.push((format!("below min {name}"), mutate(baseline, std::slice::from_ref(name), json!(min - 1))));
                }
                if let Some(max) = schema.get("max").and_then(Value::as_i64) {
                    out.push((format!("above max {name}"), mutate(baseline, std::slice::from_ref(name), json!(max + 1))));
                }
            }
            Some("number") => {
                if let Some(min) = schema.get("min").and_then(Value::as_f64) {
                    out.push((format!("below min {name}"), mutate(baseline, std::slice::from_ref(name), json!(min - 0.01))));
                }
                if let Some(max) = schema.get("max").and_then(Value::as_f64) {
                    out.push((format!("above max {name}"), mutate(baseline, std::slice::from_ref(name), json!(max + 0.01))));
                }
            }
            Some("array") => {
                if let Some(max) = schema.get("maxItems").and_then(Value::as_u64) {
                    let item = baseline.get(name).and_then(Value::as_array).and_then(|v| v.first()).cloned().unwrap_or(Value::Null);
                    let too_many = vec![item; (max + 1) as usize];
                    out.push((format!("too many {name}"), mutate(baseline, std::slice::from_ref(name), Value::Array(too_many))));
                }
                if schema.get("required").and_then(Value::as_bool) == Some(true) {
                    out.push((format!("missing required {name}"), mutate(baseline, std::slice::from_ref(name), Value::Null)));
                }
                let Some(items) = schema.get("items") else { continue };
                if items.get("type").and_then(Value::as_str) == Some("object") {
                    if let Some(required) = items.get("properties").and_then(Value::as_object) {
                        if let Some(item) = baseline.get(name).and_then(Value::as_array).and_then(|v| v.first()) {
                            for (field, child) in required {
                                if child.get("required").and_then(Value::as_bool) == Some(true) {
                                    if item.get(field).is_some() {
                                        let path = vec![format!("{name}"), "[0]".into(), field.clone()];
                                        out.push((format!("missing nested {path:?}"), mutate(baseline, &path, Value::Null)));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Some("object") => {
                if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
                    for (field, child) in properties {
                        if child.get("required").and_then(Value::as_bool) == Some(true) {
                            out.push((format!("missing field {name}.{field}"), mutate(baseline, &[name.clone(), field.clone()], Value::Null)));
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

#[test]
fn native_contract_fixtures_cover_all_contracts_and_validate() {
    let contracts = contracts();
    let baselines = baselines();
    assert_eq!(contracts.len(), 34);
    assert_eq!(baselines.len(), contracts.len());
    for contract in &contracts {
        let props = baselines
            .get(&contract.name)
            .unwrap_or_else(|| panic!("missing fixture for {}", contract.name));
        assert!(valid(&contract.name, props), "{} must accept its baseline", contract.name);
    }
}

#[test]
fn native_contract_schema_boundaries_reject_invalid_values() {
    let contracts = contracts();
    let baselines = baselines();
    let mut rejected = 0;
    for contract in &contracts {
        let baseline = baselines.get(&contract.name).unwrap();
        let mut cases = Vec::new();
        collect_rejects(contract, baseline, &mut cases);
        for (label, props) in cases {
            assert!(
                !valid(&contract.name, &props),
                "{} must reject {}",
                contract.name,
                label
            );
            rejected += 1;
        }
    }
    assert!(rejected > 100, "schema matrix must cover meaningful boundaries");
}

#[test]
fn native_contract_custom_relations_reject_inconsistent_values() {
    let cases: Vec<(&str, Value, &str)> = vec![
        ("navigation/BottomNavBar", json!({"items":[{"label":"A","value":"a"},{"label":"B","value":"b"}],"value":"missing"}), "selection outside items"),
        ("navigation/BottomNavBar", json!({"items":[{"label":"A","value":"a"},{"label":"B","value":"a"}]}), "duplicate item values"),
        ("navigation/BottomNavBar", json!({"items":[{"label":"A","value":""}]}), "empty item value"),
        ("interaction/RovingFocus", json!({"items":[{"label":"A","value":"a"},{"label":"B","value":"a"}]}), "duplicate focus values"),
        ("interaction/RovingFocus", json!({"items":[{"label":"A","value":""}]}), "empty focus value"),
        ("interaction/TouchMenu", json!({"label":"Open","items":[{"label":"A","value":"a"},{"label":"B","value":"a"}]}), "duplicate item values"),
        ("settings/FeatureFlags", json!({"items":[{"key":"flag","name":"Flag"},{"key":"flag","name":"Duplicate"}]}), "duplicate flag keys"),
        ("settings/FeatureFlags", json!({"items":[{"key":"","name":"Missing key"}]}), "empty flag key"),
        ("media/TranscriptView", json!({"turns":[{"label":"Me","role":"me","words":[{"text":"x","startMs":10,"endMs":9}]}]}), "reversed word interval"),
        ("media/TranscriptView", json!({"turns":[{"label":"Me","role":"me","words":[{"text":"x","startMs":10,"endMs":9,"extra":true}]}]}), "unknown word field"),
        ("media/TranscriptView", json!({"turns":[{"label":"Me","role":"system","words":[]}]}), "unknown role"),
        ("kit/DatePickerState", json!({"value":"2026-02-29"}), "invalid leap date"),
        ("kit/DatePickerState", json!({"value":"2026-12-16T00:00:00"}), "date with time"),
        ("dashboard/HealthCheck", json!({"label":"API","state":"passing","ranAt":"not-a-timestamp","now":""}), "invalid timestamp"),
        ("dashboard/HealthCheck", json!({"label":"API","state":"passing","durationMs":-1}), "negative duration"),
        ("finance/DomLadder", json!({"tick":0,"last":1,"bids":[],"asks":[]}), "zero tick"),
        ("finance/DomLadder", json!({"tick":0.25,"last":1,"bids":[{"price":1,"size":10}],"asks":[],"extra":true}), "unknown ladder field"),
        ("finance/PointFigureChart", json!({"candles":[{"open":3,"close":4,"low":2,"high":1}],"size":1,"reversal":1}), "candle range"),
        ("finance/PointFigureChart", json!({"candles":[],"size":0.001,"reversal":1}), "size below minimum"),
        ("finance/PointFigureChart", json!({"candles":[],"size":1,"reversal":0}), "reversal below minimum"),
        ("charts/SurfaceChart", json!({"grid":[[1]]}), "surface fewer than two rows"),
        ("charts/SurfaceChart", json!({"grid":[[1,2],[3]]}), "ragged surface grid"),
        ("charts/SurfaceChart", json!({"grid":[[1,2]]}), "surface fewer than two columns"),
        ("charts/ParallelSetsChart", json!({"dimensions":["a"],"ribbons":[]}), "parallel sets fewer than two dimensions"),
        ("charts/ParallelSetsChart", json!({"dimensions":["a","b"],"ribbons":[{"path":["a"],"count":1}]}), "ribbon dimension mismatch"),
        ("canvas/ToolLayer", json!({"shapes":[{"key":"x","name":"One","kind":"rect","x":0,"y":0,"width":1,"height":1},{"key":"x","name":"Two","kind":"rect","x":0,"y":0,"width":1,"height":1}]}), "duplicate shape keys"),
        ("canvas/ToolLayer", json!({"shapes":[{"key":"","name":"One","kind":"rect","x":0,"y":0,"width":1,"height":1}]}), "empty shape key"),
        ("canvas/ToolLayer", json!({"shapes":[{"key":"x","name":"One","kind":"circle","x":0,"y":0,"width":1,"height":1}]}), "unknown shape kind"),
    ];
    for (kind, props, label) in cases {
        let props: BTreeMap<String, Value> = serde_json::from_value(props).unwrap();
        assert!(!valid(kind, &props), "{kind} must reject {label}");
    }
}

#[gpui::test]
fn native_contract_accepted_boundaries_render_without_errors(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);
    let contracts = contracts();
    let baselines = baselines();
    let mut accepted = 0;
    for contract in &contracts {
        let baseline = baselines.get(&contract.name).unwrap();
        for (name, schema) in &contract.properties {
            let path = std::slice::from_ref(name);
            let mut candidates = Vec::new();
            let kind = schema.get("type").and_then(Value::as_str).unwrap_or("");
            match kind {
                "boolean" => {
                    candidates.push((format!("{name}=false"), mutate(baseline, path, json!(false))));
                    candidates.push((format!("{name}=true"), mutate(baseline, path, json!(true))));
                }
                "string" => {
                    candidates.push((format!("{name}=empty"), mutate(baseline, path, json!(""))));
                    candidates.push((format!("{name}=unicode"), mutate(baseline, path, json!("가나다 😀"))));
                }
                "integer" | "number" => {
                    if let Some(min) = schema.get("min") {
                        candidates.push((format!("{name}=min"), mutate(baseline, path, min.clone())));
                    }
                    if let Some(max) = schema.get("max") {
                        candidates.push((format!("{name}=max"), mutate(baseline, path, max.clone())));
                    }
                }
                "array" => {
                    let empty = mutate(baseline, path, json!([]));
                    candidates.push((format!("{name}=empty"), empty.clone()));
                    for other in contract.properties.keys() {
                        if other == name {
                            continue;
                        }
                        let mut without = empty.clone();
                        without.remove(other);
                        candidates.push((format!("{name}=empty,without-{other}"), without));
                    }
                    if let Some(values) = baseline.get(name).and_then(Value::as_array).filter(|v| v.len() > 1) {
                        let mut reversed = values.clone();
                        reversed.reverse();
                        candidates.push((format!("{name}=reversed"), mutate(baseline, path, Value::Array(reversed))));
                    }
                    if let (Some(max), Some(first)) = (
                        schema.get("maxItems").and_then(Value::as_u64),
                        baseline.get(name).and_then(Value::as_array).and_then(|v| v.first()),
                    ) {
                        if max <= 512 {
                            candidates.push((
                                format!("{name}=maxItems"),
                                mutate(baseline, path, Value::Array(vec![first.clone(); max as usize])),
                            ));
                        }
                    }
                }
                _ => {}
            }
            if let Some(enum_values) = schema.get("enum").and_then(Value::as_array) {
                for value in enum_values {
                    candidates.push((format!("{name}={value}"), mutate(baseline, path, value.clone())));
                }
            }
            for (label, props) in candidates {
                if !valid(&contract.name, &props) {
                    continue;
                }
                accepted += 1;
                let screen = screen(&contract.name, &props);
                let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
                vcx.simulate_resize(size(gpui::px(390.), gpui::px(844.)));
                vcx.update(|window, cx| {
                    view.update(cx, |view, cx| {
                        view.load_screen(screen, window, cx)
                            .unwrap_or_else(|error| panic!("{} {label}: {error}", contract.name))
                    })
                });
                vcx.run_until_parked();
                vcx.read_entity(&view, |view, _| {
                    assert_eq!(view.last_error(), None, "{} {label}", contract.name);
                });
            }
        }
    }
    assert!(accepted > 100, "accepted matrix must cover meaningful boundaries");
}

#[gpui::test]
fn native_data_lists_do_not_seed_selection_values(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);
    let cases = [
        ("charts/AdvancedChart", json!({"items": [{"label": "A", "value": 2}], "selectedX": 1})),
        ("charts/DifferenceChart", json!({"items": [{"label": "A", "value": 2, "baseline": 1}]})),
        ("charts/HorizonChart", json!({"items": [{"label": "A", "value": 2}]})),
        ("charts/RadialLineChart", json!({"items": [{"label": "A", "value": 2}]})),
        ("interaction/RovingFocus", json!({"items": [{"label": "A", "value": "a"}]})),
        ("interaction/TouchMenu", json!({"label": "Actions", "items": [{"label": "Open", "value": "open"}]})),
    ];
    for (kind, props) in cases {
        let props: BTreeMap<String, Value> = serde_json::from_value(props).unwrap();
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen(kind, &props), window, cx).unwrap()
            })
        });
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert!(view.value("fixture").is_none(), "{kind} must not seed a control value");
        });
    }
    let nav = baselines().remove("navigation/BottomNavBar").unwrap();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen("navigation/BottomNavBar", &nav), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("fixture"), Some(&json!("home")));
    });
}

#[gpui::test]
fn native_tool_layer_delete_and_text_callbacks(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);
    let props: BTreeMap<String, Value> = serde_json::from_value(json!({
        "tool": "select",
        "zoom": 1,
        "shapes": [{
            "key": "rect-1", "name": "Rectangle", "kind": "rect",
            "x": 45, "y": 45, "width": 110, "height": 68
        }]
    }))
    .unwrap();

    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen("canvas/ToolLayer", &props), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    let bounds = vcx.debug_bounds("native-tool-layer").expect("tool layer bounds");
    let center = gpui::point(bounds.left() + px(100.), bounds.top() + px(80.));
    vcx.simulate_click(center, Modifiers::none());
    vcx.run_until_parked();
    vcx.simulate_keystrokes("delete");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("delete event");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value, json!({"action": "delete", "keys": ["rect-1"]}));
    });

    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen("canvas/ToolLayer", &props), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    let bounds = vcx.debug_bounds("native-tool-layer").expect("tool layer bounds");
    let center = gpui::point(bounds.left() + px(100.), bounds.top() + px(80.));
    vcx.simulate_click(center, Modifiers::none());
    vcx.run_until_parked();
    vcx.simulate_mouse_move(center, None, Modifiers::none());
    vcx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: center,
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    vcx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: center,
        modifiers: Modifiers::none(),
        click_count: 2,
    });
    for _ in 0..3 {
        vcx.run_until_parked();
        vcx.update(|window, _| window.refresh());
    }
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("new");
    vcx.simulate_keystrokes("enter");
    let os = vcx.update(|_, cx| cx.platform_info().os);
    vcx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse_with_os("enter", os).unwrap(),
    });
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("text callback");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["action"], json!("text"));
        assert_eq!(event.value["key"], json!("rect-1"));
        assert_eq!(event.value["text"], json!("new"));
    });
}

#[gpui::test]
fn native_tool_layer_pointer_tools_emit_select_draw_move_resize_and_link(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);

    fn load_tool_layer<'a>(
        cx: &'a mut TestAppContext,
        props: Value,
    ) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
        let props: BTreeMap<String, Value> = serde_json::from_value(props).expect("tool props");
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen("canvas/ToolLayer", &props), window, cx)
                    .expect("tool layer screen")
            })
        });
        vcx.run_until_parked();
        (view, vcx)
    }

    fn drag(
        vcx: &mut gpui::VisualTestContext,
        from: gpui::Point<gpui::Pixels>,
        to: gpui::Point<gpui::Pixels>,
    ) {
        vcx.simulate_mouse_move(from, None, Modifiers::none());
        vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        for step in 1..=4 {
            let t = step as f32 / 4.0;
            let at = gpui::point(
                px(f32::from(from.x) + (f32::from(to.x) - f32::from(from.x)) * t),
                px(f32::from(from.y) + (f32::from(to.y) - f32::from(from.y)) * t),
            );
            vcx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
        }
        vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        vcx.run_until_parked();
    }

    fn point_in(
        bounds: gpui::Bounds<gpui::Pixels>,
        x: f32,
        y: f32,
    ) -> gpui::Point<gpui::Pixels> {
        gpui::point(bounds.left() + px(x), bounds.top() + px(y))
    }

    let rect_shape = json!({
        "key": "rect-1", "name": "Rectangle", "kind": "rect",
        "x": 45, "y": 45, "width": 110, "height": 68
    });
    let (view, vcx) = load_tool_layer(
        cx,
        json!({"tool": "select", "zoom": 1, "shapes": [rect_shape]}),
    );
    let bounds = vcx
        .debug_bounds("native-tool-layer")
        .expect("tool layer bounds");
    vcx.simulate_click(point_in(bounds, 100., 80.), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("select event");
        assert_eq!(event.component_type, "canvas/ToolLayer");
        assert_eq!(event.event, "change");
        assert_eq!(event.value, json!(["rect-1"]));
    });

    drag(vcx, point_in(bounds, 100., 80.), point_in(bounds, 170., 125.));
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("move event");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["action"], "move");
        assert_eq!(event.value["keys"], json!(["rect-1"]));
    });

    drag(vcx, point_in(bounds, 155., 113.), point_in(bounds, 180., 133.));
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("resize event");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["action"], "resize");
        assert_eq!(event.value["key"], "rect-1");
    });

    for (kind, name) in [("rect", "rect"), ("ellipse", "ellipse")] {
        let (view, vcx) = load_tool_layer(
            cx,
            json!({"tool": kind, "zoom": 1, "shapes": [rect_shape]}),
        );
        let bounds = vcx
            .debug_bounds("native-tool-layer")
            .expect("tool layer bounds");
        drag(
            vcx,
            point_in(bounds, 210., 52.),
            point_in(bounds, 270., 108.),
        );
        vcx.read_entity(&view, |view, _| {
            let event = view.events().last().expect("draw event");
            assert_eq!(event.event, "ely:action");
            assert_eq!(event.value["action"], "draw");
            assert_eq!(event.value["shape"], name);
        });
    }

    let (view, vcx) = load_tool_layer(
        cx,
        json!({
            "tool": "connector", "zoom": 1,
            "shapes": [
                {"key": "a", "name": "First", "kind": "rect", "x": 40, "y": 40, "width": 80, "height": 60},
                {"key": "b", "name": "Second", "kind": "rect", "x": 220, "y": 120, "width": 80, "height": 60}
            ]
        }),
    );
    let bounds = vcx
        .debug_bounds("native-tool-layer")
        .expect("tool layer bounds");
    drag(
        vcx,
        point_in(bounds, 80., 70.),
        point_in(bounds, 260., 150.),
    );
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("link event");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["action"], "link");
        assert_eq!(event.value["from"], "a");
        assert_eq!(event.value["to"], "b");
    });
}
