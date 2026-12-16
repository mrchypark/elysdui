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
        "project/SubtaskList"
            | "shell/DockBadge"
            | "shell/MultiWindow Manager"
            | "shell/NativeMenu"
            | "shell/SystemNotification"
            | "shell/WindowDragRegion"
            | "shell/WindowResizeBorder"
            | "tables/AggregationFooter"
            | "tables/CellRenderer"
            | "tables/ColumnVisibility"
            | "tables/ConditionalFormatting"
            | "tables/FilterBuilder"
            | "tables/RowSelection"
            | "tables/SortBuilder"
            | "tables/Sparkline"
            | "tables/TableDensity"
            | "tables/TableToolbar"
            | "tables/ColumnPinning"
            | "tables/RowExpansion"
            | "tables/RowGrouping"
            | "tables/VirtualTable"
            | "theme/Ink"
            | "theme/Surfaces"
            | "theme/Signals"
            | "theme/Motion"
            | "theme/Platform Style"
            | "theme/Type"
            | "tooling/ComponentGallery"
            | "tooling/IconBrowser"
            | "tooling/InspectorOverlay"
            | "tooling/PlaygroundPanel"
            | "tooling/ScreenshotTest Harness"
            | "typography/LineClamp"
            | "typography/Truncate"
    ) {
        return None;
    }
    let disabled = prop_disabled(node);
    let table_disabled = view_state.control_is_disabled(node, state_key);
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();
    let id = gpui::ElementId::from(eid.clone());

    let el: AnyElement = match kind {
        // ---------------- project ----------------
        "project/SubtaskList" => {
            let disabled = prop_disabled(node);
            let mut seen = BTreeSet::new();
            let mut tasks: Vec<Task> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, it)| {
                    let raw_key =
                        obj_str(&it, &["value", "id"]).unwrap_or_else(|| format!("task-{ix}"));
                    let key = if seen.insert(raw_key.clone()) {
                        raw_key
                    } else {
                        let d = format!("{raw_key}-{ix}");
                        seen.insert(d.clone());
                        d
                    };
                    let title = obj_str(&it, &["label", "title"])
                        .unwrap_or_else(|| format!("Subtask {}", ix + 1));
                    let done = obj_bool(&it, "done");
                    Task::new(key, title)
                        .status(if done { Status::Done } else { Status::Todo })
                        .priority(Priority::None)
                })
                .collect();
            if tasks.is_empty() {
                tasks.push(Task::new(
                    "subtask-0",
                    non_empty_or(&best_title(node), "Subtask"),
                ));
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let v2 = view.clone();
            let sk2 = sk.clone();
            let nt2 = ntype.clone();
            TaskList::new(id, tasks)
                .disabled(disabled)
                .on_toggle(move |k, done, _, cx| {
                    emit_event(
                        &v1,
                        &sk1,
                        &nt1,
                        "change",
                        json!({ "key": k.to_string(), "done": done }),
                        cx,
                    );
                })
                .on_open(move |k, _, cx| {
                    emit_event(&v2, &sk2, &nt2, "ely:action", json!(k.to_string()), cx);
                })
                .into_any_element()
        }

        // ---------------- shell ----------------
        "shell/DockBadge" => {
            let count = prop_f64(node, "value")
                .or_else(|| prop_f64(node, "badge"))
                .filter(|v| v.is_finite() && *v >= 0.0)
                .unwrap_or(3.0) as usize;
            CountBadge::new(id, count)
                .over(
                    Well::new().child(
                        div()
                            .p_2()
                            .child(Icon::new(IconName::AppWindow).size(IconSize::Lg)),
                    ),
                )
                .into_any_element()
        }

        "shell/MultiWindow Manager" => {
            let items = extract_item_objects(node);
            let mut tb = TabBar::new((id.clone(), "tabs"));
            if items.is_empty() {
                tb = tb
                    .tab(WindowTab::new("win-1", "Workspace").icon(IconName::AppWindow))
                    .tab(WindowTab::new("win-2", "Inspector").icon(IconName::PanelRight))
                    .selected("win-1");
            } else {
                for (ix, it) in items.iter().enumerate() {
                    let wid = obj_str(&it, &["value", "id"]).unwrap_or_else(|| format!("win-{ix}"));
                    let wtitle = obj_str(&it, &["label", "title"])
                        .unwrap_or_else(|| format!("Window {}", ix + 1));
                    tb = tb.tab(WindowTab::new(wid, wtitle));
                }
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            v_stack()
                .gap_2()
                .child(tb.on_select(move |wid, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(wid.to_string()), cx);
                }))
                .child(WindowControls::new((id, "wc")).platform(cx.theme().platform))
                .into_any_element()
        }

        "shell/NativeMenu" => {
            let notes = extract_string_list(node, "sourceNotes");
            let mut col = v_stack().gap_1();
            if notes.is_empty() {
                col = col.child(ListItem::new((id, "nm-0"), "Native application menu"));
            } else {
                for (ix, note) in notes.into_iter().enumerate() {
                    col = col.child(ListItem::new(
                        SharedString::from(format!("{eid}-nm-{ix}")),
                        note,
                    ));
                }
            }
            col.into_any_element()
        }

        "shell/SystemNotification" => {
            let title = non_empty_or(&best_title(node), "Notification");
            let body = best_body(node)
                .or_else(|| prop_str(node, "sourceNote"))
                .unwrap_or_else(|| "System notification preview".into());
            Notification::new(id, IconName::Bell, title)
                .body(body)
                .unread(true)
                .into_any_element()
        }

        "shell/WindowDragRegion" => {
            let lbl = non_empty_or(&best_label(node), "Window title");
            v_stack()
                .gap_1()
                .child(
                    TitleBar::new((id.clone(), "tb"))
                        .title(lbl)
                        .platform(cx.theme().platform),
                )
                .child(
                    drag_region((id, "drag"), window, cx)
                        .h(px(28.))
                        .w_full()
                        .flex()
                        .items_center()
                        .px_2()
                        .child(Caption::new("Drag region")),
                )
                .into_any_element()
        }

        "shell/WindowResizeBorder" => {
            let note = prop_str(node, "sourceNote")
                .or_else(|| best_body(node))
                .unwrap_or_else(|| "Window resize border".into());
            ResizeBorder::new()
                .child(Well::new().child(div().p_3().child(Caption::new(note))))
                .into_any_element()
        }

        // ---------------- tables ----------------
        "tables/AggregationFooter"
        | "tables/CellRenderer"
        | "tables/ColumnVisibility"
        | "tables/ConditionalFormatting"
        | "tables/FilterBuilder"
        | "tables/RowSelection"
        | "tables/SortBuilder"
        | "tables/Sparkline"
        | "tables/TableDensity"
        | "tables/TableToolbar" => {
            render_semantic_data_table(node, id, &sk, view_state, table_disabled, window, cx, view)
        }

        "tables/ColumnPinning" => {
            let col_labels = extract_table_columns(node);
            let col_count = col_labels.len();
            let columns: Vec<Column> = col_labels
                .into_iter()
                .enumerate()
                .map(|(i, title)| {
                    let c = Column::new(format!("col-{i}"), title);
                    if i == 0 {
                        c.width(rems(8.0)).pinned()
                    } else {
                        c
                    }
                })
                .collect();
            let rows = extract_table_rows(node, col_count);
            DataTable::new(id, columns)
                .rows(rows)
                .disabled(table_disabled)
                .into_any_element()
        }

        "tables/RowExpansion" => {
            let col_labels = extract_table_columns(node);
            let col_count = col_labels.len();
            let columns: Vec<Column> = col_labels
                .into_iter()
                .enumerate()
                .map(|(i, title)| Column::new(format!("col-{i}"), title))
                .collect();
            let rows = extract_table_rows(node, col_count);
            DataTable::new(id, columns)
                .rows(rows)
                .disabled(table_disabled)
                .detail(|row_key, _, _| {
                    div()
                        .p_2()
                        .child(Caption::new(format!("Details for {row_key}")))
                        .into_any_element()
                })
                .into_any_element()
        }

        "tables/RowGrouping" => {
            let col_labels = extract_table_columns(node);
            let col_count = col_labels.len();
            let columns: Vec<Column> = col_labels
                .into_iter()
                .enumerate()
                .map(|(i, title)| Column::new(format!("col-{i}"), title))
                .collect();
            let mut rows = Vec::new();
            for (gix, grp) in arr_objs(node, "groups").iter().enumerate() {
                if let Some(g_rows) = grp.get("rows").and_then(Value::as_array) {
                    for (rix, r) in g_rows.iter().enumerate() {
                        let cells = table_row_cells(r, col_count);
                        rows.push(Row::new(format!("g{gix}-r{rix}"), cells));
                    }
                }
            }
            if rows.is_empty() {
                rows = extract_table_rows(node, col_count);
            }
            let group_key = if col_count > 2 { "col-2" } else { "col-0" };
            DataTable::new(id, columns)
                .rows(rows)
                .group_by(group_key)
                .disabled(table_disabled)
                .into_any_element()
        }

        "tables/VirtualTable" => {
            let col_labels = extract_table_columns(node);
            let col_count = col_labels.len();
            let columns: Vec<Column> = col_labels
                .into_iter()
                .enumerate()
                .map(|(i, title)| Column::new(format!("col-{i}"), title))
                .collect();
            let rows = extract_table_rows(node, col_count);
            DataTable::new(id, columns)
                .rows(rows)
                .virtualized()
                .disabled(table_disabled)
                .w_full()
                .h((window.rem_size() * 10.).max(px(240.)))
                .into_any_element()
        }

        // ---------------- theme ----------------
        "theme/Ink" | "theme/Surfaces" | "theme/Signals" => {
            let items = extract_item_objects(node);
            let theme = cx.theme();
            let mut grid = SimpleGrid::new(id, px(140.), px(8.));
            if items.is_empty() {
                grid = grid.child(Badge::new("Theme tokens"));
            } else {
                for it in items {
                    let lbl = obj_str(&it, &["label"]).unwrap_or_else(|| "token".into());
                    let hex = obj_str(&it, &["color"]).unwrap_or_else(|| "#3772BB".into());
                    let c = parse_hsla(&hex, theme.colors.accent);
                    grid = grid.child(
                        Well::new().child(
                            h_stack()
                                .gap_2()
                                .p_2()
                                .items_center()
                                .child(
                                    div()
                                        .size(px(20.))
                                        .rounded(theme.radius(Radius::Sm))
                                        .border_1()
                                        .border_color(theme.colors.border)
                                        .bg(c),
                                )
                                .child(Label::new(lbl)),
                        ),
                    );
                }
            }
            grid.into_any_element()
        }

        "theme/Motion" => {
            let mut col = v_stack().gap_2();
            col = col.child(
                h_stack()
                    .gap_2()
                    .items_center()
                    .child(
                        Pulse::new((id.clone(), "pulse"))
                            .size(px(12.))
                            .rounded(px(6.))
                            .bg(cx.theme().colors.accent),
                    )
                    .child(div().flex_1().child(ProgressBar::new((id, "pb"), 0.65))),
            );
            for it in extract_item_objects(node) {
                let lbl = obj_str(&it, &["label"]).unwrap_or_else(|| "Curve".into());
                let val = obj_str(&it, &["value"]).unwrap_or_default();
                col = col.child(
                    h_stack()
                        .justify_between()
                        .child(Label::new(lbl))
                        .child(Code::new(val)),
                );
            }
            col.into_any_element()
        }

        "theme/Platform Style" => {
            let disabled = prop_disabled(node);
            let cur = view_state.value(&sk).and_then(Value::as_str).unwrap_or(
                match cx.theme().platform {
                    Platform::Mac => "mac",
                    Platform::Windows => "windows",
                    Platform::Linux => "linux",
                },
            );
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let seg = SegmentedControl::new((id, "plat"), cur.to_owned())
                .segment("mac", "macOS", None)
                .segment("windows", "Windows", None)
                .segment("linux", "Linux", None)
                .disabled(disabled)
                .on_change(move |p, _, cx| {
                    if disabled {
                        return;
                    }
                    emit_event(&v1, &sk1, &nt1, "change", json!(p.to_string()), cx);
                });
            let mut list = v_stack().gap_1();
            for (ix, it) in extract_item_objects(node).iter().enumerate() {
                let lbl = obj_str(it, &["label"]).unwrap_or_else(|| format!("File {ix}"));
                let icon = icon_by_name(obj_str(it, &["icon"]).as_deref(), IconName::File);
                list = list.child(
                    ListItem::new(SharedString::from(format!("{eid}-ps-{ix}")), lbl)
                        .leading(Icon::new(icon).size(IconSize::Sm)),
                );
            }
            v_stack().gap_2().child(seg).child(list).into_any_element()
        }

        "theme/Type" => {
            let items = extract_item_objects(node);
            let mut col = v_stack().gap_2();
            if items.is_empty() {
                col = col
                    .child(Heading::h2("Type scale"))
                    .child(Paragraph::new("Body"));
            } else {
                for it in items {
                    let txt =
                        obj_str(&it, &["content", "label"]).unwrap_or_else(|| "Sample".into());
                    let sz = obj_str(&it, &["size"]).unwrap_or_default();
                    let el = match sz.as_str() {
                        "display" | "heading" => Heading::h2(txt).into_any_element(),
                        "title" => Title::new(txt).into_any_element(),
                        "subtitle" => Subtitle::new(txt).into_any_element(),
                        "caption" => Caption::new(txt).into_any_element(),
                        _ => Label::new(txt).into_any_element(),
                    };
                    col = col.child(el);
                }
            }
            col.into_any_element()
        }

        // ---------------- tooling ----------------
        "tooling/ComponentGallery" => {
            let items = extract_item_objects(node);
            let mut grid = SimpleGrid::new(id, px(160.), px(8.));
            if items.is_empty() {
                grid = grid.child(Card::new().header(CardHeader::new("Gallery")));
            } else {
                for (ix, it) in items.iter().enumerate() {
                    let lbl = obj_str(it, &["label"]).unwrap_or_else(|| format!("Section {ix}"));
                    let url = obj_str(it, &["url"]).unwrap_or_default();
                    grid = grid.child(
                        Card::new()
                            .header(CardHeader::new(lbl))
                            .child(div().p_2().child(Caption::new(url))),
                    );
                }
            }
            grid.into_any_element()
        }

        "tooling/IconBrowser" => {
            let search_in = held_input(
                SharedString::from(format!("{eid}-ib-search")),
                "",
                &prop_str(node, "placeholder").unwrap_or_else(|| "Filter icons".into()),
                None,
                disabled,
                view_state,
                &format!("{sk}:search"),
                &ntype,
                window,
                cx,
                view,
            );
            let query = search_in.read(cx).text().to_ascii_lowercase();
            let names: Vec<String> = {
                let raw = extract_string_list(node, "icons");
                if raw.is_empty() {
                    IconName::ALL
                        .iter()
                        .take(24)
                        .map(|i| i.name().to_owned())
                        .collect()
                } else {
                    raw
                }
            };
            let mut grid = SimpleGrid::new((id, "grid"), px(48.), px(6.));
            for (ix, name) in names
                .into_iter()
                .filter(|n| query.is_empty() || n.to_ascii_lowercase().contains(&query))
                .enumerate()
            {
                let icon = icon_by_name(Some(&name), IconName::Circle);
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                grid = grid.child(
                    Button::new(SharedString::from(format!("{eid}-ib-{ix}")), "")
                        .aria_label(name.clone())
                        .disabled(disabled)
                        .debug_selector({
                            let selector = format!("icon-browser-{sk}-{ix}");
                            move || selector
                        })
                        .icon(icon)
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(move |_, _, cx| {
                            emit_event(&v1, &sk1, &nt1, "change", json!(name), cx);
                        }),
                );
            }
            v_stack()
                .gap_2()
                .child(Input::new(&search_in))
                .child(grid)
                .into_any_element()
        }

        "tooling/InspectorOverlay" => {
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let body = best_body(node).unwrap_or_else(|| "Measured element".into());
            Measure::new((id, "meas"), move |bounds, _, cx| {
                let _ = (&v1, &sk1, &nt1, bounds, cx);
            })
            .child(
                Well::new().child(
                    h_stack()
                        .justify_between()
                        .items_center()
                        .p_3()
                        .child(Label::new(body))
                        .child(Badge::new("Inspected").tone(Tone::Accent)),
                ),
            )
            .into_any_element()
        }

        "tooling/PlaygroundPanel" => {
            let first_pg = arr_objs(node, "playgrounds").into_iter().next();
            let mut knobs: Vec<PlayKnob> = Vec::new();
            let mut seen_names = BTreeSet::new();
            let mut toggle_names = BTreeSet::new();
            let mut choice_names = BTreeSet::new();
            let mut number_names = BTreeSet::new();
            if let Some(raw_knobs) = first_pg
                .as_ref()
                .and_then(|pg| pg.get("knobs"))
                .or_else(|| node.props.get("knobs"))
                .and_then(Value::as_array)
            {
                for (ix, kv) in raw_knobs.iter().enumerate() {
                    let Some(k) = kv.as_object() else { continue };
                    let raw_name = obj_str(k, &["name"]).unwrap_or_else(|| format!("knob_{ix}"));
                    let mut kname = raw_name.clone();
                    let mut suffix = ix;
                    while !seen_names.insert(kname.clone()) {
                        kname = format!("{raw_name}_{suffix}");
                        suffix += 1;
                    }
                    match obj_str(k, &["type"]).unwrap_or_default().as_str() {
                        "toggle" => {
                            toggle_names.insert(kname.clone());
                            knobs.push(PlayKnob::Toggle(kname.into(), obj_bool(k, "value")));
                        }
                        "number" => {
                            number_names.insert(kname.clone());
                            let min = finite_or(obj_f64(k, "min").unwrap_or(0.0), 0.0);
                            let raw_max = finite_or(obj_f64(k, "max").unwrap_or(1.0), 1.0);
                            let max = if raw_max > min { raw_max } else { min + 1.0 };
                            let step = obj_f64(k, "step")
                                .filter(|s| s.is_finite() && *s > 0.0)
                                .unwrap_or(0.1);
                            let val =
                                finite_or(obj_f64(k, "value").unwrap_or(min), min).clamp(min, max);
                            knobs.push(PlayKnob::Number(kname.into(), val, (min, max), step));
                        }
                        _ => {
                            let mut selected = 0;
                            let mut opts: Vec<SharedString> = k
                                .get("options")
                                .and_then(Value::as_array)
                                .map(|arr| {
                                    let mut options = Vec::new();
                                    for o in arr {
                                        if let Some(option) = o
                                            .as_object()
                                            .and_then(|m| obj_str(m, &["label", "value"]))
                                        {
                                            if o.get("selected")
                                                .and_then(Value::as_bool)
                                                .unwrap_or(false)
                                            {
                                                selected = options.len();
                                            }
                                            options.push(option.into());
                                        }
                                    }
                                    options
                                })
                                .unwrap_or_default();
                            if opts.is_empty() {
                                opts.push("Default".into());
                                selected = 0;
                            }
                            choice_names.insert(kname.clone());
                            knobs.push(PlayKnob::Choice(kname.into(), opts, selected));
                        }
                    }
                }
            }
            if knobs.is_empty() {
                toggle_names.insert("disabled".into());
                knobs.push(PlayKnob::Toggle("disabled".into(), false));
            }
            let preview_label = prop_str(node, "previewLabel").unwrap_or_else(|| "Preview".into());
            let preview_id = id.clone();
            let event_view = view.clone();
            let event_key = sk.clone();
            let event_type = ntype.clone();
            div()
                .id(eid.clone())
                .role(Role::Group)
                .aria_label("Playground panel")
                .child(
                    Playground::new(id, knobs, move |settings, _, _| {
                        let variant = if choice_names.contains("variant") {
                            match settings.picked("variant").to_ascii_lowercase().as_str() {
                                "secondary" => ButtonVariant::Secondary,
                                "outline" => ButtonVariant::Outline,
                                "ghost" => ButtonVariant::Ghost,
                                "danger" => ButtonVariant::Danger,
                                _ => ButtonVariant::Primary,
                            }
                        } else {
                            ButtonVariant::Primary
                        };
                        let size = if choice_names.contains("size") {
                            match settings.picked("size").to_ascii_lowercase().as_str() {
                                "sm" | "small" => ControlSize::Sm,
                                "lg" | "large" => ControlSize::Lg,
                                _ => ControlSize::Md,
                            }
                        } else {
                            ControlSize::Md
                        };
                        let preview_disabled = disabled
                            || (toggle_names.contains("disabled") && settings.on("disabled"));
                        let loading = toggle_names.contains("loading") && settings.on("loading");
                        let settings_value = serde_json::Map::from_iter(
                            toggle_names
                                .iter()
                                .map(|name| (name.clone(), Value::Bool(settings.on(name))))
                                .chain(choice_names.iter().map(|name| {
                                    (
                                        name.clone(),
                                        Value::String(settings.picked(name).to_string()),
                                    )
                                }))
                                .chain(
                                    number_names
                                        .iter()
                                        .map(|name| (name.clone(), json!(settings.number(name)))),
                                ),
                        );
                        let event_view = event_view.clone();
                        let event_key = event_key.clone();
                        let event_type = event_type.clone();
                        Button::new((preview_id.clone(), "preview"), preview_label.clone())
                            .debug_selector(|| "playground-preview".into())
                            .variant(variant)
                            .size(size)
                            .loading(loading)
                            .disabled(preview_disabled)
                            .on_click(move |_, _, cx| {
                                emit_event(
                                    &event_view,
                                    &event_key,
                                    &event_type,
                                    "ely:action",
                                    json!({ "action": "preview", "settings": settings_value }),
                                    cx,
                                );
                            })
                            .into_any_element()
                    })
                    .disabled(disabled),
                )
                .into_any_element()
        }

        "tooling/ScreenshotTest Harness" => {
            let cmd = prop_str(node, "command")
                .unwrap_or_else(|| "cargo test --package elysdui-gpui".into());
            let lbl = prop_str(node, "actionLabel").unwrap_or_else(|| "Capture".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            v_stack()
                .gap_2()
                .child(
                    CommandBlock::new(
                        (id.clone(), "cmd"),
                        "~",
                        cmd,
                        best_body(node).unwrap_or_default(),
                        CommandState::Done {
                            code: 0,
                            took: Duration::from_millis(12),
                        },
                    )
                    .disabled(disabled),
                )
                .child(
                    Button::new((id, "cap"), lbl)
                        .debug_selector(|| "screenshot-harness-capture".into())
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            if disabled {
                                return;
                            }
                            emit_event(&v1, &sk1, &nt1, "ely:action", json!("capture"), cx);
                        }),
                )
                .into_any_element()
        }

        // ---------------- typography ----------------
        "typography/LineClamp" => {
            let val = prop_str(node, "value").unwrap_or_else(|| "Clamped text".into());
            let w = prop_f64(node, "width").unwrap_or(320.0).clamp(80.0, 960.0) as f32;
            div()
                .w(px(w))
                .max_w_full()
                .child(EllipsisTooltip::new(id, val))
                .into_any_element()
        }

        "typography/Truncate" => {
            let val = prop_str(node, "value").unwrap_or_else(|| "Truncated text".into());
            let before = prop_str(node, "before").unwrap_or_default();
            let w = prop_f64(node, "width").unwrap_or(240.0).clamp(80.0, 960.0) as f32;
            let mut row = h_stack().w(px(w)).max_w_full().gap_2().items_center();
            if !before.is_empty() {
                row = row.child(Badge::new(before));
            }
            row.child(div().flex_1().min_w_0().child(Ellipsis::new(val)))
                .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
