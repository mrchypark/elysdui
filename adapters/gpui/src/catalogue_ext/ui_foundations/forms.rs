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
        "forms/CronEditor"
            | "forms/FontPicker"
            | "forms/GradientEditor"
            | "forms/IconPicker"
            | "forms/InputGroup"
            | "forms/MentionInput"
            | "forms/MonthPicker"
            | "forms/ScrubInput"
            | "forms/TransferList"
            | "i18n/SkipLink"
            | "interaction/Resizable"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let disabled = prop_disabled(node);

    let el: AnyElement = match kind {
        "forms/CronEditor" => {
            let init = prop_str(node, "value")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "0 9 * * 1-5".into());
            let ph = prop_str(node, "placeholder").unwrap_or_else(|| "*/15 9-17 * * 1-5".into());
            let input = use_synced_input(
                &eid,
                "cron-in",
                &init,
                &ph,
                &state_key,
                &node.node_type,
                false,
                window,
                cx,
                view,
            );
            let runs = prop_f64(node, "max")
                .map(|v| (v as usize).clamp(1, 10))
                .unwrap_or(3);
            let mut editor = CronEditor::new(eid, &input).runs(runs).disabled(disabled);
            if let Some(now_str) = prop_str(node, "now")
                && let Ok(ts) = now_str.parse::<Timestamp>()
            {
                editor = editor.now(ts.to_zoned(TimeZone::UTC).datetime());
            }
            editor.into_any_element()
        }
        "forms/FontPicker" => {
            let init = prop_str(node, "value").unwrap_or_default();
            let input = use_synced_input(
                &eid,
                "font-in",
                &init,
                "Pick a font",
                &state_key,
                &node.node_type,
                false,
                window,
                cx,
                view,
            );
            let current = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value").filter(|s| !s.is_empty()));
            let mut picker = FontPicker::new(eid, &input);
            if let Some(fam) = current {
                picker = picker.selected(fam);
            }
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            picker
                .on_change(move |fam, _, cx| {
                    emit_event(&v, &sk, &ntype, "change", json!(fam.to_string()), cx);
                })
                .into_any_element()
        }
        "forms/GradientEditor" => {
            let start_hex = prop_str(node, "start").unwrap_or_else(|| "#181613".into());
            let end_hex = prop_str(node, "end").unwrap_or_else(|| "#e9e7e5".into());
            let mut stops: Vec<GradientStop> = node
                .props
                .get("stops")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|s| {
                            let at = s.get("at").and_then(value_to_f64)? as f32;
                            if !at.is_finite() {
                                return None;
                            }
                            let hex = s.get("color").and_then(Value::as_str).unwrap_or("#181613");
                            Some(GradientStop {
                                at: at.clamp(0.0, 1.0),
                                color: parse_hsla(hex, gpui::black()),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            if stops.len() < 2 {
                stops = vec![
                    GradientStop {
                        at: 0.0,
                        color: parse_hsla(&start_hex, gpui::black()),
                    },
                    GradientStop {
                        at: 1.0,
                        color: parse_hsla(&end_hex, gpui::white()),
                    },
                ];
            }
            stops.sort_by(|a, b| a.at.total_cmp(&b.at));
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            GradientEditor::new(eid, stops)
                .disabled(prop_disabled(node))
                .on_change(move |next, _, cx| {
                    let out: Vec<Value> = next.iter().map(|s| json!({ "at": s.at })).collect();
                    emit_event(&v, &sk, &ntype, "change", Value::Array(out), cx);
                })
                .into_any_element()
        }
        "forms/IconPicker" => {
            let mut picker = IconPicker::new(eid);
            let cur = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"));
            if let Some(cur) = cur.as_deref()
                && let Some(found) = IconName::ALL.iter().copied().find(|i| i.name() == cur)
            {
                picker = picker.selected(found);
            }
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            picker
                .on_change(move |icon, _, cx| {
                    emit_event(&v, &sk, &ntype, "change", json!(icon.name()), cx);
                })
                .into_any_element()
        }
        "forms/InputGroup" => {
            let init = prop_str(node, "value").unwrap_or_default();
            let ph = prop_str(node, "placeholder").unwrap_or_else(|| "Enter value".into());
            let input = use_synced_input(
                &eid,
                "grp-in",
                &init,
                &ph,
                &state_key,
                &node.node_type,
                false,
                window,
                cx,
                view,
            );
            let mut group = InputGroup::new(&input);
            if let Some(prefix) = prop_str(node, "prefix") {
                group = group.before(InputAddon::text(prefix));
            }
            if let Some(suffix) = prop_str(node, "suffix") {
                if prop_str(node, "suffixAction").is_some() {
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let act = suffix.clone();
                    group = group.after(InputAddon::new(
                        Button::new(SharedString::from(format!("{eid}-sfx")), suffix)
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                emit_event(&v, &nid, &ntype, "ely:action", json!(act), cx);
                            }),
                    ));
                } else {
                    group = group.after(InputAddon::text(suffix));
                }
            }
            group.into_any_element()
        }
        "forms/MentionInput" => {
            let init = prop_str(node, "value").unwrap_or_default();
            let ph = prop_str(node, "placeholder").unwrap_or_else(|| "Mention with @ or #".into());
            let input = use_synced_input(
                &eid,
                "mention-in",
                &init,
                &ph,
                &state_key,
                &node.node_type,
                true,
                window,
                cx,
                view,
            );
            let handles: Vec<String> = extract_choices(node)
                .into_iter()
                .map(|c| {
                    c.value
                        .chars()
                        .filter(|ch| ch.is_alphanumeric() || *ch == '_')
                        .collect::<String>()
                })
                .filter(|s| !s.is_empty())
                .collect();
            let handles = if handles.is_empty() {
                vec!["ada".into(), "alan".into()]
            } else {
                handles
            };
            MentionInput::new(eid, &input)
                .trigger('@', handles.clone())
                .trigger('#', handles)
                .into_any_element()
        }
        "forms/MonthPicker" => {
            let raw = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"));
            let blocked = disabled || prop_bool(node, "readonly");
            let v = view.clone();
            let sk = state_key.to_owned();
            let ntype = node.node_type.clone();
            match node.node_type.as_str() {
                "forms/QuarterPicker" => {
                    let has_year_field = prop_str(node, "year")
                        .is_some_and(|year| !year.is_empty())
                        || prop_str(node, "yearLabel").is_some_and(|label| !label.is_empty());
                    let year_key = format!("{state_key}:year");
                    let raw_year = view_state
                        .value(&year_key)
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .or_else(|| prop_str(node, "year"));
                    let configured_year = raw_year
                        .as_deref()
                        .and_then(|year| year.parse::<i16>().ok());
                    let initial_year = configured_year.unwrap_or_else(|| jiff::Zoned::now().year());
                    let quarter = raw
                        .as_deref()
                        .and_then(|raw| raw.strip_prefix('Q'))
                        .and_then(|raw| raw.parse::<i8>().ok())
                        .filter(|q| (1..=4).contains(q));
                    let picked_year_key = year_key.clone();
                    let picked_year_view = view.clone();
                    let quarter_picker =
                        QuarterPicker::new(eid.clone(), quarter.map(|q| (initial_year, q)))
                            .disabled(blocked)
                            .on_change(move |(year, q), _, cx| {
                                if has_year_field {
                                    let _ = picked_year_view.update(cx, |view, cx| {
                                        view.set_value(
                                            &picked_year_key,
                                            json!(year.to_string()),
                                            cx,
                                        );
                                    });
                                }
                                emit_event(&v, &sk, &ntype, "change", json!(format!("Q{q}")), cx);
                            });
                    if !has_year_field {
                        quarter_picker.into_any_element()
                    } else {
                        let label = prop_str(node, "yearLabel")
                            .filter(|label| !label.is_empty())
                            .unwrap_or_else(|| "Year".into());
                        let year_state_key = year_key.clone();
                        let year_view = view.clone();
                        let mut year_input = NumberInput::new(
                            (gpui::ElementId::from(eid.clone()), "quarter-year"),
                            f64::from(initial_year),
                        )
                        .range(f64::from(i16::MIN), f64::from(i16::MAX))
                        .label(label.clone())
                        .disabled(blocked)
                        .on_change(move |year, _, cx| {
                            let year = year as i16;
                            let _ = year_view.update(cx, |view, cx| {
                                view.set_value(&year_state_key, json!(year.to_string()), cx);
                            });
                        });
                        if configured_year.is_none() {
                            year_input = year_input.blank("Year");
                        }
                        v_stack()
                            .gap_1()
                            .child(quarter_picker)
                            .child(
                                div()
                                    .debug_selector(|| "quarter-year-label".into())
                                    .child(label),
                            )
                            .child(
                                div()
                                    .debug_selector(|| "quarter-year-input".into())
                                    .child(year_input),
                            )
                            .into_any_element()
                    }
                }
                "forms/YearPicker" => {
                    let min = prop_str(node, "min").and_then(|year| year.parse::<i16>().ok());
                    let max = prop_str(node, "max").and_then(|year| year.parse::<i16>().ok());
                    let year = raw.as_deref().and_then(|raw| raw.parse::<i16>().ok());
                    YearPicker::new(eid.clone(), year)
                        .disabled(blocked)
                        .on_change(move |year, _, cx| {
                            if min.is_none_or(|min| year >= min)
                                && max.is_none_or(|max| year <= max)
                            {
                                emit_event(&v, &sk, &ntype, "change", json!(year.to_string()), cx)
                            }
                        })
                        .into_any_element()
                }
                "forms/WeekPicker" => {
                    let parse = |raw: &str| {
                        let (year, week) = raw.split_once("-W")?;
                        jiff::civil::ISOWeekDate::new(
                            year.parse().ok()?,
                            week.parse().ok()?,
                            jiff::civil::Weekday::Monday,
                        )
                        .ok()
                        .map(|week| week.date())
                    };
                    let date = raw.as_deref().and_then(parse);
                    let min = prop_str(node, "min").as_deref().and_then(parse);
                    let max = prop_str(node, "max")
                        .as_deref()
                        .and_then(parse)
                        .and_then(|date| date.checked_add(jiff::Span::new().days(6)).ok());
                    let selected = date.map(|date| {
                        let week = date.iso_week_date();
                        (week.year(), week.week())
                    });
                    WeekPicker::new(eid.clone(), selected)
                        .range(min, max)
                        .disabled(blocked)
                        .on_change(move |(year, week), _, cx| {
                            emit_event(
                                &v,
                                &sk,
                                &ntype,
                                "change",
                                json!(format!("{year:04}-W{week:02}")),
                                cx,
                            );
                        })
                        .into_any_element()
                }
                _ => {
                    let parse_month = |raw: &str| {
                        let (year, month) = raw.split_once('-')?;
                        Some((
                            year.parse::<i16>().ok()?,
                            month
                                .parse::<i8>()
                                .ok()
                                .filter(|month| (1..=12).contains(month))?,
                        ))
                    };
                    let min = prop_str(node, "min").as_deref().and_then(parse_month);
                    let max = prop_str(node, "max").as_deref().and_then(parse_month);
                    let parsed = raw.as_deref().and_then(|s| parse_month(s));
                    MonthPicker::new(eid.clone(), parsed)
                        .disabled(blocked)
                        .on_change(move |(y, m), _, cx| {
                            let picked = (y, m);
                            if min.is_none_or(|min| picked >= min)
                                && max.is_none_or(|max| picked <= max)
                            {
                                emit_event(
                                    &v,
                                    &sk,
                                    &ntype,
                                    "change",
                                    json!(format!("{y:04}-{m:02}")),
                                    cx,
                                )
                            }
                        })
                        .into_any_element()
                }
            }
        }
        "forms/ScrubInput" => {
            let label = non_empty_or(&best_label(node), "Value");
            let min = prop_f64(node, "min").unwrap_or(-10_000.0);
            let raw_max = prop_f64(node, "max").unwrap_or(10_000.0);
            let max = if raw_max >= min { raw_max } else { min + 100.0 };
            let step = prop_f64(node, "step")
                .filter(|s| s.is_finite() && *s > 0.0)
                .unwrap_or(1.0);
            let val = view_state
                .value(&state_key)
                .and_then(value_to_f64)
                .or_else(|| prop_f64(node, "value"))
                .unwrap_or(min)
                .clamp(min, max);
            let precision = if step < 1.0 { 2 } else { 0 };
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            ScrubInput::new(eid, label, val)
                .range(min, max)
                .step(step)
                .precision(precision)
                .on_change(move |next, _, cx| {
                    emit_event(&v, &sk, &ntype, "change", json!(next), cx);
                })
                .into_any_element()
        }
        "forms/TransferList" => {
            let choices = extract_choices(node);
            let safe = if choices.is_empty() {
                vec![Choice::new("a", "Item A"), Choice::new("b", "Item B")]
            } else {
                choices
            };
            let chosen: Vec<String> = match view_state.value(&state_key) {
                Some(Value::Array(arr)) => arr
                    .iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect(),
                _ => node
                    .props
                    .get("options")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter(|o| o.get("selected").and_then(Value::as_bool) == Some(true))
                            .filter_map(|o| {
                                o.get("value")
                                    .or_else(|| o.get("label"))
                                    .and_then(Value::as_str)
                                    .map(ToOwned::to_owned)
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
            };
            let left_title = non_empty_or(&best_label(node), "Available");
            let right_title = prop_str(node, "selectedLabel").unwrap_or_else(|| "Chosen".into());
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            TransferList::new(eid, safe)
                .chosen(chosen)
                .titles(left_title, right_title)
                .on_change(move |vals, _, cx| {
                    let out: Vec<Value> = vals.iter().map(|s| json!(s.to_string())).collect();
                    emit_event(&v, &sk, &ntype, "change", Value::Array(out), cx);
                })
                .into_any_element()
        }
        "i18n/SkipLink" => {
            let target = window
                .use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "skip-target"),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone();
            let label = prop_str(node, "actionLabel")
                .unwrap_or_else(|| non_empty_or(&best_label(node), "Skip to content"));
            let body = best_body(node).unwrap_or_else(|| "Main content".into());
            v_stack()
                .gap_2()
                .child(SkipLink::new(
                    gpui::ElementId::from(eid.clone()),
                    label,
                    &target,
                ))
                .child(
                    div()
                        .id(SharedString::from(format!("{eid}-target")))
                        .track_focus(&target)
                        .tab_index(0)
                        .child(Paragraph::new(body)),
                )
                .into_any_element()
        }
        "interaction/Resizable" => {
            let min = size(px(80.), px(60.));
            let max = size(px(800.), px(500.));
            let (w, h) = match view_state.value(&state_key) {
                Some(Value::Object(m)) => (
                    m.get("width").and_then(value_to_f64).unwrap_or(280.0) as f32,
                    m.get("height").and_then(value_to_f64).unwrap_or(140.0) as f32,
                ),
                _ => (
                    prop_f64(node, "width").unwrap_or(280.0) as f32,
                    prop_f64(node, "height").unwrap_or(140.0) as f32,
                ),
            };
            let initial = size(px(w.clamp(80.0, 800.0)), px(h.clamp(60.0, 500.0)));
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            let title = non_empty_or(&best_title(node), "Resizable");
            Resizable::new(eid, initial, min, max, move |next, _, cx| {
                emit_event(
                    &v,
                    &sk,
                    &ntype,
                    "change",
                    json!({ "width": f32::from(next.width), "height": f32::from(next.height) }),
                    cx,
                );
            })
            .child(
                Card::new().header(
                    CardHeader::new(title).description(best_body(node).unwrap_or_default()),
                ),
            )
            .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
