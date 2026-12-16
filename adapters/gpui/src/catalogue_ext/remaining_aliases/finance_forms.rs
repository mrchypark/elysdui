use super::*;

pub(super) fn render(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    if !matches!(
        kind,
        "finance/DrawingTools"
            | "finance/IndicatorOverlay"
            | "finance/MarketProfile"
            | "finance/Ticker"
            | "forms/CascadeSelect"
            | "forms/CurrencyInput"
            | "forms/FileInput"
            | "forms/Form"
            | "forms/Knob"
            | "forms/LanguageSelect"
            | "forms/RelativeDatePicker"
            | "forms/TextArea"
    ) {
        return None;
    }
    let disabled = prop_disabled(node);
    let readonly = prop_bool(node, "readonly");
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();
    let id = gpui::ElementId::from(eid.clone());

    let el: AnyElement = match kind {
        // ---------------- finance ----------------
        "finance/DrawingTools" => {
            let current = match view_state.value(&sk).and_then(Value::as_str) {
                Some("trend") | Some("line") => Some(FinanceTool::Trend),
                Some("level") => Some(FinanceTool::Level),
                Some("box") => Some(FinanceTool::Box),
                Some("fib") => Some(FinanceTool::Fib),
                _ => None,
            };
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let tb = DrawingToolbar::new((id.clone(), "dt"), current).on_change(move |t, _, cx| {
                let tag = match t {
                    None => "pointer",
                    Some(FinanceTool::Trend) => "trend",
                    Some(FinanceTool::Level) => "level",
                    Some(FinanceTool::Box) => "box",
                    Some(FinanceTool::Fib) => "fib",
                };
                emit_event(&v1, &sk1, &nt1, "change", json!(tag), cx);
            });
            let chart = LineChart::new((id, "lc"), ["1", "2", "3", "4"])
                .series(ChartSeries::new("Price", vec![90.0, 60.0, 70.0, 40.0]));
            v_stack().gap_2().child(tb).child(chart).into_any_element()
        }

        "finance/IndicatorOverlay" => {
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let sel = IndicatorSelector::new(
                (id.clone(), "ind"),
                vec![Overlay::Sma(20)],
                vec![Study::Rsi],
            )
            .on_change(move |overlays, studies, _, cx| {
                emit_event(
                    &v1,
                    &sk1,
                    &nt1,
                    "change",
                    json!({ "overlays": overlays.len(), "studies": studies.len() }),
                    cx,
                );
            });
            let sym = prop_str(node, "symbol").unwrap_or_else(|| "ACME".into());
            let chart = LineChart::new((id, "lc"), ["1", "2", "3", "4"])
                .series(ChartSeries::new(sym, vec![90.0, 60.0, 70.0, 40.0]));
            v_stack().gap_2().child(sel).child(chart).into_any_element()
        }

        "finance/MarketProfile" => {
            let items = extract_item_objects(node);
            let mut list = v_stack().gap_1p5();
            if items.is_empty() {
                list = list.child(Meter::new((id, "mp-0"), "100.0", 0.5));
            } else {
                for (ix, it) in items.iter().enumerate() {
                    let lbl = obj_str(it, &["label"]).unwrap_or_else(|| format!("{ix}"));
                    let w = obj_f64(it, "width").map(clamp_share).unwrap_or(0.5);
                    list = list.child(Meter::new(
                        SharedString::from(format!("{eid}-mp-{ix}")),
                        lbl,
                        w,
                    ));
                }
            }
            list.into_any_element()
        }

        "finance/Ticker" => {
            let mut tape = TickerTape::new(id);
            let items = extract_item_objects(node);
            if items.is_empty() {
                tape = tape.quote("ELY", 182.79, 0.0184);
            } else {
                for (ix, it) in items.iter().enumerate() {
                    let sym =
                        obj_str(it, &["label", "symbol"]).unwrap_or_else(|| format!("SYM{ix}"));
                    let price = obj_f64(it, "value")
                        .filter(|p| p.is_finite())
                        .unwrap_or(100.0);
                    let share = obj_f64(it, "change")
                        .map(|c| finite_or(c / 100.0, 0.0))
                        .unwrap_or(0.0);
                    tape = tape.quote(sym, price, share);
                }
            }
            tape.into_any_element()
        }

        // ---------------- forms ----------------
        "forms/CascadeSelect" => {
            let mut roots = node
                .props
                .get("options")
                .and_then(Value::as_array)
                .map(|arr| parse_cascade_nodes(arr))
                .unwrap_or_default();
            if roots.is_empty() {
                roots.push(Cascade::new("default", "Default"));
            }
            let target = view_state
                .value(&sk)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_default();
            let selected = find_cascade_path(&roots, &target).unwrap_or_default();
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut casc =
                Cascader::new((id.clone(), "casc"), roots).on_change(move |path, _, cx| {
                    let vals: Vec<Value> = path.iter().map(|s| json!(s.to_string())).collect();
                    emit_event(&v1, &sk1, &nt1, "change", Value::Array(vals), cx);
                });
            if !selected.is_empty() {
                casc = casc.selected(selected);
            }
            FormField::new(id, non_empty_or(&best_label(node), "Select"))
                .child(casc)
                .into_any_element()
        }

        "forms/CurrencyInput" => {
            let units = extract_string_list(node, "units");
            let prefix = prop_str(node, "prefix").unwrap_or_default();
            let suffix = prop_str(node, "suffix").unwrap_or_default();
            let min = finite_or(prop_f64(node, "min").unwrap_or(f64::MIN), f64::MIN);
            let raw_max = finite_or(prop_f64(node, "max").unwrap_or(f64::MAX), f64::MAX);
            let max = raw_max.max(min);
            let val = view_state
                .value(&sk)
                .and_then(value_to_f64)
                .or_else(|| prop_f64(node, "value"))
                .filter(|v| v.is_finite())
                .unwrap_or(0.)
                .clamp(min, max);
            let step = prop_f64(node, "step")
                .filter(|v| v.is_finite() && *v > 0.)
                .unwrap_or(1.);
            let precision = [prop_str(node, "step"), prop_str(node, "value")]
                .into_iter()
                .flatten()
                .filter_map(|raw| raw.split_once('.').map(|(_, part)| part.len()))
                .max()
                .unwrap_or(0)
                .min(10);
            let blocked = disabled || readonly;
            let v = view.clone();
            let key = sk.clone();
            let nt = ntype.clone();
            let control = if units.is_empty() {
                NumberInput::new((id.clone(), "number"), val)
                    .range(min, max)
                    .step(step)
                    .precision(precision)
                    .prefix(prefix)
                    .suffix(
                        div()
                            .id((id.clone(), "suffix"))
                            .debug_selector(|| "formatted-input-suffix".into())
                            .role(gpui::Role::Label)
                            .aria_label(suffix.clone())
                            .child(suffix),
                    )
                    .disabled(blocked)
                    .on_change(move |n, _, cx| emit_event(&v, &key, &nt, "change", json!(n), cx))
                    .into_any_element()
            } else {
                let seed = if units.contains(&suffix) {
                    suffix
                } else {
                    units[0].clone()
                };
                let unit = window.use_keyed_state((id.clone(), "unit"), cx, |_, _| seed);
                let shown = unit.read(cx).clone();
                let on_unit = unit.clone();
                let v2 = view.clone();
                let key2 = sk.clone();
                let nt2 = ntype.clone();
                UnitInput::new((id.clone(), "number"), val, units, shown)
                    .range(min, max)
                    .step(step)
                    .precision(precision)
                    .prefix(prefix)
                    .disabled(blocked)
                    .on_change(move |n, _, cx| emit_event(&v, &key, &nt, "change", json!(n), cx))
                    .on_unit(move |u, _, cx| {
                        on_unit.update(cx, |unit, cx| {
                            *unit = u.to_string();
                            cx.notify();
                        });
                        emit_event(&v2, &key2, &nt2, "ely:action", json!(u.to_string()), cx);
                    })
                    .into_any_element()
            };
            FormField::new(id, non_empty_or(&best_label(node), "Amount"))
                .child(control)
                .into_any_element()
        }

        "forms/FileInput" => {
            let multiple = prop_bool(node, "multiple");
            let mut paths: Vec<PathBuf> = match view_state.value(&sk) {
                Some(Value::Array(arr)) => arr
                    .iter()
                    .filter_map(Value::as_str)
                    .map(PathBuf::from)
                    .collect(),
                Some(Value::String(s)) if !s.is_empty() => vec![PathBuf::from(s)],
                _ => Vec::new(),
            };
            if !multiple {
                paths.truncate(1);
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut fi = FileInput::new((id.clone(), "fi"), paths).on_change(move |next, _, cx| {
                let vals: Vec<Value> = next
                    .into_iter()
                    .map(|p| json!(p.to_string_lossy().to_string()))
                    .collect();
                emit_event(&v1, &sk1, &nt1, "change", Value::Array(vals), cx);
            });
            if multiple {
                fi = fi.multiple();
            }
            FormField::new(id, non_empty_or(&best_label(node), "File"))
                .child(fi)
                .into_any_element()
        }

        "forms/Form" => {
            let nid = node.id.clone();
            let v_sub = view.clone();
            let mut form = Form::new(id.clone()).on_submit(move |_, cx| {
                let _ = v_sub.update(cx, |this, cx| {
                    this.submit(&nid, cx);
                });
            });
            let fields = arr_objs(node, "fields");
            for (ix, f) in fields.iter().enumerate() {
                let fname = obj_str(f, &["name"]).unwrap_or_else(|| format!("field-{ix}"));
                let fkey = format!("{}:{fname}", node.id);
                let flabel = obj_str(f, &["label"]).unwrap_or_else(|| fname.clone());
                let fph = obj_str(f, &["placeholder"]).unwrap_or_default();
                let finit = obj_str(f, &["value"]).unwrap_or_default();
                let fdis = disabled || obj_bool(f, "disabled");
                let rows = f
                    .get("rows")
                    .and_then(Value::as_u64)
                    .map(|r| (r.clamp(2, 6) as usize, r.clamp(4, 10) as usize));
                let ti = held_input(
                    SharedString::from(format!("{eid}-ff-{ix}")),
                    &finit,
                    &fph,
                    rows,
                    fdis,
                    view_state,
                    &fkey,
                    &ntype,
                    window,
                    cx,
                    view,
                );
                let mut ff = FormField::new(SharedString::from(format!("{eid}-ffd-{ix}")), flabel);
                if obj_bool(f, "required") {
                    ff = ff.required();
                }
                if let Some(desc) = obj_str(f, &["description"]) {
                    ff = ff.description(desc);
                }
                form = form.child(ff.child(Input::new(&ti)));
            }
            if let Some(arr_lbl) = prop_str(node, "arrayLabel").filter(|s| !s.is_empty()) {
                let values: Vec<String> = node
                    .props
                    .get("values")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_str)
                            .map(ToOwned::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                let v_arr = view.clone();
                let sk_arr = format!("{sk}:list");
                let nt_arr = ntype.clone();
                form = form.child(
                    FormField::new((id.clone(), "arr"), arr_lbl).child(
                        ListInput::new((id.clone(), "list"), values)
                            .disabled(disabled)
                            .on_change(move |vals, _, cx| {
                                let arr: Vec<Value> = vals.into_iter().map(|s| json!(s)).collect();
                                emit_event(
                                    &v_arr,
                                    &sk_arr,
                                    &nt_arr,
                                    "change",
                                    Value::Array(arr),
                                    cx,
                                );
                            }),
                    ),
                );
            }
            let submit_lbl = prop_str(node, "actionLabel")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Submit".into());
            let nid2 = node.id.clone();
            let v2 = view.clone();
            form = form.child(
                Button::new((id, "submit"), submit_lbl)
                    .primary()
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        let _ = v2.update(cx, |this, cx| {
                            this.submit(&nid2, cx);
                        });
                    }),
            );
            form.into_any_element()
        }

        "forms/Knob" => {
            let min = finite_or(prop_f64(node, "min").unwrap_or(0.0), 0.0);
            let raw_max = finite_or(prop_f64(node, "max").unwrap_or(100.0), 100.0);
            let max = if raw_max > min { raw_max } else { min + 1.0 };
            let step = prop_f64(node, "step")
                .filter(|s| s.is_finite() && *s > 0.0)
                .unwrap_or(1.0);
            let val = view_state
                .value(&sk)
                .and_then(value_to_f64)
                .or_else(|| prop_f64(node, "value"))
                .map(|v| finite_or(v, min))
                .unwrap_or(min)
                .clamp(min, max);
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let knob = Knob::new((id.clone(), "knob"), val)
                .range(min, max)
                .step(step)
                .disabled(disabled)
                .on_change(move |next, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(next), cx);
                });
            FormField::new(id, non_empty_or(&best_label(node), "Knob"))
                .child(knob)
                .into_any_element()
        }

        "forms/LanguageSelect" => {
            let mut choices = extract_choices(node);
            if choices.is_empty() {
                choices = vec![
                    Choice::new("en", "English"),
                    Choice::new("ko", "Korean"),
                    Choice::new("ja", "Japanese"),
                ];
            }
            let ph = prop_str(node, "placeholder").unwrap_or_else(|| "Choose language".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut sel = Select::new((id.clone(), "lang"), choices)
                .placeholder(ph)
                .disabled(disabled)
                .on_change(move |val, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(val.to_string()), cx);
                });
            if let Some(cur) = view_state
                .value(&sk)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
                .filter(|s| !s.is_empty())
            {
                sel = sel.selected(cur);
            }
            FormField::new(id, non_empty_or(&best_label(node), "Language"))
                .child(sel)
                .into_any_element()
        }

        "forms/RelativeDatePicker" => {
            let raw = view_state
                .value(&sk)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"));
            let current = raw.as_deref().and_then(|s| {
                RelativeRange::ALL
                    .into_iter()
                    .find(|r| r.label().eq_ignore_ascii_case(s.trim()))
            });
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let picker = RelativeDatePicker::new((id.clone(), "rdp"), current).on_change(
                move |range, _, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(range.label()), cx);
                },
            );
            FormField::new(id, non_empty_or(&best_label(node), "Date range"))
                .child(picker)
                .into_any_element()
        }

        "forms/TextArea" => {
            let rows = prop_f64(node, "rows").unwrap_or(3.0).clamp(2.0, 12.0) as usize;
            let ti = held_input(
                SharedString::from(format!("{eid}-ta")),
                &prop_str(node, "value").unwrap_or_default(),
                &prop_str(node, "placeholder").unwrap_or_default(),
                Some((rows, rows.max(6))),
                disabled || readonly,
                view_state,
                &sk,
                &ntype,
                window,
                cx,
                view,
            );
            let field =
                FormField::new(id, non_empty_or(&best_label(node), "Notes")).child(Input::new(&ti));
            let mut host = div().w_full().min_w_0();
            if let Some(width) = prop_str(node, "maxWidth")
                .and_then(|value| {
                    value
                        .strip_suffix("px")
                        .unwrap_or(&value)
                        .parse::<f32>()
                        .ok()
                })
                .filter(|value| value.is_finite() && *value > 0.)
            {
                host = host.max_w(px(width));
            }
            host.child(field).into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
