use super::*;

pub(super) fn render_rendering_settings(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    _view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    let disabled = prop_disabled(node);
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();

    match kind {
        "rendering/RenderSurface" => Some(crate::catalogue::render_surface::render(
            node,
            eid,
            state_key,
            _view_state,
            window,
            cx,
            view,
        )),
        "settings/SettingsLayout"
        | "settings/AccentColorPicker"
        | "settings/AdvancedSettings"
        | "settings/DensitySelector"
        | "settings/DeveloperMode Toggle"
        | "settings/FontSizeControl"
        | "settings/KeyboardShortcutsList"
        | "settings/NotificationSettings"
        | "settings/PrivacySettings"
        | "settings/ProxySettings"
        | "settings/ResetToDefault"
        | "settings/SettingsRow"
        | "settings/SettingsSearch"
        | "settings/SettingsSection"
        | "settings/StartupSettings"
        | "settings/StorageSettings"
        | "settings/ThemeSelector" => {
            let raw_items = extract_item_objects(node);
            let sections_data: Vec<(
                String,
                String,
                IconName,
                Vec<serde_json::Map<String, Value>>,
            )> = if raw_items.is_empty() {
                vec![(
                    "general".into(),
                    non_empty_or(&best_title(node), "General"),
                    IconName::Settings,
                    Vec::new(),
                )]
            } else {
                raw_items
                    .into_iter()
                    .enumerate()
                    .map(|(ix, item)| {
                        let name = item
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Section")
                            .to_owned();
                        let key = item
                            .get("value")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .unwrap_or_else(|| format!("sec-{ix}"));
                        let icon = parse_icon(
                            item.get("icon").and_then(Value::as_str),
                            IconName::Settings,
                        );
                        let fields = item
                            .get("fields")
                            .and_then(Value::as_array)
                            .map(|a| a.iter().filter_map(|v| v.as_object().cloned()).collect())
                            .unwrap_or_default();
                        (key, name, icon, fields)
                    })
                    .collect()
            };
            let default_key = sections_data[0].0.clone();
            let search_entries: Vec<SettingEntry> = sections_data
                .iter()
                .flat_map(|(_, section, _, fields)| {
                    fields.iter().map(move |field| SettingEntry {
                        key: field
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("setting")
                            .to_owned()
                            .into(),
                        section: section.clone().into(),
                        name: field
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Setting")
                            .to_owned()
                            .into(),
                        words: field
                            .get("keywords")
                            .and_then(Value::as_array)
                            .map(|words| {
                                words
                                    .iter()
                                    .filter_map(Value::as_str)
                                    .map(|word| word.to_owned().into())
                                    .collect()
                            })
                            .unwrap_or_default(),
                    })
                })
                .collect();
            let search_targets: Vec<(String, String)> = sections_data
                .iter()
                .flat_map(|(section_key, _, _, fields)| {
                    fields.iter().filter_map(move |field| {
                        field
                            .get("name")
                            .and_then(Value::as_str)
                            .map(|name| (name.to_owned(), section_key.clone()))
                    })
                })
                .collect();
            let sel_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "section"),
                cx,
                |_, _| default_key,
            );
            let active_key = sel_state.read(cx).clone();
            let active_sec = sections_data
                .iter()
                .find(|(k, _, _, _)| *k == active_key)
                .unwrap_or(&sections_data[0]);
            let ranges = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "settings-ranges"),
                cx,
                |_, _| HashMap::<String, f32>::new(),
            );
            let size_seed = sections_data
                .iter()
                .flat_map(|(_, _, _, fields)| fields)
                .find(|field| field.get("name").and_then(Value::as_str) == Some("size"));
            let size_value = size_seed
                .and_then(|field| field.get("value"))
                .and_then(value_to_f64)
                .unwrap_or(14.0) as f32;
            let size_default = size_seed
                .and_then(|field| field.get("default"))
                .and_then(value_to_f64)
                .unwrap_or(size_value as f64) as f32;
            let mut section_view = SettingsSection::new(active_sec.1.clone());
            for (fix, field) in active_sec.3.iter().enumerate() {
                let flabel = field
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("Setting");
                let fdesc = field.get("text").and_then(Value::as_str);
                let ftype = field.get("type").and_then(Value::as_str).unwrap_or("");
                let fname = field
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("setting")
                    .to_owned();
                let ctrl: AnyElement = if ftype == "checkbox" {
                    let chk = field
                        .get("checked")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let v = view.clone();
                    let nt = ntype.clone();
                    let id = nid.clone();
                    Switch::new(SharedString::from(format!("{eid}-sr-{fix}")), chk)
                        .disabled(disabled)
                        .on_change(move |on, _, cx| {
                            emit_event(
                                &v,
                                &id,
                                &nt,
                                "change-setting",
                                json!({"key": fname, "value": "on", "checked": on}),
                                cx,
                            );
                        })
                        .into_any_element()
                } else if ftype == "segments"
                    && let Some(opts) = field.get("options").and_then(Value::as_array)
                {
                    let choices: Vec<Choice> = opts
                        .iter()
                        .enumerate()
                        .map(|(oix, o)| {
                            let l = o.get("label").and_then(Value::as_str).unwrap_or("Opt");
                            let val = o
                                .get("value")
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                                .unwrap_or_else(|| format!("opt-{oix}"));
                            Choice::new(val, l.to_owned())
                        })
                        .collect();
                    if choices.is_empty() {
                        Caption::new("").into_any_element()
                    } else {
                        let cur = field
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or(choices[0].value.as_ref())
                            .to_owned();
                        if disabled {
                            Caption::new(cur).into_any_element()
                        } else {
                            let v = view.clone();
                            let nt = ntype.clone();
                            let id = nid.clone();
                            let mut seg = SegmentedControl::new(
                                SharedString::from(format!("{eid}-seg-{fix}")),
                                cur,
                            );
                            for ch in choices {
                                seg = seg.segment(ch.value, ch.label, None);
                            }
                            seg.on_change(move |val, _, cx| {
                                emit_event(
                                    &v,
                                    &id,
                                    &nt,
                                    "change-setting",
                                    json!({"key": fname, "value": val.as_ref()}),
                                    cx,
                                );
                            })
                            .into_any_element()
                        }
                    }
                } else if ftype == "select"
                    && let Some(opts) = field.get("options").and_then(Value::as_array)
                {
                    let choices: Vec<Choice> = opts
                        .iter()
                        .enumerate()
                        .map(|(oix, option)| {
                            Choice::new(
                                option
                                    .get("value")
                                    .and_then(Value::as_str)
                                    .map(ToOwned::to_owned)
                                    .unwrap_or_else(|| format!("opt-{oix}")),
                                option
                                    .get("label")
                                    .and_then(Value::as_str)
                                    .unwrap_or("Option")
                                    .to_owned(),
                            )
                        })
                        .collect();
                    let selected = field
                        .get("value")
                        .and_then(Value::as_str)
                        .unwrap_or_else(|| {
                            choices
                                .first()
                                .map(|choice| choice.value.as_ref())
                                .unwrap_or_default()
                        })
                        .to_owned();
                    let v = view.clone();
                    let nt = ntype.clone();
                    let id = nid.clone();
                    Select::new(SharedString::from(format!("{eid}-select-{fix}")), choices)
                        .label(flabel.to_owned())
                        .selected(selected)
                        .disabled(disabled)
                        .on_change(move |value, _, cx| {
                            emit_event(
                                &v,
                                &id,
                                &nt,
                                "change-setting",
                                json!({"key": fname, "value": value.as_ref(), "checked": false}),
                                cx,
                            );
                        })
                        .into_any_element()
                } else if ftype == "swatches"
                    && let Some(opts) = field.get("options").and_then(Value::as_array)
                {
                    let choices: Vec<(String, Hsla)> = opts
                        .iter()
                        .filter_map(|option| {
                            let value = option.get("value").and_then(Value::as_str)?;
                            Some((value.to_owned(), parse_hex_color(value)?))
                        })
                        .collect();
                    let selected = field
                        .get("value")
                        .and_then(Value::as_str)
                        .and_then(parse_hex_color)
                        .or_else(|| choices.first().map(|(_, color)| *color))
                        .unwrap_or(cx.theme().colors.accent);
                    let presets = choices.clone();
                    let v = view.clone();
                    let nt = ntype.clone();
                    let id = nid.clone();
                    AccentColorPicker::new(
                        SharedString::from(format!("{eid}-swatches-{fix}")),
                        selected,
                        choices.iter().map(|(value, color)| (value.clone(), *color)),
                        move |next, _, cx| {
                            if let Some((value, _)) =
                                presets.iter().find(|(_, color)| *color == next)
                            {
                                emit_event(
                                    &v,
                                    &id,
                                    &nt,
                                    "change-setting",
                                    json!({"key": fname, "value": value}),
                                    cx,
                                );
                            }
                        },
                    )
                    .disabled(disabled)
                    .into_any_element()
                } else if ftype == "range" {
                    let min = field.get("min").and_then(value_to_f64).unwrap_or(0.0) as f32;
                    let max = field.get("max").and_then(value_to_f64).unwrap_or(100.0) as f32;
                    let value = ranges.read(cx).get(&fname).copied().unwrap_or_else(|| {
                        field
                            .get("value")
                            .and_then(value_to_f64)
                            .unwrap_or(min as f64) as f32
                    });
                    let default = field
                        .get("default")
                        .and_then(value_to_f64)
                        .unwrap_or(value as f64) as f32;
                    let v = view.clone();
                    let nt = ntype.clone();
                    let id = nid.clone();
                    let range_state = ranges.clone();
                    let range_key = fname.clone();
                    FontSizeControl::new(
                        SharedString::from(format!("{eid}-range-{fix}")),
                        value,
                        default,
                        (min, max.max(min + 1.0)),
                        move |next, _, cx| {
                            range_state.update(cx, |ranges, cx| {
                                ranges.insert(range_key.clone(), next);
                                cx.notify();
                            });
                            emit_event(
                                &v,
                                &id,
                                &nt,
                                "change-setting",
                                json!({"key": fname, "value": next, "checked": false}),
                                cx,
                            );
                        },
                    )
                    .disabled(disabled)
                    .into_any_element()
                } else if ftype == "proxy" {
                    let mode = field
                        .get("value")
                        .and_then(Value::as_str)
                        .unwrap_or("system");
                    if disabled {
                        Caption::new(mode).into_any_element()
                    } else {
                        let proxy = match mode {
                            "off" => Proxy::Off,
                            "manual" => Proxy::Manual {
                                host: field
                                    .get("host")
                                    .and_then(Value::as_str)
                                    .unwrap_or_default()
                                    .into(),
                                port: field.get("port").and_then(value_to_f64).unwrap_or(0.0)
                                    as u16,
                                bypass: field
                                    .get("bypass")
                                    .and_then(Value::as_str)
                                    .unwrap_or_default()
                                    .split(',')
                                    .map(str::trim)
                                    .filter(|value| !value.is_empty())
                                    .map(|value| value.to_owned().into())
                                    .collect(),
                            },
                            _ => Proxy::System,
                        };
                        let v = view.clone();
                        let nt = ntype.clone();
                        let id = nid.clone();
                        ProxySettings::new(
                            SharedString::from(format!("{eid}-proxy-{fix}")),
                            proxy,
                            move |proxy, _, cx| {
                                let (value, proxy) = match proxy {
                                    Proxy::Off => ("off", json!({"mode":"off","host":"","port":0,"bypass":[]})),
                                    Proxy::System => ("system", json!({"mode":"system","host":"","port":0,"bypass":[]})),
                                    Proxy::Manual { host, port, bypass } => (
                                        "manual",
                                        json!({"mode":"manual","host":host,"port":port,"bypass":bypass}),
                                    ),
                                };
                                emit_event(
                                    &v,
                                    &id,
                                    &nt,
                                    "ely:action",
                                    json!({"action":"apply-proxy","value":value,"proxy":proxy}),
                                    cx,
                                );
                            },
                        )
                        .into_any_element()
                    }
                } else if ftype == "matrix" {
                    let matrix = window.use_keyed_state(
                        (gpui::ElementId::from(eid.clone()), format!("matrix-{fix}")),
                        cx,
                        |_, _| {
                            field
                                .get("options")
                                .and_then(Value::as_array)
                                .into_iter()
                                .flatten()
                                .flat_map(|row| {
                                    row.get("cells")
                                        .and_then(Value::as_array)
                                        .into_iter()
                                        .flatten()
                                })
                                .filter_map(|cell| {
                                    cell.get("name").and_then(Value::as_str).map(|name| {
                                        (
                                            name.to_owned(),
                                            cell.get("checked")
                                                .and_then(Value::as_bool)
                                                .unwrap_or(false),
                                        )
                                    })
                                })
                                .collect::<HashMap<_, _>>()
                        },
                    );
                    let headers = field
                        .get("columns")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let rows = field
                        .get("options")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let checked_cells = matrix.read(cx).clone();
                    div()
                        .debug_selector(|| "settings-matrix".into())
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(rows.into_iter().map(|row| {
                            let label = row.get("label").and_then(Value::as_str).unwrap_or("Notification").to_owned();
                            let cells = row.get("cells").and_then(Value::as_array).cloned().unwrap_or_default();
                            let headers = headers.clone();
                            let checked_cells = checked_cells.clone();
                            let v = view.clone();
                            let nt = ntype.clone();
                            let id = nid.clone();
                            let matrix = matrix.clone();
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_3()
                                .child(Caption::new(label))
                                .children(cells.into_iter().enumerate().map(move |(ix, cell)| {
                                    let key = cell.get("name").and_then(Value::as_str).unwrap_or("notification").to_owned();
                                    let checked = checked_cells.get(&key).copied().unwrap_or(false);
                                    let matrix_state = matrix.clone();
                                    let event_key = key.clone();
                                    let selector_key = key.clone();
                                    let header = headers.get(ix).and_then(Value::as_str).unwrap_or("Channel").to_owned();
                                    let event_view = v.clone();
                                    let event_type = nt.clone();
                                    let event_node = id.clone();
                                    div()
                                        .debug_selector(move || format!("settings-matrix-cell-{selector_key}"))
                                        .child(
                                            Checkbox::new(
                                                SharedString::from(format!("{eid}-matrix-{fix}-{key}")),
                                                checked,
                                            )
                                            .label(header)
                                            .disabled(disabled)
                                            .on_change(move |on, _, cx| {
                                                matrix_state.update(cx, |matrix, cx| {
                                                    matrix.insert(event_key.clone(), on);
                                                    cx.notify();
                                                });
                                                emit_event(
                                                    &event_view,
                                                    &event_node,
                                                    &event_type,
                                                    "change-setting",
                                                    json!({"key":event_key,"value":"on","checked":on}),
                                                    cx,
                                                );
                                            }),
                                        )
                                }))
                        }))
                        .into_any_element()
                } else if ftype == "actions" {
                    let actions = field
                        .get("options")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .children(actions.into_iter().enumerate().map(|(ix, action)| {
                            let label = action
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or("Action")
                                .to_owned();
                            let action_name = action
                                .get("action")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_owned();
                            let value = action
                                .get("value")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_owned();
                            let selector_action = action_name.clone();
                            let v = view.clone();
                            let nt = ntype.clone();
                            let id = nid.clone();
                            Button::new(
                                SharedString::from(format!("{eid}-action-{fix}-{ix}")),
                                label,
                            )
                            .debug_selector(move || format!("settings-action-{selector_action}"))
                            .variant(ButtonVariant::Secondary)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                emit_event(
                                    &v,
                                    &id,
                                    &nt,
                                    "ely:action",
                                    json!({"action":action_name,"value":value}),
                                    cx,
                                );
                            })
                        }))
                        .into_any_element()
                } else if ftype == "defaults" {
                    let current = ranges.read(cx).get("size").copied().unwrap_or(size_value);
                    let changed = current != size_default;
                    let v = view.clone();
                    let nt = ntype.clone();
                    let id = nid.clone();
                    let ranges = ranges.clone();
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(Caption::new(if changed {
                            format!("Font size: {current} px → {size_default} px")
                        } else {
                            "No changed settings.".into()
                        }))
                        .child(
                            Button::new(
                                SharedString::from(format!("{eid}-defaults-{fix}")),
                                "Reset to defaults",
                            )
                            .debug_selector(|| "settings-reset-defaults".into())
                            .disabled(disabled || !changed)
                            .on_click(move |_, _, cx| {
                                ranges.update(cx, |ranges, cx| {
                                    ranges.insert("size".into(), size_default);
                                    cx.notify();
                                });
                                emit_event(
                                    &v,
                                    &id,
                                    &nt,
                                    "change-setting",
                                    json!({"key":"size","value":size_default,"checked":false}),
                                    cx,
                                );
                            }),
                        )
                        .into_any_element()
                } else if ftype == "storage" {
                    let value = field
                        .get("value")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    let clearable = field
                        .get("clearable")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let key = fname.clone();
                    let v = view.clone();
                    let nt = ntype.clone();
                    let id = nid.clone();
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id((
                                    gpui::ElementId::from(eid.clone()),
                                    format!("storage-value-{fix}"),
                                ))
                                .role(Role::Label)
                                .aria_label(value.clone())
                                .child(Caption::new(value)),
                        )
                        .children(clearable.then(|| {
                            if disabled {
                                Button::new(
                                    SharedString::from(format!("{eid}-clear-{fix}")),
                                    "Clear",
                                )
                                .debug_selector(move || format!("settings-clear-{key}"))
                                .disabled(true)
                                .into_any_element()
                            } else {
                                ConfirmButton::new(
                                    SharedString::from(format!("{eid}-clear-{fix}")),
                                    "Clear",
                                    ConfirmMode::Twice,
                                )
                                .on_confirm(move |_, cx| {
                                    emit_event(
                                        &v,
                                        &id,
                                        &nt,
                                        "ely:action",
                                        json!({"action":"clear-storage","value":key}),
                                        cx,
                                    );
                                })
                                .into_any_element()
                            }
                        }))
                        .into_any_element()
                } else if ftype == "shortcuts" {
                    let shortcuts: Vec<Shortcut> = field
                        .get("options")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .map(|option| Shortcut {
                            group: option
                                .get("group")
                                .and_then(Value::as_str)
                                .unwrap_or("General")
                                .to_owned()
                                .into(),
                            name: option
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or("Shortcut")
                                .to_owned()
                                .into(),
                            keys: option
                                .get("value")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_owned()
                                .into(),
                        })
                        .collect();
                    let shortcut_search = window.use_keyed_state(
                        (
                            gpui::ElementId::from(eid.clone()),
                            format!("shortcuts-{fix}"),
                        ),
                        cx,
                        |window, cx| TextInput::new(window, cx).label("Search keyboard shortcuts"),
                    );
                    shortcut_search.update(cx, |input, cx| input.set_disabled(disabled, cx));
                    KeyboardShortcutsList::new(shortcuts, &shortcut_search).into_any_element()
                } else {
                    let val_txt = field
                        .get("value")
                        .and_then(|v| {
                            v.as_str()
                                .map(ToOwned::to_owned)
                                .or_else(|| Some(v.to_string()))
                        })
                        .unwrap_or_default();
                    Caption::new(val_txt).into_any_element()
                };
                let mut row = SettingsRow::new(flabel.to_owned()).control(ctrl);
                if let Some(d) = fdesc {
                    row = row.description(d.to_owned());
                }
                section_view = section_view.row(row);
            }
            let sec_tuples = sections_data
                .iter()
                .map(|(k, n, ic, _)| (k.clone(), n.clone(), *ic))
                .collect::<Vec<_>>();
            let st = sel_state.clone();
            let section_owner = view.clone();
            let search = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "search"),
                cx,
                TextInput::new,
            );
            let search_state = sel_state.clone();
            let search_input = search.clone();
            let search_view = view.clone();
            let search_node = nid.clone();
            let search_type = ntype.clone();
            let layout = SettingsLayout::new(
                gpui::ElementId::from(eid.clone()),
                sec_tuples,
                active_sec.0.clone(),
                move |k, _, cx| {
                    st.update(cx, |cur, cx| {
                        *cur = k.to_string();
                        cx.notify();
                    });
                    let _ = section_owner.update(cx, |_, cx| cx.notify());
                },
            )
            .disabled(disabled)
            .page(section_view);
            let search = SettingsSearch::new(
                (gpui::ElementId::from(eid.clone()), "search"),
                search_entries,
                &search,
                move |key, _, cx| {
                    if let Some((_, section)) = search_targets
                        .iter()
                        .find(|(name, _)| name.as_str() == key.as_ref())
                    {
                        search_state.update(cx, |current, cx| {
                            *current = section.clone();
                            cx.notify();
                        });
                    }
                    search_input.update(cx, |input, cx| input.set_text(String::new(), cx));
                    emit_event(
                        &search_view,
                        &search_node,
                        &search_type,
                        "select-setting",
                        json!({"key": key}),
                        cx,
                    );
                },
            )
            .disabled(disabled);
            Some(
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .min_w_0()
                    .gap_3()
                    .child(search)
                    .child(layout)
                    .into_any_element(),
            )
        }
        _ => None,
    }
}
