use super::*;

// ============================================================================
// terminal
// ============================================================================

pub(super) fn render_process_list(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let processes: Vec<(String, Vec<Cell>)> = node
        .props
        .get("processes")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|p| {
                    let pid = process_value_text(p.get("pid"));
                    let cpu = process_value_text(p.get("cpu"));
                    let memory = process_value_text(p.get("memory"));
                    (
                        pid.clone(),
                        vec![
                            Cell::IntegerText {
                                value: p.get("pid").and_then(Value::as_i64).unwrap_or(0),
                                text: pid.clone().into(),
                            },
                            Cell::Text(json_str(p, "name").unwrap_or_default().into()),
                            Cell::Text(json_str(p, "user").unwrap_or_default().into()),
                            Cell::NumericText {
                                value: p.get("cpu").and_then(Value::as_f64).unwrap_or(0.),
                                text: cpu.into(),
                            },
                            // Preserve the caller's label while sorting memory by bytes, not its text prefix.
                            Cell::NumericText {
                                value: parse_human_bytes(p.get("memory")) as f64,
                                text: memory.into(),
                            },
                        ],
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let state = window.use_keyed_state(
        SharedString::from(format!("{eid}-processes")),
        cx,
        |_, _| ProcessListState::default(),
    );
    let ui = state.read(cx).clone();
    let filter = held_process_list_input(
        eid,
        &state,
        disabled,
        state_key,
        &node.node_type,
        view,
        window,
        cx,
    );
    let row_keys = process_row_keys(&processes);
    let rows = processes
        .iter()
        .zip(&row_keys)
        .map(|((_, cells), key)| Row::new(key.clone(), cells.clone()))
        .collect::<Vec<_>>();
    let raw_pids = row_keys
        .iter()
        .cloned()
        .zip(processes.iter().map(|(pid, _)| pid.clone()))
        .collect::<BTreeMap<_, _>>();
    let table_id = SharedString::from(format!("{eid}-table"));
    let mut table = DataTable::new(
        table_id,
        [
            Column::new("pid", "PID"),
            Column::new("name", "Process"),
            Column::new("user", "User"),
            Column::new("cpu", "CPU %").end(),
            Column::new("memory", "Memory").end(),
        ],
    )
    .rows(rows)
    .query(ui.query.clone())
    .selected(ui.selected.clone())
    .sorts(ui.sorts.clone())
    .natural_text_sort(true)
    .fit_content(true)
    .disabled(disabled);

    let sorted_keys = table
        .sorted_row_keys()
        .into_iter()
        .map(|key| key.to_string())
        .collect::<Vec<_>>();
    let (select_owner, select_node, select_type, select_state, select_pids, select_order) = (
        view.clone(),
        state_key.to_owned(),
        node.node_type.clone(),
        state.clone(),
        raw_pids.clone(),
        sorted_keys.clone(),
    );
    table = table.on_select(move |keys, _, cx| {
        let selected = keys.to_vec();
        let pids = process_selection_pids(&selected, &select_order, &select_pids);
        let _ = select_owner.update(cx, |view, cx| {
            if !process_list_enabled(view, &select_node, &select_type) {
                return;
            }
            select_state.update(cx, |state, cx| {
                state.selected = selected;
                cx.notify();
            });
            process_list_event(
                view,
                &select_node,
                &select_type,
                "ely:change",
                json!({"name":"processes","value":pids}),
                cx,
            );
        });
    });

    let (sort_owner, sort_node, sort_type, sort_state) = (
        view.clone(),
        state_key.to_owned(),
        node.node_type.clone(),
        state.clone(),
    );
    table = table.on_sort_request(move |column, join, _, cx| {
        let column = column.clone();
        let _ = sort_owner.update(cx, |view, cx| {
            if !process_list_enabled(view, &sort_node, &sort_type) {
                return;
            }
            let (sorts, descending) = next_process_sorts(&sort_state.read(cx), &column, join);
            sort_state.update(cx, |state, cx| {
                state.sorts = sorts;
                state.sort_directions.insert(column.to_string(), descending);
                cx.notify();
            });
            process_list_event(
                view,
                &sort_node,
                &sort_type,
                "ely:change",
                json!({
                    "name":"processSort",
                    "value":{"column": process_column_index(&column), "descending": descending}
                }),
                cx,
            );
        });
    });

    let (end_owner, end_node, end_type, end_state, end_pids, end_order) = (
        view.clone(),
        state_key.to_owned(),
        node.node_type.clone(),
        state.clone(),
        raw_pids,
        sorted_keys,
    );
    let end = Button::new(
        SharedString::from(format!("{eid}-end-selected")),
        "End selected with host",
    )
    .debug_selector(|| "process-list-end-selected".into())
    .primary()
    .full_width()
    .disabled(disabled)
    .on_click(move |_, _, cx| {
        let selected = end_state.read(cx).selected.clone();
        let pids = process_selection_pids(&selected, &end_order, &end_pids);
        let _ = end_owner.update(cx, |view, cx| {
            process_list_event(
                view,
                &end_node,
                &end_type,
                "ely:action",
                process_list_end_payload(pids),
                cx,
            );
        });
    });

    v_stack()
        .gap_2()
        .when_some(
            prop_str(node, "title").filter(|value| !value.is_empty()),
            |root, title| {
                root.child(
                    div()
                        .id(SharedString::from(format!("{eid}-process-title")))
                        .debug_selector(|| "process-list-title".into())
                        .role(gpui::Role::Heading)
                        .aria_label(title.clone())
                        .text_size(cx.theme().text_size(TextSize::Base))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .min_w_0()
                        .max_w_full()
                        .whitespace_normal()
                        .child(title),
                )
            },
        )
        .when_some(
            prop_str(node, "description").filter(|value| !value.is_empty()),
            |root, description| {
                root.child(
                    div()
                        .id(SharedString::from(format!("{eid}-process-description")))
                        .role(gpui::Role::Label)
                        .aria_label(description.clone())
                        .text_size(cx.theme().text_size(TextSize::Sm))
                        .text_color(cx.theme().colors.fg_muted)
                        .min_w_0()
                        .max_w_full()
                        .whitespace_normal()
                        .child(description),
                )
            },
        )
        .child(
            div()
                .debug_selector(|| "process-list-filter".into())
                .w_full()
                .child(Input::new(&filter)),
        )
        .child(table)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id(SharedString::from(format!("{eid}-process-count")))
                        .text_size(cx.theme().text_size(TextSize::Sm))
                        .role(gpui::Role::Label)
                        .aria_label(format!("{} selected", ui.selected.len()))
                        .child(format!("{} selected", ui.selected.len())),
                )
                .child(div().w_full().child(end)),
        )
        .into_any_element()
}

pub(super) fn render_terminal(
    node: &ScreenNode,
    eid: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut lines: Vec<String> = node
        .props
        .get("entries")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|e| json_str(e, "text")).collect())
        .unwrap_or_default();
    if lines.is_empty() {
        if let Some(cmd) = prop_str(node, "command") {
            lines.push(format!("$ {cmd}"));
        }
        if let Some(out) = prop_str(node, "output").or_else(|| best_body(node)) {
            lines.push(out);
        }
    }
    if lines.is_empty() {
        lines.push("$ ready".into());
    }
    let bytes = lines.join("\r\n").into_bytes();
    // Replay recorded terminal output without spawning any OS shell process.
    let terminal = window.use_keyed_state(
        SharedString::from(format!("{eid}-terminal")),
        cx,
        |_window, cx| Terminal::replay(&bytes, 80, 16, cx),
    );
    sized_box(220., terminal)
}
