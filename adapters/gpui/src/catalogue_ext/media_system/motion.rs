use super::*;

pub(super) fn render_motion(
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

    let el: AnyElement = match kind {
        "motion/AnimatePresence" => {
            let init_rows: Vec<(String, String, bool)> = extract_item_objects(node)
                .into_iter()
                .take(MAX_ANIMATE_PRESENCE_ROWS)
                .enumerate()
                .map(|(ix, item)| {
                    let key = item
                        .get("value")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("row-{ix}"));
                    let label = item
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or(&key)
                        .to_owned();
                    (key, label, true)
                })
                .collect();
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "presence"),
                cx,
                |_, _| {
                    if init_rows.is_empty() {
                        vec![("item-0".into(), "Item".into(), true)]
                    } else {
                        init_rows
                    }
                },
            );
            let add_pool: Vec<(String, String)> = parse_json_array(node, "addItems")
                .into_iter()
                .take(MAX_ANIMATE_PRESENCE_ROWS)
                .enumerate()
                .map(|(ix, item)| {
                    let key = item
                        .get("value")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("add-{ix}"));
                    let label = item
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or(&key)
                        .to_owned();
                    (key, label)
                })
                .collect();
            let list = state.read(cx).clone();
            let row_limit_reached = list.len() >= MAX_ANIMATE_PRESENCE_ROWS;
            let st_gone = state.clone();
            let mut ap = AnimatePresence::new(eid.clone()).on_gone(move |gone_key, _, cx| {
                st_gone.update(cx, |rows, cx| {
                    rows.retain(|(k, _, _)| k != gone_key.as_ref());
                    cx.notify();
                });
            });
            let colors = cx.theme().colors.clone();
            let radius = cx.theme().radius(Radius::Md);
            for (k, lbl, shown) in list {
                let st_rm = state.clone();
                let v_rm = view.clone();
                let sk_rm = sk.clone();
                let nt_rm = ntype.clone();
                let k_rm = k.clone();
                let row = h_stack()
                    .justify_between()
                    .px_3()
                    .py_2()
                    .rounded(radius)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .child(Label::new(lbl))
                    .child(
                        IconButton::new(SharedString::from(format!("{eid}-rm-{k}")), IconName::X)
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Sm)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                st_rm.update(cx, |rows, cx| {
                                    for row in rows.iter_mut() {
                                        if row.0 == k_rm {
                                            row.2 = false;
                                        }
                                    }
                                    cx.notify();
                                });
                                emit_event(
                                    &v_rm,
                                    &sk_rm,
                                    &nt_rm,
                                    "change",
                                    json!({"remove": k_rm}),
                                    cx,
                                );
                            }),
                    );
                ap = ap.row(k, shown, row);
            }
            let add_lbl = prop_str(node, "addLabel").unwrap_or_else(|| "Add".into());
            let st_add = state.clone();
            let v_add = view.clone();
            let id_add = nid.clone();
            let nt_add = ntype.clone();
            v_stack()
                .gap_2()
                .child(ap)
                .child(
                    Button::new(SharedString::from(format!("{eid}-add")), add_lbl)
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Sm)
                        .disabled(disabled || row_limit_reached)
                        .on_click(move |_, _, cx| {
                            st_add.update(cx, |rows, cx| {
                                if rows.len() >= MAX_ANIMATE_PRESENCE_ROWS {
                                    return;
                                }
                                let ix = rows.len();
                                let (k, lbl) = add_pool
                                    .get(ix % add_pool.len().max(1))
                                    .cloned()
                                    .unwrap_or_else(|| (format!("tag-{ix}"), format!("Item {ix}")));
                                let key = fresh_presence_key(rows, &k);
                                rows.push((key, lbl, true));
                                cx.notify();
                            });
                            emit_event(&v_add, &id_add, &nt_add, "click", json!("add"), cx);
                        }),
                )
                .into_any_element()
        }
        "motion/Blink" => {
            let turn =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "turn"), cx, |_, _| {
                    0usize
                });
            let cur = *turn.read(cx);
            let text = best_body(node)
                .or_else(|| prop_str(node, "label"))
                .unwrap_or_else(|| "Cue".into());
            let inner = match ntype.as_str() {
                "motion/Flash" => Flash::new(gpui::ElementId::from(eid.clone()), cur)
                    .px_3()
                    .py_2()
                    .rounded(cx.theme().radius(Radius::Md))
                    .child(Label::new(text))
                    .into_any_element(),
                "motion/Shake" => Shake::new(gpui::ElementId::from(eid.clone()), cur)
                    .px_3()
                    .py_2()
                    .child(Label::new(text))
                    .into_any_element(),
                _ => Blink::new(eid.clone())
                    .px_3()
                    .py_2()
                    .child(Label::new(text))
                    .into_any_element(),
            };
            if let Some(act) = prop_str(node, "actionLabel").filter(|s| !s.is_empty()) {
                let st = turn.clone();
                let v = view.clone();
                let id = nid.clone();
                let nt = ntype.clone();
                h_stack()
                    .gap_2()
                    .child(inner)
                    .child(
                        Button::new(SharedString::from(format!("{eid}-cue")), act)
                            .variant(ButtonVariant::Secondary)
                            .size(ControlSize::Sm)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                st.update(cx, |n, cx| {
                                    *n += 1;
                                    cx.notify();
                                });
                                emit_event(&v, &id, &nt, "click", json!("trigger"), cx);
                            }),
                    )
                    .into_any_element()
            } else {
                inner
            }
        }
        "motion/Flip" => {
            let init_items: Vec<(String, String)> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    let k = item
                        .get("value")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("f-{ix}"));
                    let l = item
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or(&k)
                        .to_owned();
                    (k, l)
                })
                .collect();
            let state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "flip"), cx, |_, _| {
                    if init_items.is_empty() {
                        vec![("a".into(), "First".into()), ("b".into(), "Second".into())]
                    } else {
                        init_items
                    }
                });
            let colors = cx.theme().colors.clone();
            let mut flip = Flip::new(eid.clone());
            for (k, lbl) in state.read(cx).iter() {
                flip = flip.row(
                    k.clone(),
                    div()
                        .px_3()
                        .py_2()
                        .border_b_1()
                        .border_color(colors.border)
                        .bg(colors.surface)
                        .child(Label::new(lbl.clone())),
                );
            }
            let st = state.clone();
            let v = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            v_stack()
                .gap_2()
                .child(flip)
                .child(
                    Button::new(SharedString::from(format!("{eid}-shuf")), "Shuffle")
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Sm)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            st.update(cx, |rows, cx| {
                                if rows.len() > 1 {
                                    rows.rotate_left(1);
                                }
                                cx.notify();
                            });
                            emit_event(&v, &sk1, &nt1, "change", json!("shuffle"), cx);
                        }),
                )
                .into_any_element()
        }
        "motion/Glow" => {
            let label = non_empty_or(&best_body(node).unwrap_or_else(|| best_label(node)), "Glow");
            let theme = cx.theme();
            let pill = div()
                .px_3()
                .py_2()
                .rounded(theme.radius(Radius::Md))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.surface)
                .child(Label::new(label));
            if ntype == "motion/Pulse" {
                Pulse::new(eid.clone()).child(pill).into_any_element()
            } else {
                Glow::new(eid.clone())
                    .rounded(theme.radius(Radius::Md))
                    .child(pill)
                    .into_any_element()
            }
        }
        "motion/LazyLoad" => {
            let label = non_empty_or(&best_label(node), "Lazy loaded content");
            let colors = cx.theme().colors.clone();
            let radius = cx.theme().radius(Radius::Md);
            LazyLoad::new(gpui::ElementId::from(eid.clone()), px(72.), move |_, _| {
                div()
                    .p_3()
                    .rounded(radius)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .child(Label::new(label))
            })
            .into_any_element()
        }
        "motion/LoadingOverlay" => {
            let loading_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "loading"),
                cx,
                |_, _| prop_bool(node, "loading"),
            );
            let loading = *loading_state.read(cx);
            let mut list = v_stack().gap_1().p_3();
            let items = extract_item_objects(node);
            if items.is_empty() {
                list = list.child(Label::new(non_empty_or(
                    &best_body(node).unwrap_or_default(),
                    "Content",
                )));
            } else {
                for item in items {
                    let lbl = item.get("label").and_then(Value::as_str).unwrap_or("Item");
                    list = list.child(Label::new(lbl.to_owned()));
                }
            }
            let mut overlay = LoadingOverlay::new(gpui::ElementId::from(eid.clone()), loading)
                .rounded(cx.theme().radius(Radius::Md))
                .border_1()
                .border_color(cx.theme().colors.border)
                .child(list);
            if let Some(lbl) = prop_str(node, "loadingLabel").filter(|s| !s.is_empty()) {
                overlay = overlay.label(lbl);
            }
            let act_lbl = prop_str(node, "actionLabel").unwrap_or_else(|| "Toggle loading".into());
            let st = loading_state.clone();
            let v = view.clone();
            let id = nid.clone();
            let nt = ntype.clone();
            v_stack()
                .gap_2()
                .child(overlay)
                .child(
                    Button::new(SharedString::from(format!("{eid}-tog")), act_lbl)
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Sm)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            let next = st.update(cx, |b, cx| {
                                *b = !*b;
                                cx.notify();
                                *b
                            });
                            emit_event(&v, &id, &nt, "change", json!(next), cx);
                        }),
                )
                .into_any_element()
        }
        "motion/Marquee" => {
            let mut labels: Vec<String> = extract_item_objects(node)
                .into_iter()
                .filter_map(|it| {
                    it.get("label")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                })
                .collect();
            if labels.is_empty() {
                labels.push(non_empty_or(
                    &best_body(node).unwrap_or_else(|| best_label(node)),
                    "Marquee",
                ));
            }
            let joined = labels.join("   ·   ");
            Marquee::new(gpui::ElementId::from(eid.clone()), move || {
                div().px_4().py_2().child(Label::new(joined.clone()))
            })
            .w_full()
            .into_any_element()
        }
        "motion/ParticleBackground" => {
            let text = non_empty_or(
                &best_body(node).unwrap_or_else(|| best_label(node)),
                "Background",
            );
            let theme = cx.theme();
            let r = theme.radius(Radius::Lg);
            if ntype == "motion/AnimatedGradient" {
                AnimatedGradient::new(eid.clone())
                    .w_full()
                    .min_h(px(88.))
                    .rounded(r)
                    .p_4()
                    .child(Label::new(text))
                    .into_any_element()
            } else {
                ParticleBackground::new(eid.clone())
                    .w_full()
                    .min_h(px(88.))
                    .rounded(r)
                    .border_1()
                    .border_color(theme.colors.border)
                    .p_4()
                    .child(Label::new(text))
                    .into_any_element()
            }
        }
        "motion/RefreshIndicator" => {
            if ntype == "motion/TypingIndicator" {
                let who = node
                    .props
                    .get("typing")
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(|v| v.get("who"))
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned);
                let mut ti = TypingIndicator::new(eid.clone());
                if let Some(w) = prop_str(node, "who").or(who).filter(|s| !s.is_empty()) {
                    ti = ti.who(w);
                }
                ti.into_any_element()
            } else {
                let phase_state = window.use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "refresh"),
                    cx,
                    |_, _| 0u8,
                );
                let phase = match *phase_state.read(cx) % 4 {
                    0 => Refresh::Pulling(0.75),
                    1 => Refresh::Refreshing,
                    2 => Refresh::Done,
                    _ => Refresh::Idle,
                };
                let st = phase_state.clone();
                let v = view.clone();
                let id = nid.clone();
                let nt = ntype.clone();
                let act = prop_str(node, "actionLabel").unwrap_or_else(|| "Refresh".into());
                h_stack()
                    .gap_3()
                    .child(RefreshIndicator::new(
                        gpui::ElementId::from(eid.clone()),
                        phase,
                    ))
                    .child(
                        Button::new(SharedString::from(format!("{eid}-act")), act)
                            .variant(ButtonVariant::Secondary)
                            .size(ControlSize::Sm)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                st.update(cx, |p, cx| {
                                    *p = (*p + 1) % 4;
                                    cx.notify();
                                });
                                emit_event(&v, &id, &nt, "ely:action", json!("refresh"), cx);
                            }),
                    )
                    .into_any_element()
            }
        }
        "motion/Reorder" => {
            let init_rows: Vec<(String, String)> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    let k = item
                        .get("value")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("r-{ix}"));
                    let l = item
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or(&k)
                        .to_owned();
                    (k, l)
                })
                .collect();
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "reorder"),
                cx,
                |_, _| {
                    if init_rows.is_empty() {
                        vec![("0".into(), "First".into()), ("1".into(), "Second".into())]
                    } else {
                        init_rows
                    }
                },
            );
            let colors = cx.theme().colors.clone();
            let mut reorder = Reorder::new(eid.clone());
            for (k, lbl) in state.read(cx).iter() {
                reorder = reorder.row(
                    k.clone(),
                    h_stack()
                        .justify_between()
                        .px_3()
                        .py_2()
                        .border_b_1()
                        .border_color(colors.border)
                        .bg(colors.surface)
                        .child(Label::new(lbl.clone()))
                        .child(
                            Icon::new(IconName::GripVertical)
                                .size(IconSize::Sm)
                                .color(colors.fg_subtle),
                        ),
                );
            }
            if !disabled {
                let st = state.clone();
                let v = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                reorder = reorder.on_reorder(move |from, to, _, cx| {
                    st.update(cx, |rows, cx| {
                        if from < rows.len() && to < rows.len() {
                            let item = rows.remove(from);
                            rows.insert(to, item);
                            cx.notify();
                        }
                    });
                    emit_event(
                        &v,
                        &sk1,
                        &nt1,
                        "change",
                        json!({"from": from, "to": to}),
                        cx,
                    );
                });
            }
            reorder.into_any_element()
        }
        "motion/Ripple" => {
            let bursts_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "bursts"),
                cx,
                |_, _| 0usize,
            );
            let bursts = *bursts_state.read(cx);
            let label = non_empty_or(&best_label(node), "Press anywhere");
            let theme = cx.theme();
            let ripple = Ripple::new(eid.clone())
                .w_full()
                .min_h(px(72.))
                .rounded(theme.radius(Radius::Lg))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.surface)
                .flex()
                .items_center()
                .justify_center()
                .child(Label::new(label));
            if ntype == "motion/Confetti" || prop_bool(node, "confetti") {
                let st = bursts_state.clone();
                let v = view.clone();
                let id = nid.clone();
                let nt = ntype.clone();
                div()
                    .relative()
                    .w_full()
                    .child(ripple)
                    .child(Confetti::new(
                        SharedString::from(format!("{eid}-confetti")),
                        bursts,
                    ))
                    .child(
                        div().pt_2().child(
                            Button::new(SharedString::from(format!("{eid}-cel")), "Celebrate")
                                .variant(ButtonVariant::Secondary)
                                .size(ControlSize::Sm)
                                .disabled(disabled)
                                .on_click(move |_, _, cx| {
                                    st.update(cx, |b, cx| {
                                        *b += 1;
                                        cx.notify();
                                    });
                                    emit_event(&v, &id, &nt, "click", json!("celebrate"), cx);
                                }),
                        ),
                    )
                    .into_any_element()
            } else {
                ripple.into_any_element()
            }
        }
        "motion/Shimmer" => {
            let loaded_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "loaded"),
                cx,
                |_, _| false,
            );
            let loaded = *loaded_state.read(cx);
            let content_box = if loaded {
                Card::new()
                    .header(CardHeader::new(non_empty_or(
                        &prop_str(node, "contentTitle").unwrap_or_default(),
                        "Loaded",
                    )))
                    .child(Paragraph::new(best_body(node).unwrap_or_default()))
                    .into_any_element()
            } else {
                Shimmer::new(eid.clone())
                    .w_full()
                    .rounded(cx.theme().radius(Radius::Lg))
                    .child(SkeletonCard::new(SharedString::from(format!("{eid}-skel"))))
                    .into_any_element()
            };
            let act = prop_str(node, "actionLabel").unwrap_or_else(|| "Load".into());
            let st = loaded_state.clone();
            let v = view.clone();
            let id = nid.clone();
            let nt = ntype.clone();
            v_stack()
                .gap_2()
                .child(content_box)
                .child(
                    Button::new(SharedString::from(format!("{eid}-load")), act)
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Sm)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            let next = st.update(cx, |b, cx| {
                                *b = !*b;
                                cx.notify();
                                *b
                            });
                            emit_event(&v, &id, &nt, "click", json!(next), cx);
                        }),
                )
                .into_any_element()
        }
        "motion/Stagger" => {
            let step_ms = prop_f64(node, "step").unwrap_or(60.0).max(0.0) as u64;
            let mut stagger = Stagger::new(eid.clone()).step(Duration::from_millis(step_ms));
            let items = extract_item_objects(node);
            if items.is_empty() {
                stagger = stagger.child(Label::new(non_empty_or(&best_label(node), "Item")));
            } else {
                let theme = cx.theme();
                for item in items {
                    let lbl = item.get("label").and_then(Value::as_str).unwrap_or("Item");
                    stagger = stagger.child(
                        div()
                            .px_3()
                            .py_2()
                            .border_b_1()
                            .border_color(theme.colors.border)
                            .child(Label::new(lbl.to_owned())),
                    );
                }
            }
            stagger.into_any_element()
        }
        "motion/Suspense" => {
            let loading_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "suspense"),
                cx,
                |_, _| false,
            );
            let loading = *loading_state.read(cx);
            let body_text = non_empty_or(&best_body(node).unwrap_or_default(), "Loaded content");
            let mut susp = if loading {
                Suspense::new::<AnyElement>(gpui::ElementId::from(eid.clone()), None)
            } else {
                Suspense::new(
                    gpui::ElementId::from(eid.clone()),
                    Some(Ok(div()
                        .p_3()
                        .child(Paragraph::new(body_text))
                        .into_any_element())),
                )
            };
            let st = loading_state.clone();
            let v = view.clone();
            let id = nid.clone();
            let nt = ntype.clone();
            if !disabled {
                susp = susp.on_retry(move |_, cx| {
                    st.update(cx, |b, cx| {
                        *b = false;
                        cx.notify();
                    });
                    emit_event(&v, &id, &nt, "ely:action", json!("retry"), cx);
                });
            }
            susp.into_any_element()
        }
        "motion/Transition" => {
            let shown_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "shown"),
                cx,
                |_, _| true,
            );
            let shown = *shown_state.read(cx);
            let entrance = match prop_str(node, "entrance").as_deref() {
                Some("rise") => Entrance::Rise,
                Some("slide") => Entrance::Slide,
                _ => Entrance::Fade,
            };
            let body = non_empty_or(
                &best_body(node).unwrap_or_else(|| best_label(node)),
                "Content",
            );
            let theme = cx.theme();
            let tr = Transition::new(gpui::ElementId::from(eid.clone()), shown)
                .entrance(entrance)
                .child(
                    div()
                        .px_4()
                        .py_3()
                        .rounded(theme.radius(Radius::Md))
                        .border_1()
                        .border_color(theme.colors.border)
                        .bg(theme.colors.surface)
                        .child(Label::new(body)),
                );
            let st = shown_state.clone();
            let v = view.clone();
            let id = nid.clone();
            let nt = ntype.clone();
            v_stack()
                .gap_2()
                .child(tr)
                .child(
                    Button::new(
                        SharedString::from(format!("{eid}-tog")),
                        if shown { "Hide" } else { "Show" },
                    )
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        let next = st.update(cx, |b, cx| {
                            *b = !*b;
                            cx.notify();
                            *b
                        });
                        emit_event(&v, &id, &nt, "change", json!(next), cx);
                    }),
                )
                .into_any_element()
        }
        "motion/UploadList" => {
            let init_uploads: Vec<Upload> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    let name = item
                        .get("label")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("file-{ix}"));
                    let status = item.get("state").and_then(Value::as_str).unwrap_or("done");
                    let prog = item.get("progress").and_then(value_to_f64).unwrap_or(50.0);
                    let state = match status {
                        "uploading" => UploadState::Uploading(norm_share(prog)),
                        "failed" => UploadState::Failed(
                            item.get("error")
                                .and_then(Value::as_str)
                                .unwrap_or("Upload failed")
                                .to_owned()
                                .into(),
                        ),
                        _ => UploadState::Done,
                    };
                    Upload {
                        name: name.into(),
                        bytes: item
                            .get("bytes")
                            .and_then(value_to_f64)
                            .unwrap_or(1_024_000.0)
                            .max(0.0) as u64,
                        state,
                    }
                })
                .collect();
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "uploads"),
                cx,
                |_, _| init_uploads,
            );
            let mut ul =
                UploadList::new(gpui::ElementId::from(eid.clone()), state.read(cx).clone());
            if !disabled {
                let st1 = state.clone();
                let v1 = view.clone();
                let id1 = nid.clone();
                let nt1 = ntype.clone();
                ul = ul.on_cancel(move |ix, _, cx| {
                    st1.update(cx, |list, cx| {
                        if ix < list.len() {
                            list.remove(ix);
                            cx.notify();
                        }
                    });
                    emit_event(&v1, &id1, &nt1, "ely:action", json!({"cancel": ix}), cx);
                });
                let st2 = state.clone();
                let v2 = view.clone();
                let id2 = nid.clone();
                let nt2 = ntype.clone();
                ul = ul.on_retry(move |ix, _, cx| {
                    st2.update(cx, |list, cx| {
                        if let Some(u) = list.get_mut(ix) {
                            u.state = UploadState::Uploading(0.5);
                            cx.notify();
                        }
                    });
                    emit_event(&v2, &id2, &nt2, "ely:action", json!({"retry": ix}), cx);
                });
                let st3 = state.clone();
                let v3 = view.clone();
                let id3 = nid.clone();
                let nt3 = ntype.clone();
                ul = ul.on_remove(move |ix, _, cx| {
                    st3.update(cx, |list, cx| {
                        if ix < list.len() {
                            list.remove(ix);
                            cx.notify();
                        }
                    });
                    emit_event(&v3, &id3, &nt3, "ely:action", json!({"remove": ix}), cx);
                });
            }
            ul.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
