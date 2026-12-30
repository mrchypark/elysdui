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
        "basic/tabs"
            | "navigation/Tabs"
            | "navigation/Sidebar Navigation"
            | "navigation/QuickOpen"
            | "navigation/QuickSwitcher"
            | "navigation/SearchPalette"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let disabled = prop_disabled(node);

    let el: AnyElement = match kind {
        "basic/tabs" | "navigation/Tabs" => {
            let item_str = |item: &serde_json::Map<String, Value>, keys: &[&str]| {
                keys.iter().find_map(|key| {
                    item.get(*key)
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                })
            };
            let raw = extract_item_objects(node);
            let mut choices = Vec::new();
            for (idx, item) in raw.iter().enumerate() {
                let label = item_str(item, &["label", "title"])
                    .unwrap_or_else(|| format!("Tab {}", idx + 1));
                let value = item_str(item, &["value", "id"]).unwrap_or_else(|| label.clone());
                let mut choice = Choice::new(value, label);
                if let Some(note) = item_str(item, &["note"]) {
                    choice = choice.note(note);
                }
                if let Some(icon) = item.get("icon").and_then(Value::as_str) {
                    choice = choice.icon(icon_by_name(Some(icon), IconName::Circle));
                }
                if disabled || item.get("disabled").and_then(Value::as_bool) == Some(true) {
                    choice = choice.disabled();
                }
                choices.push(choice);
            }
            if choices.is_empty() {
                return Some(div().into_any_element());
            }
            let selected = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
                .or_else(|| {
                    raw.iter().find_map(|item| {
                        (item.get("selected").and_then(Value::as_bool) == Some(true))
                            .then(|| item_str(item, &["value", "id", "label"]))
                            .flatten()
                    })
                })
                .or_else(|| {
                    choices
                        .iter()
                        .find(|choice| !choice.disabled)
                        .map(|choice| choice.value.to_string())
                })
                .unwrap_or_else(|| choices[0].value.to_string());
            let panel = raw
                .iter()
                .find(|item| {
                    item_str(item, &["value", "id", "label"]).as_deref() == Some(selected.as_str())
                })
                .and_then(|item| item_str(item, &["content", "text", "body"]));
            let mut tabs = Tabs::new(
                gpui::ElementId::from(eid.clone()),
                choices,
                selected.clone(),
            )
            .strip_debug_selector(format!("catalogue-tabs-strip-{}", node.id));
            if let Some(panel) = panel {
                tabs = tabs.panel(
                    div()
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("catalogue-tabs-panel-{id}")
                        })
                        .child(Paragraph::new(panel)),
                );
            }
            tabs = tabs.placement(match prop_str(node, "placement").as_deref() {
                Some("left") => TabPlacement::Left,
                Some("bottom") => TabPlacement::Bottom,
                _ => TabPlacement::Top,
            });
            if !disabled {
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                tabs = tabs.on_change(move |picked, _, cx| {
                    emit_event(&v, &sk, &ntype, "change", json!(picked.to_string()), cx);
                });
                if let Some(action) = prop_str(node, "contextAction") {
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    tabs = tabs.on_context(move |value, point, _, cx| {
                        emit_event(
                            &v,
                            &nid,
                            &ntype,
                            "ely:action",
                            json!({"action": action, "value": value.as_ref(), "x": f32::from(point.x), "y": f32::from(point.y)}),
                            cx,
                        );
                    });
                }
            }
            tabs.into_any_element()
        }
        "navigation/Sidebar Navigation" => {
            let item_str = |item: &serde_json::Map<String, Value>, keys: &[&str]| {
                keys.iter().find_map(|key| {
                    item.get(*key)
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                })
            };
            let item_bool = |item: &serde_json::Map<String, Value>, key: &str| {
                item.get(key).and_then(Value::as_bool) == Some(true)
            };
            let folded = prop_bool(node, "folded");
            let active_key = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let mut sidebar = Sidebar::new(gpui::ElementId::from(format!("{eid}-sidebar")), folded);
            let mut selected_content = None;
            for (ix, item) in extract_item_objects(node).iter().enumerate() {
                let label =
                    item_str(item, &["label"]).unwrap_or_else(|| format!("Item {}", ix + 1));
                let value = item_str(item, &["value"]).unwrap_or_else(|| label.clone());
                let icon = icon_by_name(item.get("icon").and_then(Value::as_str), IconName::Circle);
                let active = active_key.as_deref() == Some(value.as_str())
                    || (active_key.is_none()
                        && item.get("selected").and_then(Value::as_bool) == Some(true));
                if active {
                    selected_content = item_str(item, &["content"]);
                }
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let href = item_str(item, &["href"]);
                let mut nav = NavItem::new(
                    SharedString::from(format!("{eid}-sidebar-{ix}")),
                    icon,
                    label,
                )
                .active(active)
                .folded(folded)
                .on_click(move |_, cx| {
                    emit_event(&v, &sk, &ntype, "change", json!(value), cx);
                    if let Some(href) = &href {
                        emit_event(&v, &sk, &ntype, "ely:action", json!(href), cx);
                    }
                });
                if let Some(count) = item_str(item, &["count"]).filter(|count| !count.is_empty()) {
                    nav = nav.count(count);
                }
                sidebar = sidebar.child(nav);
            }
            for (group_ix, group) in node
                .props
                .get("groups")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_object)
                .enumerate()
            {
                let title = item_str(group, &["label", "value"])
                    .unwrap_or_else(|| format!("Group {}", group_ix + 1));
                let initial_open = item_bool(group, "open") || !item_bool(group, "collapsed");
                let open_state = window.use_keyed_state(
                    (
                        gpui::ElementId::from(eid.clone()),
                        format!("sidebar-group-{group_ix}"),
                    ),
                    cx,
                    |_, _| initial_open,
                );
                let mut nav_group = NavGroup::new(
                    SharedString::from(format!("{eid}-sidebar-group-{group_ix}")),
                    title,
                    *open_state.read(cx),
                )
                .folded(folded);
                if let Some(count) = item_str(group, &["count"]).filter(|count| !count.is_empty()) {
                    nav_group = nav_group.count(count);
                }
                for (act_ix, action) in group
                    .get("actions")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_object)
                    .enumerate()
                {
                    let act_lbl = item_str(action, &["label"]).unwrap_or_else(|| "+".into());
                    let act_val = item_str(action, &["action", "value", "href"])
                        .unwrap_or_else(|| act_lbl.clone());
                    let v = view.clone();
                    let sk = state_key.clone();
                    let ntype = node.node_type.clone();
                    let btn = Button::new(
                        SharedString::from(format!("{eid}-sidebar-group-{group_ix}-act-{act_ix}")),
                        act_lbl,
                    )
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(move |_, _, cx| {
                        emit_event(&v, &sk, &ntype, "ely:action", json!(act_val), cx);
                    });
                    nav_group = nav_group.action(btn);
                }
                let toggle = open_state.clone();
                nav_group = nav_group.on_toggle(move |open, _, cx| {
                    toggle.update(cx, |current, cx| {
                        *current = open;
                        cx.notify();
                    });
                });
                for (sub_ix, sub) in group
                    .get("subgroups")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_object)
                    .enumerate()
                {
                    let sub_title = item_str(sub, &["label", "value"])
                        .unwrap_or_else(|| format!("Folder {}", sub_ix + 1));
                    let sub_initial_open = item_bool(sub, "open") || !item_bool(sub, "collapsed");
                    let sub_open_state = window.use_keyed_state(
                        (
                            gpui::ElementId::from(eid.clone()),
                            format!("sidebar-group-{group_ix}-sub-{sub_ix}"),
                        ),
                        cx,
                        |_, _| sub_initial_open,
                    );
                    let mut sub_group = NavGroup::new(
                        SharedString::from(format!("{eid}-sidebar-group-{group_ix}-sub-{sub_ix}")),
                        sub_title,
                        *sub_open_state.read(cx),
                    )
                    .nested(true)
                    .folded(folded);
                    if let Some(count) = item_str(sub, &["count"]).filter(|count| !count.is_empty())
                    {
                        sub_group = sub_group.count(count);
                    }
                    let sub_toggle = sub_open_state.clone();
                    sub_group = sub_group.on_toggle(move |open, _, cx| {
                        sub_toggle.update(cx, |current, cx| {
                            *current = open;
                            cx.notify();
                        });
                    });
                    for (item_ix, item) in sub
                        .get("items")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                        .enumerate()
                    {
                        let label = item_str(item, &["label"])
                            .unwrap_or_else(|| format!("Item {}", item_ix + 1));
                        let value = item_str(item, &["value"]).unwrap_or_else(|| label.clone());
                        let icon =
                            icon_by_name(item_str(item, &["icon"]).as_deref(), IconName::FileText);
                        let active = active_key.as_deref() == Some(value.as_str())
                            || (active_key.is_none() && item_bool(item, "selected"));
                        let v = view.clone();
                        let sk = state_key.clone();
                        let ntype = node.node_type.clone();
                        let href = item_str(item, &["href"]);
                        let mut nav = NavItem::new(
                            SharedString::from(format!(
                                "{eid}-sidebar-{group_ix}-{sub_ix}-{item_ix}"
                            )),
                            icon,
                            label,
                        )
                        .active(active)
                        .folded(folded)
                        .on_click(move |_, cx| {
                            emit_event(&v, &sk, &ntype, "change", json!(value), cx);
                            if let Some(href) = &href {
                                emit_event(&v, &sk, &ntype, "ely:action", json!(href), cx);
                            }
                        });
                        if let Some(count) =
                            item_str(item, &["count"]).filter(|count| !count.is_empty())
                        {
                            nav = nav.count(count);
                        }
                        sub_group = sub_group.child(nav);
                    }
                    nav_group = nav_group.child(sub_group);
                }
                for (item_ix, item) in group
                    .get("items")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_object)
                    .enumerate()
                {
                    let label = item_str(item, &["label"])
                        .unwrap_or_else(|| format!("Item {}", item_ix + 1));
                    let value = item_str(item, &["value"]).unwrap_or_else(|| label.clone());
                    let icon = icon_by_name(item_str(item, &["icon"]).as_deref(), IconName::Folder);
                    let active = active_key.as_deref() == Some(value.as_str())
                        || (active_key.is_none() && item_bool(item, "selected"));
                    if active {
                        selected_content = item_str(item, &["content"]);
                    }
                    let v = view.clone();
                    let sk = state_key.clone();
                    let ntype = node.node_type.clone();
                    let href = item_str(item, &["href"]);
                    let mut nav = NavItem::new(
                        SharedString::from(format!("{eid}-sidebar-{group_ix}-{item_ix}")),
                        icon,
                        label,
                    )
                    .active(active)
                    .folded(folded)
                    .on_click(move |_, cx| {
                        emit_event(&v, &sk, &ntype, "change", json!(value), cx);
                        if let Some(href) = &href {
                            emit_event(&v, &sk, &ntype, "ely:action", json!(href), cx);
                        }
                    });
                    if let Some(count) =
                        item_str(item, &["count"]).filter(|count| !count.is_empty())
                    {
                        nav = nav.count(count);
                    }
                    nav_group = nav_group.child(nav);
                }
                sidebar = sidebar.child(nav_group);
            }
            let content = selected_content.unwrap_or_default();
            h_stack()
                .gap_2()
                .h(px(240.))
                .child(sidebar)
                .when(!content.is_empty(), |stack| {
                    stack.child(
                        div()
                            .debug_selector({
                                let selector = format!("catalogue-sidebar-content-{eid}");
                                move || selector.clone()
                            })
                            .child(
                                Card::new().header(CardHeader::new("Content").description(content)),
                            ),
                    )
                })
                .into_any_element()
        }
        "navigation/QuickOpen" => {
            let open = prop_open(view_state, &state_key, node);
            let hide_trigger = prop_bool(node, "hideTrigger") || prop_bool(node, "triggerless");
            let label = non_empty_or(&best_label(node), "Go to file");
            let v_open = view.clone();
            let sk_open = state_key.clone();
            let ntype = node.node_type.clone();
            let mut stack = v_stack().gap_2();
            if !hide_trigger {
                stack = stack.child(
                    Button::new(SharedString::from(format!("{eid}-open")), label)
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("catalogue-palette-open-{id}")
                        })
                        .variant(ButtonVariant::Secondary)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            emit_event(&v_open, &sk_open, &ntype, "change", json!(true), cx);
                        }),
                );
            }
            if open {
                let items = extract_item_objects(node);
                let mut paths = Vec::new();
                let mut recent = Vec::new();
                let mut selected = None;
                for item in &items {
                    let p =
                        str_from_obj(item, &["value", "label"]).unwrap_or_else(|| "main.rs".into());
                    if item.get("recent").and_then(Value::as_bool) == Some(true) {
                        recent.push(p.clone());
                    }
                    let mut choice = Choice::new(
                        p.clone(),
                        str_from_obj(item, &["label", "title"]).unwrap_or_else(|| p.clone()),
                    );
                    if item.get("disabled").and_then(Value::as_bool) == Some(true) {
                        choice = choice.disabled();
                    }
                    if selected.is_none()
                        && item.get("selected").and_then(Value::as_bool) == Some(true)
                    {
                        selected = Some(p.clone());
                    }
                    paths.push(choice);
                }
                if paths.is_empty() {
                    paths.push(Choice::new("src/lib.rs", "src/lib.rs"));
                }
                let v_close = view.clone();
                let sk_close = state_key.clone();
                let ntype2 = node.node_type.clone();
                let v_pick = view.clone();
                let nid_pick = node.id.clone();
                let ntype3 = node.node_type.clone();
                let mut quick_open =
                    QuickOpen::new(eid, std::iter::empty::<SharedString>(), move |_, cx| {
                        emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                    })
                    .recent(recent)
                    .items(paths)
                    .disabled(disabled)
                    .on_open(move |path, _, cx| {
                        emit_event(
                            &v_pick,
                            &nid_pick,
                            &ntype3,
                            "ely:action",
                            json!(path.to_string()),
                            cx,
                        );
                    });
                if let Some(selected) = selected {
                    quick_open = quick_open.selected(selected);
                }
                stack = stack.child(quick_open);
            }
            stack.into_any_element()
        }
        "navigation/QuickSwitcher" => {
            let open = prop_open(view_state, &state_key, node);
            let hide_trigger = prop_bool(node, "hideTrigger") || prop_bool(node, "triggerless");
            let label = non_empty_or(&best_label(node), "Switch");
            let v_open = view.clone();
            let sk_open = state_key.clone();
            let ntype = node.node_type.clone();
            let mut stack = v_stack().gap_2();
            if !hide_trigger {
                stack = stack.child(
                    Button::new(SharedString::from(format!("{eid}-open")), label)
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("catalogue-palette-open-{id}")
                        })
                        .variant(ButtonVariant::Secondary)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            emit_event(&v_open, &sk_open, &ntype, "change", json!(true), cx);
                        }),
                );
            }
            if open {
                let mut selected = None;
                let items: Vec<Choice> = extract_item_objects(node)
                    .iter()
                    .enumerate()
                    .map(|(idx, o)| {
                        let lbl = str_from_obj(o, &["label", "title"])
                            .unwrap_or_else(|| format!("Item {}", idx + 1));
                        let val = str_from_obj(o, &["value", "id"]).unwrap_or_else(|| lbl.clone());
                        let mut ch = Choice::new(val, lbl);
                        if let Some(note) = str_from_obj(o, &["content", "note"]) {
                            ch = ch.note(note);
                        }
                        if let Some(icon) = o.get("icon").and_then(Value::as_str) {
                            ch = ch.icon(icon_by_name(Some(icon), IconName::FileText));
                        }
                        if o.get("disabled").and_then(Value::as_bool) == Some(true) {
                            ch = ch.disabled();
                        }
                        if selected.is_none()
                            && o.get("selected").and_then(Value::as_bool) == Some(true)
                        {
                            selected = Some(ch.value.clone());
                        }
                        ch
                    })
                    .collect();
                let v_close = view.clone();
                let sk_close = state_key.clone();
                let ntype2 = node.node_type.clone();
                let v_sw = view.clone();
                let nid_sw = node.id.clone();
                let ntype3 = node.node_type.clone();
                let mut switcher = QuickSwitcher::new(eid, items, move |_, cx| {
                    emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                })
                .disabled(disabled)
                .on_switch(move |val, _, cx| {
                    emit_event(
                        &v_sw,
                        &nid_sw,
                        &ntype3,
                        "ely:action",
                        json!(val.to_string()),
                        cx,
                    );
                });
                if let Some(selected) = selected {
                    switcher = switcher.selected(selected);
                }
                stack = stack.child(switcher);
            }
            stack.into_any_element()
        }
        "navigation/SearchPalette" => {
            let open = prop_open(view_state, &state_key, node);
            let hide_trigger = prop_bool(node, "hideTrigger") || prop_bool(node, "triggerless");
            let label = non_empty_or(&best_label(node), "Search");
            let v_open = view.clone();
            let sk_open = state_key.clone();
            let ntype = node.node_type.clone();
            let mut stack = v_stack().gap_2();
            if !hide_trigger {
                stack = stack.child(
                    Button::new(SharedString::from(format!("{eid}-open")), label)
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("catalogue-palette-open-{id}")
                        })
                        .variant(ButtonVariant::Secondary)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            emit_event(&v_open, &sk_open, &ntype, "change", json!(true), cx);
                        }),
                );
            }
            if open {
                let all_items = extract_item_objects(node);
                let selected = all_items.iter().find_map(|item| {
                    (item.get("selected").and_then(Value::as_bool) == Some(true))
                        .then(|| str_from_obj(item, &["value", "id", "label"]))
                        .flatten()
                });
                let mut declared_filter: Option<String> = None;
                let filters: Vec<SearchFilter> = node
                    .props
                    .get("filters")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|entry| match entry {
                                Value::String(text) => {
                                    Some(SearchFilter::new(text.clone(), text.clone()))
                                }
                                Value::Object(obj) => {
                                    let val = str_from_obj(obj, &["value", "id", "label"])?;
                                    let lbl = str_from_obj(obj, &["label", "title"])
                                        .unwrap_or_else(|| val.clone());
                                    if declared_filter.is_none()
                                        && obj.get("selected").and_then(Value::as_bool)
                                            == Some(true)
                                    {
                                        declared_filter = Some(val.clone());
                                    }
                                    Some(SearchFilter::new(val, lbl))
                                }
                                _ => None,
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let filter_state_key = format!("{state_key}::filter");
                let active_filter = view_state
                    .value(&filter_state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "filterValue"))
                    .or(declared_filter);
                let active_filter_for_search = active_filter.clone();
                let show_footer = node.props.get("showFooter").and_then(Value::as_bool);
                let v_close = view.clone();
                let sk_close = state_key.clone();
                let ntype2 = node.node_type.clone();
                let v_pick = view.clone();
                let nid_pick = node.id.clone();
                let ntype3 = node.node_type.clone();
                let mut search = SearchPalette::new(
                    eid,
                    move |query| {
                        let q = query.trim().to_ascii_lowercase();
                        let active_f = active_filter_for_search
                            .as_deref()
                            .map(str::trim)
                            .filter(|f| !f.is_empty() && !f.eq_ignore_ascii_case("all"));
                        let mut grouped: BTreeMap<String, Vec<Choice>> = BTreeMap::new();
                        for (idx, item) in all_items.iter().enumerate() {
                            if let Some(filter) = active_f {
                                let item_kind =
                                    str_from_obj(item, &["kind", "category", "filter", "group"]);
                                if !item_kind
                                    .as_deref()
                                    .is_some_and(|k| k.eq_ignore_ascii_case(filter))
                                {
                                    continue;
                                }
                            }
                            let lbl = str_from_obj(item, &["label", "title"])
                                .unwrap_or_else(|| format!("Result {}", idx + 1));
                            let note = str_from_obj(item, &["content", "note"]);
                            if !q.is_empty()
                                && !lbl.to_ascii_lowercase().contains(&q)
                                && !note
                                    .as_deref()
                                    .is_some_and(|n| n.to_ascii_lowercase().contains(&q))
                            {
                                continue;
                            }
                            let grp =
                                str_from_obj(item, &["group"]).unwrap_or_else(|| "Results".into());
                            let val =
                                str_from_obj(item, &["value", "id"]).unwrap_or_else(|| lbl.clone());
                            let mut ch = Choice::new(val, lbl);
                            if let Some(n) = note {
                                ch = ch.note(n);
                            }
                            if let Some(icon) = item.get("icon").and_then(Value::as_str) {
                                ch = ch.icon(icon_by_name(Some(icon), IconName::Search));
                            }
                            if item.get("disabled").and_then(Value::as_bool) == Some(true) {
                                ch = ch.disabled();
                            }
                            grouped.entry(grp).or_default().push(ch);
                        }
                        grouped
                            .into_iter()
                            .map(|(g, list)| (SharedString::from(g), list))
                            .collect()
                    },
                    move |_, cx| {
                        emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                    },
                )
                .disabled(disabled)
                .on_open(move |val, _, cx| {
                    emit_event(
                        &v_pick,
                        &nid_pick,
                        &ntype3,
                        "ely:action",
                        json!(val.to_string()),
                        cx,
                    );
                });
                if !filters.is_empty() {
                    let v_filter = view.clone();
                    let nid_filter = node.id.clone();
                    let ntype_filter = node.node_type.clone();
                    search = search.filters(filters).on_filter(move |val, _, cx| {
                        let next = json!(val.to_string());
                        let _ = v_filter.update(cx, |this, cx| {
                            this.set_value(&filter_state_key, next.clone(), cx);
                            this.trigger_event(&nid_filter, &ntype_filter, "filter", next, cx);
                        });
                    });
                }
                if let Some(active) = active_filter {
                    search = search.active_filter(active);
                }
                if let Some(show) = show_footer {
                    search = search.show_footer(show);
                }
                if let Some(selected) = selected {
                    search = search.selected(selected);
                }
                stack = stack.child(search);
            }
            stack.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
