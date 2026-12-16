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
        "tables/DataGrid"
            | "tables/PivotTable"
            | "tables/Spreadsheet"
            | "tables/TreeTable"
            | "typography/CurrencyText"
            | "typography/DateTimeText"
            | "typography/DurationText"
            | "typography/EllipsisTooltip"
            | "typography/FileSizeText"
            | "typography/GradientText"
            | "typography/MiddleEllipsis"
            | "typography/NumberText"
            | "typography/PercentText"
            | "typography/PluralText"
            | "typography/RelativeTime"
            | "typography/ShimmerText"
            | "typography/Typewriter"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let disabled = prop_disabled(node);

    let el: AnyElement = match kind {
        "tables/DataGrid" => {
            let mut titles: Vec<SharedString> = node
                .props
                .get("columns")
                .and_then(Value::as_array)
                .map(|cols| {
                    cols.iter()
                        .enumerate()
                        .map(|(i, c)| {
                            c.as_str()
                                .map(ToOwned::to_owned)
                                .or_else(|| {
                                    c.get("label")
                                        .or_else(|| c.get("title"))
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                })
                                .unwrap_or_else(|| format!("Col {}", i + 1))
                                .into()
                        })
                        .collect()
                })
                .unwrap_or_default();
            if titles.is_empty() {
                titles = vec!["Item".into(), "Value".into()];
            }
            let col_count = titles.len();
            let mut rows: Vec<Vec<SharedString>> = node
                .props
                .get("rows")
                .and_then(Value::as_array)
                .map(|raw| {
                    raw.iter()
                        .map(|r| {
                            let mut cells: Vec<SharedString> = if let Some(arr) = r.as_array() {
                                arr.iter()
                                    .map(|c| {
                                        c.as_str()
                                            .map(ToOwned::to_owned)
                                            .unwrap_or_else(|| c.to_string())
                                            .into()
                                    })
                                    .collect()
                            } else if let Some(arr) = r.get("cells").and_then(Value::as_array) {
                                arr.iter()
                                    .map(|c| {
                                        c.as_str()
                                            .map(ToOwned::to_owned)
                                            .unwrap_or_else(|| c.to_string())
                                            .into()
                                    })
                                    .collect()
                            } else {
                                vec![SharedString::default()]
                            };
                            cells.truncate(col_count);
                            cells.resize(col_count, SharedString::default());
                            cells
                        })
                        .collect()
                })
                .unwrap_or_default();
            if rows.is_empty() {
                rows.push(vec![SharedString::default(); col_count]);
            }
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            DataGrid::new(eid, titles, rows)
                .on_change(move |edits, _, cx| {
                    let out: Vec<Value> = edits
                        .iter()
                        .map(|(r, c, txt)| json!({ "row": r, "col": c, "value": txt.to_string() }))
                        .collect();
                    emit_event(&v, &sk, &ntype, "change", Value::Array(out), cx);
                })
                .w_full()
                .h(px(220.))
                .into_any_element()
        }
        "tables/PivotTable" => {
            let measures = node.props.get("measures").and_then(Value::as_array);
            let columns = node.props.get("columns").and_then(Value::as_array);
            let mut fields = vec![
                prop_str(node, "rowHeader").unwrap_or_else(|| "Row".into()),
                "Column".into(),
                "Value".into(),
            ];
            let mut records: Vec<Vec<Cell>> = Vec::new();
            if let (Some(ms), Some(cols)) = (measures, columns)
                && let Some(first_m) = ms.first()
                && let Some(m_rows) = first_m.get("rows").and_then(Value::as_array)
            {
                if let Some(m_label) = first_m.get("label").and_then(Value::as_str) {
                    fields[2] = m_label.to_owned();
                }
                for r in m_rows {
                    let rlbl = r.get("label").and_then(Value::as_str).unwrap_or("Row");
                    if rlbl.eq_ignore_ascii_case("total") {
                        continue;
                    }
                    if let Some(cells) = r.get("cells").and_then(Value::as_array) {
                        for (c_idx, c_val) in cells.iter().enumerate() {
                            let clbl = cols
                                .get(c_idx)
                                .and_then(|c| c.get("label").and_then(Value::as_str))
                                .unwrap_or("Col");
                            if clbl.eq_ignore_ascii_case("total") {
                                continue;
                            }
                            if let Some(num) = value_to_f64(c_val) {
                                records.push(vec![
                                    Cell::Text(rlbl.to_owned().into()),
                                    Cell::Text(clbl.to_owned().into()),
                                    Cell::Number(num),
                                ]);
                            }
                        }
                    }
                }
            }
            if records.is_empty() {
                records = vec![
                    vec![
                        Cell::Text("Europe".into()),
                        Cell::Text("Q1".into()),
                        Cell::Number(120.0),
                    ],
                    vec![
                        Cell::Text("Americas".into()),
                        Cell::Text("Q1".into()),
                        Cell::Number(180.0),
                    ],
                ];
            }
            PivotTable::new(fields.clone(), records)
                .pivot(
                    fields[0].clone(),
                    fields[1].clone(),
                    fields[2].clone(),
                    Aggregate::Sum,
                )
                .into_any_element()
        }
        "tables/Spreadsheet" => {
            let raw_rows = node
                .props
                .get("rows")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let col_count = node
                .props
                .get("columns")
                .and_then(Value::as_array)
                .map(|c| c.len())
                .unwrap_or(0)
                .max(4);
            let row_count = raw_rows.len().max(4);
            let mut cells: HashMap<(usize, usize), SharedString> = HashMap::new();
            for (r_idx, r) in raw_rows.iter().enumerate() {
                let arr = r
                    .as_array()
                    .or_else(|| r.get("cells").and_then(Value::as_array));
                if let Some(arr) = arr {
                    for (c_idx, val) in arr.iter().enumerate() {
                        if c_idx < col_count {
                            let txt = val
                                .as_str()
                                .map(ToOwned::to_owned)
                                .unwrap_or_else(|| val.to_string());
                            if !txt.is_empty() {
                                cells.insert((r_idx, c_idx), txt.into());
                            }
                        }
                    }
                }
            }
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            Spreadsheet::new(eid, row_count, col_count)
                .cells(cells)
                .on_change(move |edits, _, cx| {
                    let out: Vec<Value> = edits
                        .iter()
                        .map(|(r, c, txt)| json!({ "row": r, "col": c, "value": txt.to_string() }))
                        .collect();
                    emit_event(&v, &sk, &ntype, "change", Value::Array(out), cx);
                })
                .w_full()
                .h(px(220.))
                .into_any_element()
        }
        "tables/TreeTable" => {
            let mut columns: Vec<Column> = Vec::new();
            columns.push(Column::new("name", non_empty_or(&best_label(node), "Name")));
            if let Some(cols) = node.props.get("columns").and_then(Value::as_array) {
                for (i, c) in cols.iter().enumerate() {
                    let title = c
                        .as_str()
                        .map(ToOwned::to_owned)
                        .or_else(|| {
                            c.get("label")
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                        })
                        .unwrap_or_else(|| format!("Col {}", i + 1));
                    columns.push(Column::new(format!("c-{i}"), title));
                }
            }
            let col_count = columns.len();
            fn build_tree_rows(
                items: &[Value],
                col_count: usize,
                prefix: &str,
                open: &mut Vec<String>,
            ) -> Vec<TreeRow> {
                items
                    .iter()
                    .enumerate()
                    .map(|(idx, item)| {
                        let key = item
                            .get("value")
                            .or_else(|| item.get("id"))
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .unwrap_or_else(|| format!("{prefix}-{idx}"));
                        if item.get("open").and_then(Value::as_bool) == Some(true) {
                            open.push(key.clone());
                        }
                        let label = item
                            .get("label")
                            .or_else(|| item.get("title"))
                            .and_then(Value::as_str)
                            .unwrap_or("Node")
                            .to_owned();
                        let mut cells = vec![Cell::Text(label.into())];
                        if let Some(raw_cells) = item.get("cells").and_then(Value::as_array) {
                            for c in raw_cells {
                                let txt = c
                                    .as_str()
                                    .map(ToOwned::to_owned)
                                    .unwrap_or_else(|| c.to_string());
                                cells.push(Cell::Text(txt.into()));
                            }
                        }
                        cells.truncate(col_count);
                        cells.resize(col_count, Cell::Empty);
                        let mut row = TreeRow::new(key.clone(), cells);
                        if let Some(children) = item.get("children").and_then(Value::as_array) {
                            row = row.children(build_tree_rows(children, col_count, &key, open));
                        }
                        row
                    })
                    .collect()
            }
            let mut open_keys = Vec::new();
            let raw_rows = node
                .props
                .get("rows")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let rows = build_tree_rows(raw_rows, col_count, "tr", &mut open_keys);
            TreeTable::new(eid, columns, rows)
                .open(open_keys)
                .into_any_element()
        }
        "typography/CurrencyText" => {
            if let Some(runs) = format_runs(node, |run| {
                let amount = run.get("value").and_then(value_to_f64).unwrap_or(0.0);
                let code = run.get("currency").and_then(Value::as_str).unwrap_or("USD");
                CurrencyText::new(amount, static_str(code, "USD")).into_any_element()
            }) {
                return Some(runs);
            }
            let amount = prop_f64(node, "value").unwrap_or(0.0);
            let code = prop_str(node, "currency").unwrap_or_else(|| "USD".into());
            CurrencyText::new(amount, static_str(&code, "USD")).into_any_element()
        }
        "typography/DateTimeText" => {
            if let Some(runs) = format_runs(node, |run| {
                let ts = parse_timestamp(run.get("dateTime").and_then(Value::as_str));
                let mut value = DateTimeText::new(ts);
                if let Some(pattern) = run.get("pattern").and_then(Value::as_str) {
                    if strtime::format(pattern, &ts.to_zoned(TimeZone::UTC)).is_ok() {
                        value = value.pattern(static_str(pattern, "%b %-d, %Y · %H:%M"));
                    }
                }
                value.into_any_element()
            }) {
                return Some(runs);
            }
            let ts = parse_timestamp(
                prop_str(node, "dateTime")
                    .or_else(|| prop_str(node, "value"))
                    .as_deref(),
            );
            let mut dt = DateTimeText::new(ts);
            if let Some(pat) = prop_str(node, "pattern") {
                let z = ts.to_zoned(TimeZone::UTC);
                if strtime::format(&pat, &z).is_ok() {
                    dt = dt.pattern(static_str(&pat, "%b %-d, %Y · %H:%M"));
                }
            }
            dt.into_any_element()
        }
        "typography/DurationText" => {
            if let Some(runs) = format_runs(node, |run| {
                let secs = run
                    .get("value")
                    .and_then(value_to_f64)
                    .unwrap_or(0.0)
                    .clamp(0.0, u64::MAX as f64) as u64;
                let style = if run.get("durationStyle").and_then(Value::as_str) == Some("clock") {
                    DurationStyle::Clock
                } else {
                    DurationStyle::Compact
                };
                DurationText::new(secs, style).into_any_element()
            }) {
                return Some(runs);
            }
            let secs = prop_f64(node, "value")
                .unwrap_or(0.0)
                .clamp(0.0, u64::MAX as f64) as u64;
            let style = match prop_str(node, "durationStyle").as_deref() {
                Some("clock") => DurationStyle::Clock,
                _ => DurationStyle::Compact,
            };
            DurationText::new(secs, style).into_any_element()
        }
        "typography/EllipsisTooltip" => {
            let text = prop_str(node, "value")
                .or_else(|| best_body(node))
                .unwrap_or_default();
            let width = prop_f64(node, "width").unwrap_or(240.0).clamp(80.0, 800.0) as f32;
            div()
                .w(px(width))
                .child(EllipsisTooltip::new(eid, text))
                .into_any_element()
        }
        "typography/FileSizeText" => {
            if let Some(runs) = format_runs(node, |run| {
                let bytes = run
                    .get("value")
                    .and_then(value_to_f64)
                    .unwrap_or(0.0)
                    .clamp(0.0, u64::MAX as f64) as u64;
                let mut value = FileSizeText::new(bytes);
                if run.get("binary").and_then(Value::as_bool).unwrap_or(false) {
                    value = value.binary();
                }
                value.into_any_element()
            }) {
                return Some(runs);
            }
            let bytes = prop_f64(node, "value")
                .unwrap_or(0.0)
                .clamp(0.0, u64::MAX as f64) as u64;
            let mut fs = FileSizeText::new(bytes);
            if prop_bool(node, "binary") {
                fs = fs.binary();
            }
            fs.into_any_element()
        }
        "typography/GradientText" => {
            if let Some(gradients) = node.props.get("gradients").and_then(Value::as_array) {
                let mut stack = v_stack().gap_2();
                for (index, gradient) in gradients.iter().enumerate() {
                    let value = gradient
                        .get("value")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let label = gradient
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let tone = gradient
                        .get("tone")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let selector = format!("typography-gradient-{}-{index}-{label}", node.id);
                    let colors = &cx.theme().colors;
                    let text = match tone {
                        "focus" => GradientText::new(value).colors(colors.focus, colors.fg),
                        "muted" => {
                            GradientText::new(value).colors(colors.fg_subtle, colors.border_strong)
                        }
                        _ => GradientText::new(value),
                    };
                    stack = stack.child(
                        div()
                            .debug_selector(move || selector)
                            .child(text)
                            .child(Label::new(label)),
                    );
                }
                return Some(stack.into_any_element());
            }
            let text = prop_str(node, "value")
                .or_else(|| best_body(node))
                .unwrap_or_else(|| "Gradient".into());
            let mut gt = GradientText::new(text);
            if let (Some(from), Some(to)) = (prop_str(node, "from"), prop_str(node, "to")) {
                gt = gt.colors(
                    parse_hsla(&from, cx.theme().colors.fg),
                    parse_hsla(&to, cx.theme().colors.fg_subtle),
                );
            }
            gt.into_any_element()
        }
        "typography/MiddleEllipsis" => {
            let text = prop_str(node, "value")
                .or_else(|| best_body(node))
                .unwrap_or_default();
            let width = prop_f64(node, "width").unwrap_or(260.0).clamp(80.0, 800.0) as f32;
            div()
                .w(px(width))
                .child(MiddleEllipsis::new(text))
                .into_any_element()
        }
        "typography/NumberText" => {
            if let Some(runs) = format_runs(node, |run| {
                let value = run.get("value").and_then(value_to_f64).unwrap_or(0.0);
                let decimals = run
                    .get("decimals")
                    .and_then(value_to_f64)
                    .unwrap_or(0.0)
                    .max(0.0)
                    .min(12.0) as usize;
                NumberText::new(value).decimals(decimals).into_any_element()
            }) {
                return Some(runs);
            }
            let val = prop_f64(node, "value").unwrap_or(0.0);
            let decimals = prop_f64(node, "decimals")
                .map(|d| (d.max(0.0) as usize).min(12))
                .unwrap_or(0);
            NumberText::new(val).decimals(decimals).into_any_element()
        }
        "typography/PercentText" => {
            if let Some(runs) = format_runs(node, |run| {
                let value = run.get("value").and_then(value_to_f64).unwrap_or(0.0);
                let decimals = run
                    .get("decimals")
                    .and_then(value_to_f64)
                    .unwrap_or(1.0)
                    .max(0.0)
                    .min(12.0) as usize;
                let mut value = PercentText::new(value).decimals(decimals);
                if run.get("signed").and_then(Value::as_bool).unwrap_or(false) {
                    value = value.signed();
                }
                value.into_any_element()
            }) {
                return Some(runs);
            }
            let ratio = prop_f64(node, "value").unwrap_or(0.0);
            let decimals = prop_f64(node, "decimals")
                .map(|d| (d.max(0.0) as usize).min(12))
                .unwrap_or(1);
            let mut pt = PercentText::new(ratio).decimals(decimals);
            if prop_bool(node, "signed") {
                pt = pt.signed();
            }
            pt.into_any_element()
        }
        "typography/PluralText" => {
            if let Some(runs) = format_runs(node, |run| {
                let count = run
                    .get("value")
                    .and_then(value_to_f64)
                    .unwrap_or(0.0)
                    .clamp(0.0, u64::MAX as f64) as u64;
                let one = run.get("unit").and_then(Value::as_str).unwrap_or("item");
                let other = run
                    .get("otherUnit")
                    .and_then(Value::as_str)
                    .unwrap_or("items");
                PluralText::new(count, static_str(one, "item"), static_str(other, "items"))
                    .into_any_element()
            }) {
                return Some(runs);
            }
            let count = prop_f64(node, "value")
                .unwrap_or(0.0)
                .clamp(0.0, u64::MAX as f64) as u64;
            let one = prop_str(node, "unit").unwrap_or_else(|| "item".into());
            let other = prop_str(node, "otherUnit").unwrap_or_else(|| format!("{one}s"));
            PluralText::new(count, static_str(&one, "item"), static_str(&other, "items"))
                .into_any_element()
        }
        "typography/RelativeTime" => {
            if let Some(runs) = format_runs(node, |run| {
                RelativeTime::new(
                    eid.clone(),
                    parse_timestamp(run.get("dateTime").and_then(Value::as_str)),
                )
                .into_any_element()
            }) {
                return Some(runs);
            }
            let ts = parse_timestamp(
                prop_str(node, "dateTime")
                    .or_else(|| prop_str(node, "value"))
                    .as_deref(),
            );
            RelativeTime::new(eid, ts).into_any_element()
        }
        "typography/ShimmerText" => {
            let text = prop_str(node, "value")
                .or_else(|| best_body(node))
                .unwrap_or_else(|| "Loading...".into());
            ShimmerText::new(eid, text).into_any_element()
        }
        "typography/Typewriter" => {
            let lines: Vec<String> = node
                .props
                .get("typewriterLines")
                .and_then(Value::as_array)
                .map(|lines| {
                    lines
                        .iter()
                        .filter_map(Value::as_str)
                        .filter(|line| !line.is_empty())
                        .map(ToOwned::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            let duration_ms = prop_f64(node, "duration")
                .filter(|duration| *duration != 0.0)
                .unwrap_or(300.0)
                .clamp(0.0, 10_000.0);
            let disabled = prop_disabled(node);
            let duration = if disabled {
                Duration::ZERO
            } else {
                Duration::from_secs_f64(duration_ms / 1_000.0)
            };
            let line_state = (!lines.is_empty()).then(|| {
                window.use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "typewriter-line"),
                    cx,
                    |_, _| 0usize,
                )
            });
            let current = if lines.is_empty() {
                prop_str(node, "value")
                    .or_else(|| best_body(node))
                    .unwrap_or_default()
            } else {
                let at = *line_state.as_ref().expect("line state").read(cx) % lines.len();
                lines[at].clone()
            };
            let typewriter = div()
                .debug_selector({
                    let id = node.id.clone();
                    move || format!("cat-typewriter-text-{id}")
                })
                .child(Typewriter::new(eid.clone(), current).duration(duration));
            if lines.is_empty() {
                typewriter.into_any_element()
            } else {
                let line_state = line_state.expect("line state");
                let count = lines.len();
                let next_label = prop_str(node, "nextLabel").unwrap_or_default();
                v_stack()
                    .gap_2()
                    .child(typewriter)
                    .child(
                        Button::new(
                            SharedString::from(format!("{eid}-typewriter-next")),
                            next_label,
                        )
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-typewriter-next-{id}")
                        })
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            line_state.update(cx, |at, cx| {
                                *at = (*at + 1) % count;
                                cx.notify();
                            });
                        }),
                    )
                    .into_any_element()
            }
        }
        _ => return None,
    };
    Some(el)
}
