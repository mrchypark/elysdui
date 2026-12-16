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
        "git/CommitGraph"
            | "i18n/ColorBlindSafe Palette"
            | "i18n/I18nProvider"
            | "i18n/LocaleNumber"
            | "i18n/RTL layout"
            | "interaction/Autofocus"
            | "interaction/Draggable"
            | "interaction/Hotkeys"
            | "interaction/LongPress"
            | "interaction/Undo"
            | "interaction/VirtualScroller"
    ) {
        return None;
    }
    let disabled = prop_disabled(node);
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();
    let id = gpui::ElementId::from(eid.clone());

    let el: AnyElement = match kind {
        // ---------------- git ----------------
        "git/CommitGraph" => {
            let raw_commits = arr_objs(node, "commits");
            let mut commits: Vec<Commit> = if !raw_commits.is_empty() {
                raw_commits
                    .iter()
                    .enumerate()
                    .map(|(ix, c)| {
                        let cid = obj_str(c, &["id"]).unwrap_or_else(|| format!("c{ix}"));
                        let refs: Vec<SharedString> = c
                            .get("refs")
                            .and_then(Value::as_array)
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(Value::as_str)
                                    .map(|s| s.to_owned().into())
                                    .collect()
                            })
                            .unwrap_or_default();
                        Commit {
                            id: cid.into(),
                            parents: Vec::new(),
                            subject: obj_str(c, &["label", "subject"])
                                .unwrap_or_else(|| "Commit".into())
                                .into(),
                            author: obj_str(c, &["author"])
                                .unwrap_or_else(|| "Author".into())
                                .into(),
                            when: obj_str(c, &["time", "when"])
                                .unwrap_or_else(|| "now".into())
                                .into(),
                            refs,
                        }
                    })
                    .collect()
            } else {
                arr_objs(node, "nodes")
                    .iter()
                    .enumerate()
                    .map(|(ix, c)| {
                        let cid = obj_str(c, &["id"]).unwrap_or_else(|| format!("c{ix}"));
                        let parents = c
                            .get("parents")
                            .and_then(Value::as_array)
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(Value::as_str)
                                    .map(|s| s.to_owned().into())
                                    .collect()
                            })
                            .unwrap_or_default();
                        Commit {
                            id: cid.into(),
                            parents,
                            subject: obj_str(c, &["label"])
                                .unwrap_or_else(|| "Commit".into())
                                .into(),
                            author: "Author".into(),
                            when: "now".into(),
                            refs: Vec::new(),
                        }
                    })
                    .collect()
            };
            if commits.is_empty() {
                commits.push(Commit {
                    id: "head".into(),
                    parents: Vec::new(),
                    subject: non_empty_or(&best_title(node), "Initial commit").into(),
                    author: "Author".into(),
                    when: "now".into(),
                    refs: vec!["main".into()],
                });
            }
            for ix in 0..commits.len().saturating_sub(1) {
                if commits[ix].parents.is_empty() {
                    let next_id = commits[ix + 1].id.clone();
                    commits[ix].parents.push(next_id);
                }
            }
            let lane_inputs: Vec<(&str, Vec<&str>)> = commits
                .iter()
                .map(|c| {
                    (
                        c.id.as_ref(),
                        c.parents.iter().map(|p| p.as_ref()).collect::<Vec<_>>(),
                    )
                })
                .collect();
            let rows = lanes(lane_inputs.iter().map(|(id, ps)| (*id, ps.as_slice())));
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let disabled = prop_disabled(node);
            CommitList::new(id, Rc::new(commits))
                .graph(Rc::new(rows))
                .disabled(disabled)
                .on_pick(move |cid, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(cid.to_string()), cx);
                })
                .into_any_element()
        }

        // ---------------- i18n ----------------
        "i18n/ColorBlindSafe Palette" => {
            let items = extract_item_objects(node);
            let mut grid = SimpleGrid::new(id, px(160.), px(8.));
            if items.is_empty() {
                grid = grid.child(Badge::new("Safe palette").tone(Tone::Accent));
            } else {
                let theme = cx.theme();
                for it in items {
                    let lbl = obj_str(&it, &["label"]).unwrap_or_else(|| "Swatch".into());
                    let hex_normal = obj_str(&it, &["color"]).unwrap_or_else(|| "#3772BB".into());
                    let hex_safe =
                        obj_str(&it, &["safeColor"]).unwrap_or_else(|| hex_normal.clone());
                    let c1 = parse_hsla(&hex_normal, theme.colors.accent);
                    let c2 = parse_hsla(&hex_safe, theme.colors.accent);
                    grid = grid.child(
                        Card::new().header(CardHeader::new(lbl)).child(
                            h_stack()
                                .gap_2()
                                .p_2()
                                .child(div().size(px(24.)).rounded(px(4.)).bg(c1))
                                .child(div().size(px(24.)).rounded(px(4.)).bg(c2))
                                .child(Caption::new(hex_safe)),
                        ),
                    );
                }
            }
            grid.into_any_element()
        }

        "i18n/I18nProvider" => {
            let locale_tag = i18n_requested_locale(view_state, &sk, node);
            let choices = extract_choices(node);
            let force_rtl = i18n_force_rtl(node);
            let dir = i18n_direction(&locale_tag, force_rtl);
            let presentation = i18n_presentation(node, &locale_tag);
            let validation_error = view_state
                .value(&format!("{sk}:i18n-error"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| presentation.as_ref().err().cloned());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let error_key = format!("{sk}:i18n-error");
            let catalog_node = node.clone();
            let sel = (!choices.is_empty()).then(|| {
                Select::new((id.clone(), "loc"), choices)
                    .label("Locale")
                    .selected(locale_tag.clone())
                    .disabled(disabled)
                    .on_change(move |next, _, cx| {
                        let requested = next.to_string();
                        let checked = i18n_presentation(&catalog_node, &requested);
                        let _ = v1.update(cx, |this, cx| match checked {
                            Ok(presentation) => {
                                this.set_value(&error_key, Value::Null, cx);
                                this.trigger_event(
                                    &sk1,
                                    &nt1,
                                    "ely:change",
                                    json!({"locale": requested, "direction": if i18n_direction(&requested, force_rtl) == Direction::Rtl { "rtl" } else { "ltr" }, "messages": presentation.messages}),
                                    cx,
                                );
                            }
                            Err(error) => this.set_value(&error_key, json!(error), cx),
                        });
                    })
            });
            let (messages, number, date) = match presentation {
                Ok(presentation) => (
                    Some(presentation.messages),
                    presentation.number,
                    presentation.date,
                ),
                Err(_) => (None, String::new(), String::new()),
            };
            let mut values = v_stack().gap_1().child(
                div()
                    .id((gpui::ElementId::from(eid.clone()), "i18n-locale"))
                    .role(Role::Label)
                    .aria_label(format!("Locale {locale_tag}"))
                    .child(Label::new(format!("Locale: {locale_tag}"))),
            );
            if !number.is_empty() {
                values = values.child(
                    div()
                        .id((gpui::ElementId::from(eid.clone()), "i18n-number"))
                        .role(Role::Label)
                        .aria_label(format!("Number {number}"))
                        .child(Label::new(format!("Number: {number}"))),
                );
            }
            if !date.is_empty() {
                values = values.child(
                    div()
                        .id((gpui::ElementId::from(eid.clone()), "i18n-date"))
                        .role(Role::Label)
                        .aria_label(format!("Date {date}"))
                        .child(Label::new(format!("Date: {date}"))),
                );
            }
            let display_number = number;
            let display_date = date;
            let locale_display_tag = locale_tag.clone();
            let mut content = v_stack().gap_2();
            if let Some(sel) = sel {
                content = content.child(sel);
            }
            content = content.child(
                div()
                    .id((gpui::ElementId::from(eid.clone()), "i18n-display"))
                    .debug_selector(move || {
                        format!(
                            "locale-display-{locale_display_tag}-{display_number}-{display_date}"
                        )
                    })
                    .child(values),
            );
            if let Some(messages) = messages {
                for (index, message) in messages.into_iter().enumerate() {
                    let selector_message = message.clone();
                    content = content.child(
                        div()
                            .id((
                                gpui::ElementId::from(eid.clone()),
                                format!("i18n-message-{index}"),
                            ))
                            .role(Role::Label)
                            .aria_label(message.clone())
                            .debug_selector(move || {
                                format!("i18n-message-{index}-{selector_message}")
                            })
                            .child(Label::new(message)),
                    );
                }
            }
            let mut files = v_stack().gap_1();
            for (index, item) in extract_item_objects(node).into_iter().enumerate() {
                let label = obj_str(&item, &["label"]).unwrap_or_else(|| format!("Item {index}"));
                let detail = obj_str(&item, &["content"]).unwrap_or_default();
                let icon = icon_by_name(obj_str(&item, &["icon"]).as_deref(), IconName::File);
                let selector_label = label.clone();
                let selector_detail = detail.clone();
                files = files.child(
                    div()
                        .debug_selector(move || {
                            format!("i18n-file-{index}-{selector_label}-{selector_detail}")
                        })
                        .child(
                            dir.align(
                                dir.row(div().flex().items_center().justify_between().gap_2())
                                    .child(
                                        h_stack()
                                            .items_center()
                                            .gap_1()
                                            .child(Icon::new(icon).size(IconSize::Sm))
                                            .child(Label::new(label)),
                                    )
                                    .child(Caption::new(detail)),
                            ),
                        ),
                );
            }
            let locale_resolved_tag = locale_tag.clone();
            dir.align(
                div()
                    .id(eid.clone())
                    .debug_selector(move || {
                        format!(
                            "locale-resolved-{locale_resolved_tag}-{}",
                            if dir == Direction::Rtl { "rtl" } else { "ltr" }
                        )
                    })
                    .child(content)
                    .when_some(validation_error, |stack, error| {
                        stack.child(
                            div()
                                .id((gpui::ElementId::from(eid.clone()), "i18n-error"))
                                .role(Role::Alert)
                                .aria_label(error.clone())
                                .debug_selector(|| "i18n-provider-error".into())
                                .child(Label::new(error)),
                        )
                    })
                    .child(files),
            )
            .into_any_element()
        }

        "i18n/LocaleNumber" => {
            let (loc, fallback) = resolved_locale(view_state, &sk, node);
            let decimals = prop_f64(node, "decimals").unwrap_or(2.0).clamp(0.0, 6.0) as usize;
            let val = finite_or(prop_f64(node, "value").unwrap_or(1234.56), 1234.56);
            let number = loc.number(val, decimals);
            let number_label = number.clone();
            let mut choices = extract_choices(node);
            if choices.is_empty() {
                choices = LOCALES.iter().map(|l| Choice::new(l.tag, l.name)).collect();
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            v_stack()
                .gap_2()
                .child(
                    Select::new((id, "ln-sel"), choices)
                        .selected(loc.tag)
                        .on_change(move |next, _, cx| {
                            emit_event(&v1, &sk1, &nt1, "change", json!(next.to_string()), cx);
                        }),
                )
                .child(
                    div()
                        .debug_selector(move || format!("locale-resolved-{}", loc.tag))
                        .child(
                            div()
                                .debug_selector(move || format!("locale-number-{number}"))
                                .child(Label::new(number_label)),
                        ),
                )
                .when_some(fallback, |stack, requested| {
                    stack.child(
                        div()
                            .debug_selector(|| "locale-fallback-notice".into())
                            .child(Label::new(format!(
                                "Unsupported locale {requested:?}; using {}.",
                                loc.tag
                            ))),
                    )
                })
                .into_any_element()
        }

        "i18n/RTL layout" => {
            let rtl = view_state
                .value(&sk)
                .and_then(Value::as_bool)
                .unwrap_or_else(|| prop_bool(node, "rtl"));
            let dir = if rtl { Direction::Rtl } else { Direction::Ltr };
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let sw = Switch::new((id, "rtl-sw"), rtl)
                .label("Right-to-left")
                .disabled(disabled)
                .on_change(move |next, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(next), cx);
                });
            let mut rows = v_stack().gap_1();
            for (ix, it) in extract_item_objects(node).iter().enumerate() {
                let lbl = obj_str(it, &["label"]).unwrap_or_else(|| format!("Item {}", ix + 1));
                let note = obj_str(it, &["content"]).unwrap_or_default();
                rows = rows.child(
                    dir.align(
                        dir.row(div().flex().items_center().justify_between().gap_2().p_2())
                            .child(Label::new(lbl))
                            .child(Caption::new(note)),
                    ),
                );
            }
            v_stack().gap_2().child(sw).child(rows).into_any_element()
        }

        // ---------------- interaction ----------------
        "interaction/Autofocus" => {
            let ti = held_input(
                SharedString::from(format!("{eid}-af")),
                &prop_str(node, "value").unwrap_or_default(),
                &prop_str(node, "placeholder").unwrap_or_else(|| "Autofocused field".into()),
                None,
                disabled,
                view_state,
                &sk,
                &ntype,
                window,
                cx,
                view,
            );
            let items = extract_item_objects(node);
            let mut tg = ToggleGroup::new((id, "tg")).disabled(disabled);
            if items.is_empty() {
                tg = tg.item(ToggleItem::new("bold").label("Bold"));
            } else {
                for (ix, it) in items.iter().enumerate() {
                    let lbl = obj_str(it, &["label"]).unwrap_or_else(|| format!("Opt {ix}"));
                    let val = obj_str(it, &["value"]).unwrap_or_else(|| lbl.clone());
                    tg = tg.item(ToggleItem::new(val).label(lbl));
                }
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            v_stack()
                .gap_2()
                .child(Input::new(&ti))
                .child(tg.on_change(move |picked, _, cx| {
                    let vals: Vec<Value> = picked.iter().map(|s| json!(s.to_string())).collect();
                    emit_event(&v1, &sk1, &nt1, "change", Value::Array(vals), cx);
                }))
                .into_any_element()
        }

        "interaction/Draggable" => {
            let mut sl = SortableList::new(id);
            let items = extract_item_objects(node);
            if items.is_empty() {
                sl = sl
                    .row("item-0", ListItem::new("dr-0", "First item"))
                    .row("item-1", ListItem::new("dr-1", "Second item"));
            } else {
                for (ix, it) in items.iter().enumerate() {
                    let lbl = obj_str(it, &["label"]).unwrap_or_else(|| format!("Item {}", ix + 1));
                    let val = obj_str(it, &["value"]).unwrap_or_else(|| format!("dr-{ix}"));
                    sl = sl.row(
                        val,
                        ListItem::new(SharedString::from(format!("{eid}-dr-{ix}")), lbl),
                    );
                }
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            sl.on_reorder(move |from, to, _, cx| {
                emit_event(
                    &v1,
                    &sk1,
                    &nt1,
                    "change",
                    json!({ "from": from, "to": to }),
                    cx,
                );
            })
            .into_any_element()
        }

        "interaction/Hotkeys" => {
            let bindings = arr_objs(node, "bindings");
            let mut shortcuts: Vec<Shortcut> = Vec::new();
            let mut row = h_stack().flex_wrap().gap_2();
            for (ix, b) in bindings.iter().enumerate() {
                let lbl = obj_str(b, &["label"]).unwrap_or_else(|| format!("Action {}", ix + 1));
                let keys = obj_str(b, &["keys"]).unwrap_or_else(|| "Meta+K".into());
                let act = obj_str(b, &["action"]).unwrap_or_else(|| lbl.clone());
                shortcuts.push(Shortcut {
                    group: "Hotkeys".into(),
                    name: lbl.clone().into(),
                    keys: keys.into(),
                });
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                row = row.child(
                    Button::new(SharedString::from(format!("{eid}-hk-{ix}")), lbl)
                        .variant(button_variant(prop_str(node, "buttonVariant").as_deref()))
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            emit_event(&v1, &sk1, &nt1, "ely:action", json!(act), cx);
                        }),
                );
            }
            if shortcuts.is_empty() {
                shortcuts.push(Shortcut {
                    group: "Hotkeys".into(),
                    name: non_empty_or(&best_label(node), "Trigger").into(),
                    keys: "Meta+S".into(),
                });
            }
            let search_in = held_input(
                SharedString::from(format!("{eid}-hk-search")),
                "",
                "Filter shortcuts",
                None,
                disabled,
                view_state,
                &format!("{sk}:search"),
                &ntype,
                window,
                cx,
                view,
            );
            v_stack()
                .gap_2()
                .child(row)
                .child(KeyboardShortcutsList::new(shortcuts, &search_in))
                .into_any_element()
        }

        "interaction/LongPress" => {
            let lbl = non_empty_or(&best_label(node), "Hold to trigger");
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let v2 = view.clone();
            let sk2 = sk.clone();
            let nt2 = ntype.clone();
            Pressable::new(id, move |_, _, cx| {
                let theme = cx.theme();
                div()
                    .px_3()
                    .py_2()
                    .rounded(theme.radius(Radius::Md))
                    .border_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.surface)
                    .child(Label::new(lbl.clone()))
                    .into_any_element()
            })
            .on_press(move |_, cx| {
                emit_event(&v1, &sk1, &nt1, "click", json!("press"), cx);
            })
            .on_long_press(move |_, cx| {
                emit_event(&v2, &sk2, &nt2, "ely:action", json!("long-press"), cx);
            })
            .into_any_element()
        }

        "interaction/Undo" => {
            let count_state =
                window.use_keyed_state(SharedString::from(format!("{eid}-undo-n")), cx, |_, _| {
                    prop_f64(node, "value").unwrap_or(0.0) as i64
                });
            let cur = *count_state.read(cx);
            let st1 = count_state.clone();
            let st2 = count_state;
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let v2 = view.clone();
            let sk2 = sk.clone();
            let nt2 = ntype.clone();
            let undo_lbl = prop_str(node, "undoLabel").unwrap_or_else(|| "Undo".into());
            let redo_lbl = prop_str(node, "redoLabel").unwrap_or_else(|| "Redo".into());
            h_stack()
                .gap_2()
                .items_center()
                .child(
                    ButtonGroup::new()
                        .button(
                            Button::new((id.clone(), "undo"), undo_lbl)
                                .disabled(disabled)
                                .on_click(move |_, _, cx| {
                                    st1.update(cx, |n, cx| {
                                        *n -= 1;
                                        cx.notify();
                                    });
                                    emit_event(&v1, &sk1, &nt1, "change", json!(cur - 1), cx);
                                }),
                        )
                        .button(
                            Button::new((id, "redo"), redo_lbl)
                                .disabled(disabled)
                                .on_click(move |_, _, cx| {
                                    st2.update(cx, |n, cx| {
                                        *n += 1;
                                        cx.notify();
                                    });
                                    emit_event(&v2, &sk2, &nt2, "change", json!(cur + 1), cx);
                                }),
                        ),
                )
                .child(Badge::new(format!("State {cur}")))
                .into_any_element()
        }

        "interaction/VirtualScroller" => {
            let count = prop_f64(node, "count")
                .filter(|c| c.is_finite() && *c >= 1.0)
                .unwrap_or(100.0)
                .min(50_000.0) as usize;
            let prefix = prop_str(node, "rowPrefix").unwrap_or_else(|| "Row".into());
            let eid_row = eid.clone();
            let vl = VirtualList::new((id.clone(), "vl"), count, move |ix, _, _| {
                ListItem::new(
                    SharedString::from(format!("{eid_row}-vs-{ix}")),
                    format!("{prefix} {}", ix + 1),
                )
                .into_any_element()
            })
            .w_full()
            .h(px(180.));
            let panes = arr_objs(node, "panes");
            if panes.len() >= 2 {
                let mut ss = ScrollSync::new((id, "sync"), Axis::Vertical);
                for (pix, pane) in panes.iter().take(2).enumerate() {
                    let mut col = v_stack().gap_1().p_2();
                    if let Some(items) = pane.get("items").and_then(Value::as_array) {
                        for (ix, it) in items.iter().enumerate() {
                            let lbl = it
                                .as_object()
                                .and_then(|m| obj_str(m, &["label"]))
                                .unwrap_or_else(|| format!("Line {}", ix + 1));
                            col = col.child(ListItem::new(
                                SharedString::from(format!("{eid}-ss-{pix}-{ix}")),
                                lbl,
                            ));
                        }
                    }
                    ss = ss.pane(col);
                }
                v_stack()
                    .gap_2()
                    .child(vl)
                    .child(div().h(px(120.)).child(ss))
                    .into_any_element()
            } else {
                vl.into_any_element()
            }
        }
        _ => return None,
    };
    Some(el)
}
