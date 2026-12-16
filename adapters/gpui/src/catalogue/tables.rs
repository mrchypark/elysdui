use super::*;

struct HeldTableSearch {
    entity: Entity<TextInput>,
    _subscription: Subscription,
}

#[derive(Clone, Default)]
struct TableUiState {
    filter: String,
    page_size: usize,
    selected: Vec<SharedString>,
    hidden_columns: Vec<SharedString>,
    compact: bool,
}

fn held_table_search(
    window_key: impl Into<SharedString>,
    table_state_key: &str,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Entity<TextInput> {
    let window_key = window_key.into();
    let table_state_key = table_state_key.to_owned();
    let owner = view.clone();
    let held = window.use_keyed_state(window_key, cx, |window, cx| {
        let entity = cx.new(|cx| {
            let mut input = TextInput::new(window, cx)
                .label("Search rows")
                .placeholder("Search");
            input.set_disabled(disabled, cx);
            input
        });
        let subscription = cx.subscribe(&entity, move |_, input, event: &InputEvent, cx| {
            if *event == InputEvent::Changed {
                let _ = owner.update(cx, |this, cx| {
                    if !table_interactions_enabled(this, &table_state_key) {
                        return;
                    }
                    // Search is native-local table state, not a submitted value.
                    cx.notify();
                });
            }
        });
        HeldTableSearch {
            entity,
            _subscription: subscription,
        }
    });
    let entity = held.read(cx).entity.clone();
    if entity.read(cx).is_disabled() != disabled {
        entity.update(cx, |input, cx| input.set_disabled(disabled, cx));
    }
    entity
}

pub(crate) fn render_data_table(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let col_labels: Vec<String> = node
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
                                .or_else(|| c.get("name"))
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                        })
                        .unwrap_or_else(|| format!("Column {}", i + 1))
                })
                .collect()
        })
        .filter(|cols: &Vec<String>| !cols.is_empty())
        .unwrap_or_else(|| vec!["Item".into(), "Value".into()]);

    let columns: Vec<Column> = col_labels
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let column = Column::new(format!("col-{i}"), title.clone());
            if disabled { column.unsorted() } else { column }
        })
        .collect();
    let col_count = columns.len();
    let toolbar_columns: Vec<(SharedString, SharedString)> = col_labels
        .iter()
        .enumerate()
        .map(|(index, label)| (format!("col-{index}").into(), label.clone().into()))
        .collect();

    let rows: Vec<Row> = node
        .props
        .get("rows")
        .and_then(Value::as_array)
        .map(|raw_rows| {
            let mut used_keys = BTreeSet::new();
            raw_rows
                .iter()
                .enumerate()
                .map(|(r_idx, r)| {
                    let mut cells: Vec<Cell> = if let Some(arr) = r.as_array() {
                        arr.iter().map(json_to_data_table_cell).collect()
                    } else if let Some(arr) = r.get("cells").and_then(Value::as_array) {
                        arr.iter().map(json_to_data_table_cell).collect()
                    } else {
                        vec![json_to_data_table_cell(r)]
                    };
                    cells.resize(col_count, Cell::Empty);
                    if let Some(row) = r.as_object() {
                        apply_table_row_cells(row, &mut cells);
                    }
                    if prop_bool(node, "paged")
                        && let Some(Cell::Text(status)) = cells.get(1)
                        && !status.is_empty()
                    {
                        let tone = match status.as_ref() {
                            "Live" => Tone::Success,
                            "Review" => Tone::Warning,
                            _ => Tone::Neutral,
                        };
                        cells[1] = Cell::Tag(status.clone(), tone);
                    }
                    let key = stable_table_row_key(r, r_idx, &mut used_keys);
                    Row::new(key, cells)
                })
                .collect()
        })
        .unwrap_or_default();

    let paged = prop_bool(node, "paged");
    if !paged {
        let table_id = SharedString::from(format!("{eid}-table"));
        return div()
            .id((gpui::ElementId::from(table_id.clone()), "scroll"))
            .debug_selector(|| "data-table-scroll".into())
            .w_full()
            .min_w_0()
            .overflow_x_scroll()
            .child(
                DataTable::new(table_id, columns)
                    .rows(rows)
                    .fit_content(true)
                    .disabled(disabled),
            )
            .into_any_element();
    }

    let source_page_size = prop_f64(node, "pageSize")
        .and_then(table_positive_usize)
        .unwrap_or(8);
    let ui = window.use_keyed_state(SharedString::from(format!("{eid}-table-ui")), cx, |_, _| {
        TableUiState {
            page_size: source_page_size,
            ..Default::default()
        }
    });
    let ui_state = ui.read(cx).clone();
    let search = held_table_search(
        SharedString::from(format!("{eid}-search-state")),
        state_key,
        disabled,
        window,
        cx,
        view,
    );
    let filter = ui_state.filter;
    let page_size = ui_state.page_size;
    let selected = ui_state.selected;
    let hidden_columns = ui_state.hidden_columns;
    let filter_column = table_filter_column(node, col_count);
    let primary_filter_column = node.props.get("filterColumn").cloned().unwrap_or(json!(1));
    let filter_options = table_filter_choices(node.props.get("filterOptions"));
    let query = search.read(cx).text().to_owned();
    let compact = ui_state.compact;
    let mut table = DataTable::new(SharedString::from(format!("{eid}-table")), columns)
        .rows(rows)
        .fit_content(true);

    table = table.query(query);
    table = table.density(if compact {
        ely_gpui_component::theme::Density::Compact
    } else {
        ely_gpui_component::theme::Density::Standard
    });
    table = table
        .paged(page_size)
        .selected(selected)
        .hidden(hidden_columns.clone())
        .natural_text_sort(true)
        .disabled(disabled);
    if let Some(footer) = node.props.get("footer").and_then(Value::as_array) {
        let mut footer_cells = vec![Cell::Empty; col_count];
        for (index, value) in footer.iter().enumerate() {
            let Some(cell) = footer_cells.get_mut(index + 3) else {
                break;
            };
            // Primary footer values are caller text, not computed aggregates.
            *cell = Cell::Text(json_to_display_text(value).into());
        }
        table = table.footer_cells(footer_cells);
    }
    let filter_match = filter.trim();
    if let Some(filter_column) = filter_column.filter(|_| !filter_match.is_empty()) {
        table = table.filters(
            [FilterRule {
                column: format!("col-{filter_column}").into(),
                test: TableTest::Contains,
                value: filter_match.to_owned().into(),
            }],
            false,
        );
    } else if !filter_match.is_empty() {
        // Browser rows expose the selection checkbox at cell zero. A nonempty
        // filter at zero, fractional, or absent DOM cell index matches nothing.
        table = table.rows(Vec::<Row>::new());
    }
    let owner = view.clone();
    let selection_ui = ui.clone();
    let event_node_id = node.id.clone();
    let event_type = node.node_type.clone();
    let event_state_key = state_key.to_owned();
    table = table.on_select(move |keys, _, cx| {
        let _ = owner.update(cx, |this, cx| {
            if !table_interactions_enabled(this, &event_state_key) {
                return;
            }
            selection_ui.update(cx, |state, cx| {
                state.selected = keys.to_vec();
                cx.notify();
            });
            emit_table_change(
                this,
                &event_node_id,
                &event_type,
                json!({"action": "select-rows", "count": keys.len()}),
                cx,
            );
        });
    });
    let page_owner = view.clone();
    let page_node_id = node.id.clone();
    let page_type = node.node_type.clone();
    let page_state_key = state_key.to_owned();
    table = table.on_page_change(move |page, page_size, _, cx| {
        let _ = page_owner.update(cx, |this, cx| {
            if !table_interactions_enabled(this, &page_state_key) {
                return;
            }
            emit_table_change(
                this,
                &page_node_id,
                &page_type,
                json!({"action": "page", "page": page, "pageSize": page_size}),
                cx,
            );
        });
    });

    let mut controls = h_stack().w_full().min_w_0().flex_wrap().gap_2();
    controls = controls.child(
        div()
            .debug_selector(|| "data-table-search".into())
            .w(gpui::rems(16.0))
            .min_w_0()
            .max_w_full()
            .child(SearchInput::new(
                (gpui::ElementId::from(eid.clone()), "search"),
                &search,
            )),
    );
    let owner = view.clone();
    let density_ui = ui.clone();
    let density_state_key = state_key.to_owned();
    controls = controls.child(
        Button::new((gpui::ElementId::from(eid.clone()), "density"), "Density")
            .debug_selector(|| "data-table-density".into())
            .disabled(disabled)
            .on_click(move |_, _, cx| {
                let _ = owner.update(cx, |this, cx| {
                    if !table_interactions_enabled(this, &density_state_key) {
                        return;
                    }
                    let next = !density_ui.read(cx).compact;
                    // Primary density is a local visual toggle, with no changed event.
                    density_ui.update(cx, |state, cx| {
                        state.compact = next;
                        cx.notify();
                    });
                    cx.notify();
                });
            }),
    );
    let mut choices = vec![Choice::new("", "All statuses")];
    choices.extend(filter_options);
    let owner = view.clone();
    let filter_ui = ui.clone();
    let event_node_id = node.id.clone();
    let event_type = node.node_type.clone();
    let event_state_key = state_key.to_owned();
    controls = controls.child(
        div()
            .debug_selector(|| "data-table-status-filter".into())
            .min_w_0()
            .max_w_full()
            .child(
                Select::new(
                    (gpui::ElementId::from(eid.clone()), "status-filter"),
                    choices,
                )
                .label("Status")
                .selected(filter)
                .disabled(disabled)
                .on_change(move |value, _, cx| {
                    let _ = owner.update(cx, |this, cx| {
                        if !table_interactions_enabled(this, &event_state_key) {
                            return;
                        }
                        let value = value.to_string();
                        filter_ui.update(cx, |state, cx| {
                            state.filter = value.clone();
                            cx.notify();
                        });
                        emit_table_change(
                            this,
                            &event_node_id,
                            &event_type,
                            json!({
                                "action": "filter",
                                "column": primary_filter_column,
                                "value": value,
                            }),
                            cx,
                        );
                    });
                }),
            ),
    );
    let owner = view.clone();
    let page_size_ui = ui.clone();
    let page_size_state_key = state_key.to_owned();
    controls = controls.child(
        div()
            .debug_selector(|| "data-table-page-size".into())
            .min_w_0()
            .max_w_full()
            .child(
                Select::new(
                    (gpui::ElementId::from(eid.clone()), "page-size"),
                    [
                        Choice::new("8", "8"),
                        Choice::new("16", "16"),
                        Choice::new("24", "24"),
                    ],
                )
                .label("Rows per page")
                .selected(page_size.to_string())
                .disabled(disabled)
                .on_change(move |value, _, cx| {
                    let Ok(size) = value.parse::<usize>() else {
                        return;
                    };
                    let _ = owner.update(cx, |this, cx| {
                        if !table_interactions_enabled(this, &page_size_state_key) {
                            return;
                        }
                        // Page size is primary-local table state, not an SDUI change event.
                        page_size_ui.update(cx, |state, cx| {
                            state.page_size = size;
                            cx.notify();
                        });
                        cx.notify();
                    });
                }),
            ),
    );
    let owner = view.clone();
    let hidden_columns_ui = ui.clone();
    let hidden_state_key = state_key.to_owned();
    controls = controls.child(
        TableToolbar::new((gpui::ElementId::from(eid.clone()), "columns"))
            .columns(toolbar_columns, hidden_columns, move |hidden, _, cx| {
                let _ = owner.update(cx, |this, cx| {
                    if !table_interactions_enabled(this, &hidden_state_key) {
                        return;
                    }
                    hidden_columns_ui.update(cx, |state, cx| {
                        state.hidden_columns = hidden.to_vec();
                        cx.notify();
                    });
                    cx.notify();
                });
            })
            .disabled(disabled),
    );

    v_stack()
        .w_full()
        .gap_2()
        .child(controls)
        .child(
            div()
                .debug_selector(|| "data-table-paged".into())
                .child(table),
        )
        .into_any_element()
}

/// Emits the primary `ely:change` contract without treating table-local state
/// as the node's submitted value.
fn emit_table_change(
    view: &mut CatalogueView,
    node_id: &str,
    component_type: &str,
    value: Value,
    cx: &mut Context<CatalogueView>,
) {
    if !table_interactions_enabled(view, node_id) {
        return;
    }
    view.push_event(CatalogueEvent {
        node_id: node_id.to_owned(),
        component_type: component_type.to_owned(),
        event: "ely:change".into(),
        value: value.clone(),
    });
    view.dispatch_actions(node_id, "ely:change", &value, cx);
    cx.notify();
}

fn table_positive_usize(value: f64) -> Option<usize> {
    if !value.is_finite() || value <= 0. {
        return None;
    }
    // Float-to-integer conversion is bounded before the cast. Fractions retain
    // the primary integer conversion and then gain the native table minimum.
    let value = value.trunc().min(usize::MAX as f64) as usize;
    Some(value.max(1))
}

fn table_interactions_enabled(view: &CatalogueView, state_key: &str) -> bool {
    let key = view.control_key(state_key);
    view.screen
        .as_ref()
        .and_then(|screen| runtime::find_node(&screen.root, &key))
        .is_some_and(|node| !view.control_is_disabled(node, &key))
}

fn table_filter_column(node: &ScreenNode, col_count: usize) -> Option<usize> {
    let raw = prop_f64(node, "filterColumn")
        .filter(|column| column.is_finite())
        // The primary non-paged toolbar filters the Status column.
        .unwrap_or(1.);
    // The primary paged template has a selection cell before data cells.
    (raw.fract() == 0. && (1.0..=col_count as f64).contains(&raw)).then(|| raw as usize - 1)
}

fn table_filter_choices(values: Option<&Value>) -> Vec<Choice> {
    values
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| {
            value
                .as_str()
                .map(|value| Choice::new(value, value))
                .or_else(|| {
                    let value = value.as_object()?;
                    let label = value
                        .get("label")
                        .or_else(|| value.get("title"))
                        .or_else(|| value.get("value"))
                        .and_then(Value::as_str)?;
                    let key = value
                        .get("value")
                        .or_else(|| value.get("id"))
                        .or_else(|| value.get("label"))
                        .and_then(Value::as_str)
                        .unwrap_or(label);
                    Some(Choice::new(key.to_owned(), label.to_owned()))
                })
        })
        .collect()
}

fn stable_table_row_key(row: &Value, index: usize, used: &mut BTreeSet<String>) -> String {
    let raw = row
        .get("key")
        .or_else(|| row.get("id"))
        .or_else(|| row.get("value"))
        .and_then(|value| {
            value
                .as_str()
                .map(ToOwned::to_owned)
                .or_else(|| value.as_i64().map(|value| value.to_string()))
        })
        .or_else(|| {
            row.get("cells")
                .and_then(Value::as_array)
                .and_then(|cells| cells.first())
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .filter(|key| !key.is_empty())
        .unwrap_or_else(|| format!("row-{index}"));
    if used.insert(raw.clone()) {
        raw
    } else {
        let mut collision = 0usize;
        loop {
            let key = if collision == 0 {
                format!("{raw}-{index}")
            } else {
                format!("{raw}-{index}-{collision}")
            };
            if used.insert(key.clone()) {
                return key;
            }
            collision = collision.saturating_add(1);
        }
    }
}

fn apply_table_row_cells(row: &serde_json::Map<String, Value>, cells: &mut [Cell]) {
    if let (Some(initials), Some(name)) = (
        row.get("initials").and_then(Value::as_str),
        row.get("cells")
            .and_then(Value::as_array)
            .and_then(|cells| cells.first())
            .map(json_to_display_text),
    ) && !initials.is_empty()
        && !name.is_empty()
    {
        cells[0] = Cell::PersonWithInitials {
            name: name.into(),
            initials: initials.into(),
        };
    }
    if let Some(tone) = row.get("growthTone").and_then(Value::as_str)
        && let Some(Cell::Text(value)) = cells.get(4)
    {
        cells[4] = Cell::Tag(value.clone(), data_tone(Some(tone)));
    }
    if let Some(points) = row.get("trend").and_then(Value::as_str) {
        if let Some(points) = table_svg_coordinates(points)
            && !points.is_empty()
            && cells.len() > 5
        {
            cells[5] = Cell::SvgCoordinateSpark(points);
        }
    }
    if let Some(quota) = row.get("quota").and_then(value_to_f64)
        && quota.is_finite()
        && quota != 0.
        && cells.len() > 6
    {
        cells[6] = Cell::ProgressPercent(quota);
    }
}

fn table_svg_coordinates(points: &str) -> Option<Vec<(f32, f32)>> {
    let values: Vec<f32> = points
        .split(|character: char| character == ',' || character.is_whitespace())
        .filter(|token| !token.is_empty())
        .map(str::parse::<f32>)
        .collect::<Result<_, _>>()
        .ok()?;
    if values.len() % 2 != 0 || values.iter().any(|value| !value.is_finite()) {
        return None;
    }
    Some(
        values
            .chunks_exact(2)
            .map(|pair| (pair[0], pair[1]))
            .collect(),
    )
}

fn json_to_display_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(value) => value.clone(),
        Value::Number(value) => value.to_string(),
        Value::Bool(value) => value.to_string(),
        Value::Object(values) => values
            .get("label")
            .or_else(|| values.get("text"))
            .or_else(|| values.get("value"))
            .map(json_to_display_text)
            .unwrap_or_default(),
        Value::Array(values) => format!("{} items", values.len()),
    }
}

pub(super) fn render_data_table_static(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let labels = node
        .props
        .get("columns")
        .and_then(Value::as_array)
        .map(|columns| {
            columns
                .iter()
                .enumerate()
                .map(|(index, column)| {
                    column
                        .as_str()
                        .map(ToOwned::to_owned)
                        .or_else(|| {
                            column
                                .get("label")
                                .or_else(|| column.get("title"))
                                .or_else(|| column.get("name"))
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                        })
                        .unwrap_or_else(|| format!("Column {}", index + 1))
                })
                .collect::<Vec<_>>()
        })
        .filter(|columns| !columns.is_empty())
        .unwrap_or_else(|| vec!["Item".into(), "Value".into()]);
    let count = labels.len();
    let columns = labels
        .iter()
        .enumerate()
        .map(|(index, label)| Column::new(format!("col-{index}"), label.clone()))
        .collect::<Vec<_>>();
    let rows = node
        .props
        .get("rows")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .enumerate()
                .map(|(index, row)| {
                    let mut cells = row
                        .get("cells")
                        .and_then(Value::as_array)
                        .or_else(|| row.as_array())
                        .map(|cells| cells.iter().map(json_to_cell).collect::<Vec<_>>())
                        .unwrap_or_else(|| vec![json_to_cell(row)]);
                    cells.resize(count, Cell::Empty);
                    Row::new(format!("row-{index}"), cells)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    DataTable::new(SharedString::from(format!("{eid}-table")), columns)
        .rows(rows)
        .disabled(prop_bool(node, "disabled") || prop_bool(node, "readonly"))
        .into_any_element()
}

fn json_to_cell(v: &Value) -> Cell {
    match v {
        Value::Null => Cell::Empty,
        Value::String(s) => Cell::Text(s.clone().into()),
        Value::Number(n) => n
            .as_f64()
            .filter(|f| f.is_finite())
            .map(Cell::Number)
            .unwrap_or_else(|| Cell::Text(n.to_string().into())),
        Value::Bool(b) => Cell::Tag(
            if *b { "true" } else { "false" }.into(),
            if *b { Tone::Success } else { Tone::Neutral },
        ),
        Value::Object(map) => {
            let label = map
                .get("label")
                .or_else(|| map.get("text"))
                .or_else(|| map.get("value"))
                .and_then(Value::as_str)
                .unwrap_or("");
            Cell::Text(label.to_owned().into())
        }
        Value::Array(arr) => Cell::Text(format!("{} items", arr.len()).into()),
    }
}

/// DataTable cells follow the primary string renderer. In particular, JSON
/// numbers keep their caller-written decimal representation instead of the
/// native table's default whole-number formatting.
fn json_to_data_table_cell(v: &Value) -> Cell {
    match v {
        Value::Number(number) => Cell::Text(number.to_string().into()),
        _ => json_to_cell(v),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_svg_coordinates_preserve_pairs_and_reject_invalid_paths() {
        assert_eq!(
            table_svg_coordinates("0,0,80,20"),
            Some(vec![(0., 0.), (80., 20.)])
        );
        assert_eq!(
            table_svg_coordinates("1.5,19 17,4.25"),
            Some(vec![(1.5, 19.), (17., 4.25)])
        );
        for invalid in ["0,0 broken 80,20", "0,0,80", "0,NaN 80,20", "0,0 1e100,20"] {
            assert_eq!(table_svg_coordinates(invalid), None, "{invalid}");
        }
        assert_eq!(table_svg_coordinates(""), Some(Vec::new()));
    }

    #[test]
    fn table_page_size_handles_fractional_and_extreme_values() {
        assert_eq!(table_positive_usize(0.01), Some(1));
        assert_eq!(table_positive_usize(16.9), Some(16));
        assert_eq!(table_positive_usize(f64::MAX), Some(usize::MAX));
        for invalid in [0., -1., f64::NAN, f64::INFINITY] {
            assert_eq!(table_positive_usize(invalid), None);
        }
    }
}
