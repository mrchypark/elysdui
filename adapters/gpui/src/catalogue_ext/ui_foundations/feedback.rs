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
        "buttons/QuickActions"
            | "feedback/Countdown"
            | "feedback/ErrorBoundary"
            | "feedback/Notification"
            | "feedback/Toast"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let disabled = prop_disabled(node);

    let el: AnyElement = match kind {
        "buttons/QuickActions" => {
            let items = extract_item_objects(node);
            let mut qa = QuickActions::new(eid);
            if items.is_empty() {
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                let label = non_empty_or(&best_label(node), "Quick action");
                qa = qa.action(QuickAction::new(IconName::Zap, label, move |_, cx| {
                    emit_event(&v, &nid, &ntype, "click", json!("action"), cx);
                }));
            } else {
                for (idx, item) in items.iter().enumerate() {
                    let label = str_from_obj(item, &["label", "title", "value"])
                        .unwrap_or_else(|| format!("Action {}", idx + 1));
                    let icon =
                        icon_by_name(item.get("icon").and_then(Value::as_str), IconName::Sparkles);
                    let act = str_from_obj(item, &["action", "value"]).unwrap_or(label.clone());
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let mut qa_item = QuickAction::new(icon, label, move |_, cx| {
                        emit_event(&v, &nid, &ntype, "click", json!(act), cx);
                    });
                    if let Some(note) = str_from_obj(item, &["note", "description"]) {
                        qa_item = qa_item.note(note);
                    }
                    if let Some(raw_sc) = item
                        .get("shortcutKeys")
                        .or_else(|| item.get("shortcut"))
                        .and_then(Value::as_str)
                        && let Some(norm) = normalize_keystroke(raw_sc)
                    {
                        qa_item = qa_item.shortcut(&norm);
                    }
                    qa = qa.action(qa_item);
                }
            }
            qa.into_any_element()
        }
        "feedback/Countdown" => {
            let clocks = node
                .props
                .get("clocks")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if !clocks.is_empty() {
                let mut row = h_stack().flex_wrap().gap_4();
                for (idx, c) in clocks.iter().enumerate() {
                    let lbl = c.get("label").and_then(Value::as_str).unwrap_or("Clock");
                    let mode = c.get("mode").and_then(Value::as_str).unwrap_or("countdown");
                    let secs = c
                        .get("value")
                        .and_then(value_to_f64)
                        .unwrap_or(10.0)
                        .clamp(0.0, 86_400.0 * 365.0) as u64;
                    let face: AnyElement = if mode == "timer" {
                        Timer::new(
                            SharedString::from(format!("{eid}-tm-{idx}")),
                            Instant::now(),
                        )
                        .size(TextSize::Lg)
                        .into_any_element()
                    } else {
                        let v = view.clone();
                        let nid = node.id.clone();
                        let ntype = node.node_type.clone();
                        Countdown::new(
                            SharedString::from(format!("{eid}-cd-{idx}")),
                            Instant::now() + Duration::from_secs(secs.max(1)),
                        )
                        .size(TextSize::Lg)
                        .on_done(move |_, cx| {
                            emit_event(&v, &nid, &ntype, "ely:action", json!("done"), cx);
                        })
                        .into_any_element()
                    };
                    row = row.child(
                        v_stack()
                            .gap_1()
                            .child(Caption::new(lbl.to_owned()))
                            .child(face),
                    );
                }
                row.into_any_element()
            } else {
                let secs = prop_f64(node, "value")
                    .unwrap_or(10.0)
                    .clamp(1.0, 86_400.0 * 365.0) as u64;
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                Countdown::new(eid, Instant::now() + Duration::from_secs(secs))
                    .on_done(move |_, cx| {
                        emit_event(&v, &nid, &ntype, "ely:action", json!("done"), cx);
                    })
                    .into_any_element()
            }
        }
        "feedback/ErrorBoundary" => {
            let recovered =
                view_state.value(&state_key).and_then(Value::as_str) == Some("recovered");
            let err_msg = prop_str(node, "error").or_else(|| prop_str(node, "demoError"));
            let res: Result<AnyElement, _> = if let Some(err) = err_msg.filter(|_| !recovered) {
                let detail = prop_str(node, "detail")
                    .or_else(|| prop_str(node, "demoDetail"))
                    .unwrap_or_default();
                let full = if detail.is_empty() {
                    err
                } else {
                    format!("{err}: {detail}")
                };
                Err(UiError(full).into())
            } else {
                let body = best_body(node).unwrap_or_else(|| "Content loaded.".into());
                Ok(Paragraph::new(body).into_any_element())
            };
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            ErrorBoundary::new(eid, res)
                .disabled(prop_disabled(node))
                .on_retry(move |_, cx| {
                    emit_event(&v, &sk, &ntype, "change", json!("recovered"), cx);
                })
                .into_any_element()
        }
        "feedback/Notification" => {
            let items = extract_item_objects(node);
            if items.is_empty() {
                let title = non_empty_or(&best_title(node), "Notification");
                let icon = icon_by_name(prop_str(node, "icon").as_deref(), IconName::Bell);
                let mut n = Notification::new(eid, icon, title).unread(prop_bool(node, "unread"));
                if let Some(body) = best_body(node) {
                    n = n.body(body);
                }
                if let Some(time) = prop_str(node, "time") {
                    n = n.time(time);
                }
                n.into_any_element()
            } else {
                let mut grouped: BTreeMap<String, Vec<Notification>> = BTreeMap::new();
                for (idx, item) in items.iter().enumerate() {
                    let group =
                        str_from_obj(item, &["group"]).unwrap_or_else(|| "Notifications".into());
                    let title = str_from_obj(item, &["label", "title"])
                        .unwrap_or_else(|| format!("Notification {}", idx + 1));
                    let icon =
                        icon_by_name(item.get("icon").and_then(Value::as_str), IconName::Bell);
                    let mut n = Notification::new(
                        SharedString::from(format!("{eid}-n-{idx}")),
                        icon,
                        title,
                    )
                    .unread(item.get("unread").and_then(Value::as_bool) == Some(true));
                    if let Some(body) = str_from_obj(item, &["content", "body", "text"]) {
                        n = n.body(body);
                    }
                    if let Some(time) = str_from_obj(item, &["time"]) {
                        n = n.time(time);
                    }
                    if let Some(actions) = item.get("actions").and_then(Value::as_array) {
                        for (a_idx, act) in actions.iter().enumerate() {
                            let alabel = act
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or("Open")
                                .to_owned();
                            let aval = act
                                .get("action")
                                .or_else(|| act.get("value"))
                                .and_then(Value::as_str)
                                .unwrap_or(&alabel)
                                .to_owned();
                            let v = view.clone();
                            let nid = node.id.clone();
                            let ntype = node.node_type.clone();
                            n = n.action(
                                Button::new(
                                    SharedString::from(format!("{eid}-na-{idx}-{a_idx}")),
                                    alabel,
                                )
                                .size(ControlSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_, _, cx| {
                                    emit_event(&v, &nid, &ntype, "ely:action", json!(aval), cx);
                                }),
                            );
                        }
                    }
                    grouped.entry(group).or_default().push(n);
                }
                let v_read = view.clone();
                let nid_read = node.id.clone();
                let ntype_read = node.node_type.clone();
                let v_clr = view.clone();
                let nid_clr = node.id.clone();
                let ntype_clr = node.node_type.clone();
                let mut center = NotificationCenter::new(eid)
                    .on_read_all(move |_, cx| {
                        emit_event(
                            &v_read,
                            &nid_read,
                            &ntype_read,
                            "ely:action",
                            json!("read-all"),
                            cx,
                        );
                    })
                    .on_clear(move |_, cx| {
                        emit_event(
                            &v_clr,
                            &nid_clr,
                            &ntype_clr,
                            "ely:action",
                            json!("clear"),
                            cx,
                        );
                    });
                for (group, list) in grouped {
                    center = center.group(group, list);
                }
                div().w_full().h(px(300.)).child(center).into_any_element()
            }
        }
        "feedback/Toast" => {
            let toaster = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "toaster"),
                cx,
                |_, _| Toaster::default(),
            );
            let items = extract_item_objects(node);
            let triggers = node
                .props
                .get("triggers")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut row = h_stack().flex_wrap().gap_2();
            if !triggers.is_empty() {
                for (idx, tr) in triggers.iter().enumerate() {
                    let tlabel = tr
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or("Show toast")
                        .to_owned();
                    let t_idx = tr
                        .get("value")
                        .and_then(Value::as_str)
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(idx);
                    let spec = items.get(t_idx).cloned();
                    let toaster = toaster.clone();
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let msg_title = spec
                        .as_ref()
                        .and_then(|s| str_from_obj(s, &["label", "title"]))
                        .unwrap_or_else(|| tlabel.clone());
                    let msg_body = spec
                        .as_ref()
                        .and_then(|s| str_from_obj(s, &["content", "body", "text"]));
                    let sev = spec
                        .as_ref()
                        .and_then(|s| s.get("severity").and_then(Value::as_str))
                        .map(|s| parse_severity(Some(s)));
                    let is_undo = spec
                        .as_ref()
                        .and_then(|s| s.get("undo").and_then(Value::as_bool))
                        == Some(true);
                    let act_lbl = spec
                        .as_ref()
                        .and_then(|s| str_from_obj(s, &["actionLabel"]));
                    row = row.child(
                        Button::new(SharedString::from(format!("{eid}-tr-{idx}")), tlabel)
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Secondary)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                let mut toast = Toast::new(msg_title.clone())
                                    .stay(Some(Duration::from_secs(5)));
                                if let Some(b) = &msg_body {
                                    toast = toast.body(b.clone());
                                }
                                if let Some(s) = sev {
                                    toast = toast.severity(s);
                                }
                                if is_undo {
                                    let v2 = v.clone();
                                    let nid2 = nid.clone();
                                    let ntype2 = ntype.clone();
                                    toast = toast.undo(move |_, cx| {
                                        emit_event(
                                            &v2,
                                            &nid2,
                                            &ntype2,
                                            "ely:action",
                                            json!("undo"),
                                            cx,
                                        );
                                    });
                                } else if let Some(al) = &act_lbl {
                                    let v2 = v.clone();
                                    let nid2 = nid.clone();
                                    let ntype2 = ntype.clone();
                                    let al_val = al.clone();
                                    toast = toast.action(al.clone(), move |_, cx| {
                                        emit_event(
                                            &v2,
                                            &nid2,
                                            &ntype2,
                                            "ely:action",
                                            json!(al_val),
                                            cx,
                                        );
                                    });
                                }
                                toaster.update(cx, |t, cx| {
                                    t.push(toast, cx);
                                });
                                emit_event(&v, &nid, &ntype, "click", json!(msg_title), cx);
                            }),
                    );
                }
            } else {
                let title = non_empty_or(&best_title(node), "Toast");
                let label = non_empty_or(&best_label(node), "Show toast");
                let toaster = toaster.clone();
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                row = row.child(
                    Button::new(SharedString::from(format!("{eid}-tr")), label)
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Secondary)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            toaster.update(cx, |t, cx| {
                                t.push(Toast::new(title.clone()), cx);
                            });
                            emit_event(&v, &nid, &ntype, "click", json!(title), cx);
                        }),
                );
            }
            v_stack()
                .gap_2()
                .child(row)
                .child(ToastViewport::new(
                    SharedString::from(format!("{eid}-vp")),
                    &toaster,
                ))
                .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
