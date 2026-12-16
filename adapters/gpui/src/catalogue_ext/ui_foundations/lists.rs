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
        "lists/InfiniteList"
            | "lists/SortableList"
            | "lists/SwipeableListItem"
            | "lists/VirtualList"
            | "menus/PieMenu"
            | "menus/SearchableMenu"
            | "navigation/Anchor"
            | "navigation/CommandPalette"
            | "navigation/NavigationMenu"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let disabled = prop_disabled(node);

    let el: AnyElement = match kind {
        "lists/InfiniteList" => {
            let items = extract_item_objects(node);
            let v = view.clone();
            let nid = node.id.clone();
            let ntype = node.node_type.clone();
            let mut list = InfiniteList::new(eid.clone())
                .loading(prop_bool(node, "loading"))
                .done(prop_bool(node, "done"))
                .on_more(move |_, cx| {
                    emit_event(&v, &nid, &ntype, "ely:action", json!("load-more"), cx);
                });
            if items.is_empty() {
                list = list.child(ListItem::new(
                    SharedString::from(format!("{eid}-r0")),
                    non_empty_or(&best_label(node), "Row 1"),
                ));
            } else {
                for (idx, item) in items.iter().enumerate() {
                    let lbl = str_from_obj(item, &["label", "title", "value"])
                        .unwrap_or_else(|| format!("Row {}", idx + 1));
                    list = list.child(ListItem::new(
                        SharedString::from(format!("{eid}-r-{idx}")),
                        lbl,
                    ));
                }
            }
            list.into_any_element()
        }
        "lists/SortableList" => {
            let items = extract_item_objects(node);
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            let mut list = SortableList::new(eid.clone()).on_reorder(move |from, to, _, cx| {
                emit_event(
                    &v,
                    &sk,
                    &ntype,
                    "change",
                    json!({ "from": from, "to": to }),
                    cx,
                );
            });
            if items.is_empty() {
                list = list
                    .row("a", ListItem::new("a", "First"))
                    .row("b", ListItem::new("b", "Second"));
            } else {
                for (idx, item) in items.iter().enumerate() {
                    let key = str_from_obj(item, &["value", "id", "label"])
                        .unwrap_or_else(|| format!("row-{idx}"));
                    let lbl = str_from_obj(item, &["label", "title", "value"])
                        .unwrap_or_else(|| key.clone());
                    list = list.row(
                        key,
                        ListItem::new(SharedString::from(format!("{eid}-s-{idx}")), lbl),
                    );
                }
            }
            list.into_any_element()
        }
        "lists/SwipeableListItem" => {
            let items = extract_item_objects(node);
            let mut col = v_stack().gap_1();
            if items.is_empty() {
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                col = col.child(
                    SwipeableListItem::new(
                        eid,
                        ListItem::new("sw-item", non_empty_or(&best_label(node), "Item")),
                    )
                    .action(SwipeAction::new(
                        "Archive",
                        IconName::Archive,
                        move |_, cx| {
                            emit_event(&v, &nid, &ntype, "ely:action", json!("archive"), cx);
                        },
                    )),
                );
            } else {
                for (idx, item) in items.iter().enumerate() {
                    let lbl = str_from_obj(item, &["label", "title"])
                        .unwrap_or_else(|| format!("Item {}", idx + 1));
                    let mut li = ListItem::new(SharedString::from(format!("{eid}-li-{idx}")), lbl);
                    if let Some(desc) = str_from_obj(item, &["description", "content"]) {
                        li = li.description(desc);
                    }
                    let mut sw =
                        SwipeableListItem::new(SharedString::from(format!("{eid}-sw-{idx}")), li);
                    if let Some(actions) = item.get("actions").and_then(Value::as_array) {
                        for act in actions {
                            let albl = act
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or("Action")
                                .to_owned();
                            let aval = act
                                .get("value")
                                .and_then(Value::as_str)
                                .unwrap_or(&albl)
                                .to_owned();
                            let tone = parse_tone(act.get("tone").and_then(Value::as_str));
                            let v = view.clone();
                            let nid = node.id.clone();
                            let ntype = node.node_type.clone();
                            sw = sw.action(
                                SwipeAction::new(albl, IconName::Archive, move |_, cx| {
                                    emit_event(&v, &nid, &ntype, "ely:action", json!(aval), cx);
                                })
                                .tone(tone),
                            );
                        }
                    }
                    col = col.child(sw);
                }
            }
            col.into_any_element()
        }
        "lists/VirtualList" => {
            let labels: Vec<String> = extract_item_objects(node)
                .into_iter()
                .map(|o| {
                    str_from_obj(&o, &["label", "title", "value"]).unwrap_or_else(|| "Row".into())
                })
                .collect();
            let total = prop_f64(node, "total")
                .map(|n| (n as usize).clamp(1, 100_000))
                .unwrap_or_else(|| labels.len().max(1));
            let eid_row = eid.clone();
            VirtualList::new(eid, total, move |ix, _, _| {
                let text = labels
                    .get(ix)
                    .cloned()
                    .unwrap_or_else(|| format!("Row {}", ix + 1));
                ListItem::new(SharedString::from(format!("{eid_row}-vl-{ix}")), text)
                    .into_any_element()
            })
            .w_full()
            .h(px(200.))
            .into_any_element()
        }
        "menus/PieMenu" => {
            let items = extract_item_objects(node);
            let mut pie_items: Vec<PieItem> = items
                .iter()
                .map(|item| {
                    let lbl =
                        str_from_obj(item, &["label", "title"]).unwrap_or_else(|| "Action".into());
                    let val =
                        str_from_obj(item, &["value", "action"]).unwrap_or_else(|| lbl.clone());
                    let icon =
                        icon_by_name(item.get("icon").and_then(Value::as_str), IconName::Circle);
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    PieItem::new(icon, lbl).on_click(move |_, cx| {
                        emit_event(&v, &nid, &ntype, "ely:action", json!(val), cx);
                    })
                })
                .collect();
            while pie_items.len() < 2 {
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                let ix = pie_items.len();
                pie_items.push(
                    PieItem::new(IconName::Circle, format!("Action {}", ix + 1)).on_click(
                        move |_, cx| {
                            emit_event(
                                &v,
                                &nid,
                                &ntype,
                                "ely:action",
                                json!(format!("action-{ix}")),
                                cx,
                            );
                        },
                    ),
                );
            }
            let body = best_body(node).unwrap_or_else(|| "Right-click for the ring".into());
            PieMenu::new(eid, pie_items)
                .child(div().p_3().child(Caption::new(body)))
                .into_any_element()
        }
        "menus/SearchableMenu" => {
            let mut menu = Menu::new();
            let items = extract_item_objects(node);
            if items.is_empty() {
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                menu = menu.item(MenuItem::new("Action").on_click(move |_, cx| {
                    emit_event(&v, &nid, &ntype, "ely:action", json!("action"), cx);
                }));
            } else {
                for item in items {
                    let lbl =
                        str_from_obj(&item, &["label", "title"]).unwrap_or_else(|| "Item".into());
                    let val =
                        str_from_obj(&item, &["value", "action"]).unwrap_or_else(|| lbl.clone());
                    let icon =
                        icon_by_name(item.get("icon").and_then(Value::as_str), IconName::Folder);
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    menu = menu.item(MenuItem::new(lbl).icon(icon).on_click(move |_, cx| {
                        emit_event(&v, &nid, &ntype, "ely:action", json!(val), cx);
                    }));
                }
            }
            let label = non_empty_or(&best_label(node), "Menu");
            let mut sm = SearchableMenu::new(eid, label, menu).disabled(disabled);
            if let Some(ph) = prop_str(node, "placeholder") {
                sm = sm.placeholder(ph);
            }
            if let Some(icon) = prop_str(node, "icon") {
                sm = sm.icon(icon_by_name(Some(&icon), IconName::FolderOpen));
            }
            sm.into_any_element()
        }
        "navigation/Anchor" => {
            let compact = window.viewport_size().width < window.rem_size() * 48.;
            let scroll = window
                .use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "anc-sh"),
                    cx,
                    |_, _| ScrollHandle::new(),
                )
                .read(cx)
                .clone();
            let sections = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "anc-sec"),
                cx,
                |_, _| Sections::new(scroll.clone()),
            );
            let items = extract_item_objects(node);
            let mut toc = TableOfContents::new(SharedString::from(format!("{eid}-toc")), &sections);
            let mut body_col = div()
                .id(SharedString::from(format!("{eid}-anc-scroll")))
                .debug_selector({
                    let id = node.id.clone();
                    move || format!("anchor-body-{id}")
                })
                .flex_1()
                .min_h_0()
                .min_w_0()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .flex()
                .flex_col()
                .gap_3();
            if items.is_empty() {
                toc = toc.entry("s1", non_empty_or(&best_title(node), "Section 1"), 0);
                body_col = body_col.child(
                    Anchor::new(&sections, "s1").child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("anchor-section-{id}-0")
                            })
                            .child(Paragraph::new(
                                best_body(node).unwrap_or_else(|| "Section".into()),
                            )),
                    ),
                );
            } else {
                for (idx, item) in items.iter().enumerate() {
                    let val =
                        str_from_obj(item, &["value", "id"]).unwrap_or_else(|| format!("s-{idx}"));
                    let lbl =
                        str_from_obj(item, &["label", "title"]).unwrap_or_else(|| val.clone());
                    let depth = item.get("depth").and_then(value_to_f64).unwrap_or(0.0) as usize;
                    let text =
                        str_from_obj(item, &["content", "body"]).unwrap_or_else(|| lbl.clone());
                    toc = toc.entry(val.clone(), lbl.clone(), depth);
                    body_col = body_col.child(
                        Anchor::new(&sections, val).child(
                            v_stack()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("anchor-section-{id}-{idx}")
                                })
                                .min_w_0()
                                .gap_1()
                                .child(Label::new(lbl))
                                .child(Paragraph::new(text)),
                        ),
                    );
                }
            }
            let toc = div()
                .debug_selector({
                    let id = node.id.clone();
                    move || format!("anchor-toc-{id}")
                })
                .child(toc);
            if compact {
                v_stack()
                    .items_start()
                    .gap_3()
                    .w_full()
                    .h_full()
                    .min_h_0()
                    .child(toc)
                    .child(body_col.w_full().flex_1().min_h_0())
                    .into_any_element()
            } else {
                h_stack()
                    .items_start()
                    .gap_4()
                    .w_full()
                    .child(toc)
                    .child(body_col)
                    .into_any_element()
            }
        }
        "navigation/CommandPalette" => {
            let open = prop_open(view_state, &state_key, node);
            let label = non_empty_or(&best_label(node), "Command palette");
            let v_open = view.clone();
            let sk_open = state_key.clone();
            let ntype = node.node_type.clone();
            let mut stack = v_stack().gap_2().child(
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
            if open {
                let v_close = view.clone();
                let sk_close = state_key.clone();
                let ntype2 = node.node_type.clone();
                let v_run = view.clone();
                let nid_run = node.id.clone();
                let ntype3 = node.node_type.clone();
                let mut palette = CommandPalette::new(eid, move |_, cx| {
                    emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                })
                .on_run(move |val, _, cx| {
                    emit_event(
                        &v_run,
                        &nid_run,
                        &ntype3,
                        "ely:action",
                        json!(val.to_string()),
                        cx,
                    );
                });
                let mut grouped: BTreeMap<String, Vec<Command>> = BTreeMap::new();
                for (idx, item) in extract_item_objects(node).iter().enumerate() {
                    let grp = str_from_obj(item, &["group"]).unwrap_or_else(|| "Commands".into());
                    let lbl = str_from_obj(item, &["label", "title"])
                        .unwrap_or_else(|| format!("Command {}", idx + 1));
                    let val = str_from_obj(item, &["value", "id"]).unwrap_or_else(|| lbl.clone());
                    let icon =
                        icon_by_name(item.get("icon").and_then(Value::as_str), IconName::Terminal);
                    let mut cmd = Command::new(val, lbl).icon(icon);
                    if item.get("disabled").and_then(Value::as_bool) == Some(true) {
                        cmd = cmd.disabled();
                    }
                    if item.get("selected").and_then(Value::as_bool) == Some(true) {
                        cmd = cmd.selected();
                    }
                    if let Some(raw_sc) = item.get("shortcut").and_then(Value::as_str)
                        && let Some(norm) = normalize_keystroke(raw_sc)
                    {
                        cmd = cmd.keys(norm);
                    }
                    grouped.entry(grp).or_default().push(cmd);
                }
                if grouped.is_empty() {
                    grouped.insert("Commands".into(), vec![Command::new("run", "Run command")]);
                }
                for (grp, cmds) in grouped {
                    palette = palette.group(grp, cmds);
                }
                stack = stack.child(palette.disabled(disabled));
            }
            stack.into_any_element()
        }
        "navigation/NavigationMenu" => {
            let items = extract_item_objects(node);
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            let mut nav =
                NavigationMenu::new(eid)
                    .disabled(disabled)
                    .on_select(move |val, _, cx| {
                        emit_event(&v, &sk, &ntype, "change", json!(val.to_string()), cx);
                    });
            if items.is_empty() {
                nav = nav.entry("Menu", [Choice::new("home", "Home")]);
            } else {
                for (idx, entry) in items.iter().enumerate() {
                    let elbl = str_from_obj(entry, &["label", "title"])
                        .unwrap_or_else(|| format!("Menu {}", idx + 1));
                    let mut links: Vec<Choice> = entry
                        .get("items")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .enumerate()
                                .map(|(lidx, l)| {
                                    let lbl =
                                        l.get("label").and_then(Value::as_str).unwrap_or("Link");
                                    let val = l
                                        .get("value")
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                        .unwrap_or_else(|| format!("link-{idx}-{lidx}"));
                                    let mut ch = Choice::new(val, lbl.to_owned());
                                    if let Some(note) = l.get("content").and_then(Value::as_str) {
                                        ch = ch.note(note.to_owned());
                                    }
                                    if let Some(icon) = l.get("icon").and_then(Value::as_str) {
                                        ch = ch.icon(icon_by_name(Some(icon), IconName::Compass));
                                    }
                                    if l.get("disabled").and_then(Value::as_bool) == Some(true) {
                                        ch = ch.disabled();
                                    }
                                    ch
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if links.is_empty() {
                        links.push(Choice::new(format!("entry-{idx}"), elbl.clone()));
                    }
                    nav = nav.entry(elbl, links).entry_disabled(
                        entry.get("disabled").and_then(Value::as_bool) == Some(true),
                    );
                }
            }
            nav.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
