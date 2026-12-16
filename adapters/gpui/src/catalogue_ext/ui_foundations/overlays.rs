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
        "onboarding/Checklist"
            | "onboarding/FeedbackWidget"
            | "onboarding/HelpPanel"
            | "onboarding/HelpTooltip"
            | "onboarding/KeyboardShortcutCheatsheet"
            | "onboarding/OnboardingWizard"
            | "overlays/Callout"
            | "overlays/FloatingToolbar"
            | "overlays/HoverCard"
            | "overlays/Lightbox"
            | "overlays/Popover"
            | "overlays/Spotlight"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let disabled = prop_disabled(node);

    let el: AnyElement = match kind {
        "onboarding/Checklist" => {
            let title = non_empty_or(&best_label(node), "Checklist");
            let done_keys: Vec<String> = match view_state.value(&state_key) {
                Some(Value::Array(arr)) => arr
                    .iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect(),
                _ => Vec::new(),
            };
            let mut tasks: Vec<SetupTask> = extract_item_objects(node)
                .iter()
                .enumerate()
                .map(|(idx, item)| {
                    let key = str_from_obj(item, &["value", "id"])
                        .unwrap_or_else(|| format!("task-{idx}"));
                    let lbl =
                        str_from_obj(item, &["label", "title"]).unwrap_or_else(|| key.clone());
                    let body =
                        str_from_obj(item, &["text", "content", "description"]).unwrap_or_default();
                    let done = item.get("done").and_then(Value::as_bool) == Some(true)
                        || done_keys.contains(&key);
                    SetupTask {
                        key: key.into(),
                        title: lbl.into(),
                        body: body.into(),
                        done,
                    }
                })
                .collect();
            while tasks.len() < 2 {
                let ix = tasks.len() + 1;
                tasks.push(SetupTask {
                    key: format!("step-{ix}").into(),
                    title: format!("Step {ix}").into(),
                    body: String::new().into(),
                    done: false,
                });
            }
            let v = view.clone();
            let nid = node.id.clone();
            let ntype = node.node_type.clone();
            let v_dis = view.clone();
            let nid_dis = node.id.clone();
            let ntype2 = node.node_type.clone();
            SetupChecklist::new(eid, title, tasks, move |key, _, cx| {
                emit_event(&v, &nid, &ntype, "ely:action", json!(key.to_string()), cx);
            })
            .disabled(disabled)
            .on_dismiss(move |_, cx| {
                emit_event(
                    &v_dis,
                    &nid_dis,
                    &ntype2,
                    "ely:action",
                    json!("dismiss"),
                    cx,
                );
            })
            .into_any_element()
        }
        "onboarding/FeedbackWidget" => {
            let v = view.clone();
            let sk = state_key.clone();
            let ntype = node.node_type.clone();
            FeedbackWidget::new(eid, move |sentiment, msg, _, cx| {
                emit_event(
                    &v,
                    &sk,
                    &ntype,
                    "change",
                    json!({ "sentiment": sentiment.key(), "message": msg }),
                    cx,
                );
            })
            .disabled(disabled)
            .into_any_element()
        }
        "onboarding/HelpPanel" => {
            let search = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "help-search"),
                cx,
                |window, cx| TextInput::new(window, cx).placeholder("Search help"),
            );
            let articles: Vec<HelpArticle> = extract_item_objects(node)
                .iter()
                .enumerate()
                .map(|(idx, item)| {
                    let key = str_from_obj(item, &["value", "id"])
                        .unwrap_or_else(|| format!("art-{idx}"));
                    let title =
                        str_from_obj(item, &["label", "title"]).unwrap_or_else(|| key.clone());
                    let summary = str_from_obj(item, &["text", "summary"]).unwrap_or_default();
                    let body =
                        str_from_obj(item, &["body", "content"]).unwrap_or_else(|| summary.clone());
                    HelpArticle {
                        key: key.into(),
                        title: title.into(),
                        summary: summary.into(),
                        body: body.into(),
                    }
                })
                .collect();
            let open = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(SharedString::from);
            let v_open = view.clone();
            let sk_open = state_key.clone();
            let ntype = node.node_type.clone();
            let v_contact = view.clone();
            let nid_contact = node.id.clone();
            let ntype2 = node.node_type.clone();
            let v_sc = view.clone();
            let nid_sc = node.id.clone();
            let ntype3 = node.node_type.clone();
            div()
                .w_full()
                .h(px(280.))
                .child(
                    HelpPanel::new(eid, articles, &search, open, move |key, _, cx| {
                        let val = key.map(|k| json!(k.to_string())).unwrap_or(Value::Null);
                        emit_event(&v_open, &sk_open, &ntype, "change", val, cx);
                    })
                    .on_contact(move |_, cx| {
                        emit_event(
                            &v_contact,
                            &nid_contact,
                            &ntype2,
                            "ely:action",
                            json!("contact"),
                            cx,
                        );
                    })
                    .on_shortcuts(move |_, cx| {
                        emit_event(
                            &v_sc,
                            &nid_sc,
                            &ntype3,
                            "ely:action",
                            json!("shortcuts"),
                            cx,
                        );
                    })
                    .disabled(disabled),
                )
                .into_any_element()
        }
        "onboarding/HelpTooltip" => {
            let tip = prop_str(node, "inlineHelp")
                .or_else(|| best_body(node))
                .unwrap_or_else(|| "Help".into());
            let label = non_empty_or(&best_label(node), "Help");
            h_stack()
                .gap_2()
                .child(Label::new(label))
                .child(HelpTooltip::new(eid, tip))
                .into_any_element()
        }
        "onboarding/KeyboardShortcutCheatsheet" => {
            let open = prop_open(view_state, &state_key, node);
            let label = non_empty_or(&best_label(node), "Keyboard shortcuts");
            let v_open = view.clone();
            let sk_open = state_key.clone();
            let ntype = node.node_type.clone();
            let mut stack = v_stack().gap_2().child(
                Button::new(SharedString::from(format!("{eid}-open")), label)
                    .variant(ButtonVariant::Secondary)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        emit_event(&v_open, &sk_open, &ntype, "change", json!(true), cx);
                    }),
            );
            if open {
                let search = window.use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "ks-search"),
                    cx,
                    |window, cx| TextInput::new(window, cx).placeholder("Filter shortcuts"),
                );
                let shortcuts: Vec<Shortcut> = extract_item_objects(node)
                    .iter()
                    .filter_map(|item| {
                        let name = str_from_obj(item, &["label", "name"])?;
                        let raw_keys = item.get("shortcut").and_then(Value::as_str).unwrap_or("");
                        let keys = normalize_keystroke(raw_keys).unwrap_or_else(|| "cmd-/".into());
                        let group =
                            str_from_obj(item, &["group"]).unwrap_or_else(|| "General".into());
                        Some(Shortcut {
                            group: group.into(),
                            name: name.into(),
                            keys: keys.into(),
                        })
                    })
                    .collect();
                let v_close = view.clone();
                let sk_close = state_key.clone();
                let ntype2 = node.node_type.clone();
                stack = stack.child(KeyboardShortcutCheatsheet::new(
                    eid,
                    shortcuts,
                    &search,
                    move |_, cx| {
                        emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                    },
                ));
            }
            stack.into_any_element()
        }
        "onboarding/OnboardingWizard" => {
            let mut steps: Vec<OnboardingStep> = extract_item_objects(node)
                .iter()
                .enumerate()
                .map(|(idx, item)| OnboardingStep {
                    key: str_from_obj(item, &["value", "id"])
                        .unwrap_or_else(|| format!("step-{idx}"))
                        .into(),
                    title: str_from_obj(item, &["label", "title"])
                        .unwrap_or_else(|| format!("Step {}", idx + 1))
                        .into(),
                    body: str_from_obj(item, &["text", "content", "body"])
                        .unwrap_or_default()
                        .into(),
                })
                .collect();
            while steps.len() < 2 {
                let ix = steps.len() + 1;
                steps.push(OnboardingStep {
                    key: format!("step-{ix}").into(),
                    title: format!("Step {ix}").into(),
                    body: String::new().into(),
                });
            }
            let current = view_state
                .value(&state_key)
                .and_then(value_to_f64)
                .map(|n| n.max(0.0) as usize)
                .unwrap_or(0)
                .min(steps.len() - 1);
            let v_step = view.clone();
            let sk_step = state_key.clone();
            let ntype = node.node_type.clone();
            let v_fin = view.clone();
            let nid_fin = node.id.clone();
            let ntype2 = node.node_type.clone();
            let v_skip = view.clone();
            let nid_skip = node.id.clone();
            let ntype3 = node.node_type.clone();
            OnboardingWizard::new(
                eid,
                steps,
                current,
                move |to, _, cx| {
                    emit_event(&v_step, &sk_step, &ntype, "change", json!(to), cx);
                },
                move |_, cx| {
                    emit_event(&v_fin, &nid_fin, &ntype2, "ely:action", json!("finish"), cx);
                },
            )
            .on_skip(move |_, cx| {
                emit_event(&v_skip, &nid_skip, &ntype3, "ely:action", json!("skip"), cx);
            })
            .disabled(disabled)
            .into_any_element()
        }
        "overlays/Callout" => {
            let open = prop_open(view_state, &state_key, node);
            let title = non_empty_or(&best_title(node), "Peek");
            let label = non_empty_or(&best_label(node), "Open");
            let body = best_body(node).unwrap_or_default();
            let v_tog = view.clone();
            let v_close = view.clone();
            let sk_tog = state_key.clone();
            let sk_close = state_key.clone();
            let ntype = node.node_type.clone();
            let ntype2 = node.node_type.clone();
            let mut row = h_stack().gap_1().flex_wrap();
            if let Some(before) = prop_str(node, "before") {
                row = row.child(Caption::new(before));
            }
            row = row.child(
                Button::new(SharedString::from(format!("{eid}-tog")), label)
                    .variant(ButtonVariant::Link)
                    .size(ControlSize::Sm)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        emit_event(&v_tog, &sk_tog, &ntype, "change", json!(!open), cx);
                    }),
            );
            if let Some(after) = prop_str(node, "after") {
                row = row.child(Caption::new(after));
            }
            v_stack()
                .gap_1()
                .child(row)
                .child(
                    Peek::new(eid, title, open, move |_, cx| {
                        emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                    })
                    .child(Paragraph::new(body)),
                )
                .into_any_element()
        }
        "overlays/FloatingToolbar" => {
            let init = prop_str(node, "value")
                .unwrap_or_else(|| "Select some of these words to see the tools.".into());
            let input = use_synced_input(
                &eid,
                "ft-in",
                &init,
                "Type text",
                &state_key,
                &node.node_type,
                false,
                window,
                cx,
                view,
            );
            let mut tb = FloatingToolbar::new(gpui::ElementId::from(eid.clone()), &input);
            let items = extract_item_objects(node);
            if items.is_empty() {
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                tb = tb.child(
                    IconButton::new(SharedString::from(format!("{eid}-b")), IconName::Bold)
                        .tooltip("Bold")
                        .on_click(move |_, _, cx| {
                            emit_event(&v, &nid, &ntype, "ely:action", json!("bold"), cx);
                        }),
                );
            } else {
                for (idx, item) in items.iter().enumerate() {
                    let lbl =
                        str_from_obj(item, &["label", "action"]).unwrap_or_else(|| "Tool".into());
                    let act =
                        str_from_obj(item, &["value", "action"]).unwrap_or_else(|| lbl.clone());
                    let icon =
                        icon_by_name(item.get("icon").and_then(Value::as_str), IconName::Bold);
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    tb = tb.child(
                        IconButton::new(SharedString::from(format!("{eid}-t-{idx}")), icon)
                            .tooltip(lbl)
                            .on_click(move |_, _, cx| {
                                emit_event(&v, &nid, &ntype, "ely:action", json!(act), cx);
                            }),
                    );
                }
            }
            v_stack()
                .gap_2()
                .child(Input::new(&input))
                .child(tb)
                .into_any_element()
        }
        "overlays/HoverCard" => {
            let label = non_empty_or(&best_label(node), "Hover");
            let title = non_empty_or(&best_title(node), &label);
            let subtitle = prop_str(node, "subtitle");
            let body = best_body(node).unwrap_or_default();
            HoverCard::new(
                gpui::ElementId::from(eid.clone()),
                Button::new(SharedString::from(format!("{eid}-hc-btn")), label)
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm),
                move |_, _| {
                    let mut col = v_stack()
                        .gap_1()
                        .w(px(240.))
                        .child(Label::new(title.clone()));
                    if let Some(sub) = &subtitle {
                        col = col.child(Caption::new(sub.clone()));
                    }
                    if !body.is_empty() {
                        col = col.child(Paragraph::new(body.clone()));
                    }
                    col
                },
            )
            .into_any_element()
        }
        "overlays/Lightbox" => {
            let open = prop_open(view_state, &state_key, node);
            let label = non_empty_or(&best_label(node), "Open gallery");
            let v_open = view.clone();
            let sk_open = state_key.clone();
            let ntype = node.node_type.clone();
            let at_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "lb-at"),
                cx,
                |_, _| 0usize,
            );
            let mut stack = v_stack().gap_2().child(
                Button::new(SharedString::from(format!("{eid}-open")), label)
                    .variant(ButtonVariant::Secondary)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        emit_event(&v_open, &sk_open, &ntype, "change", json!(true), cx);
                    }),
            );
            if open {
                let mut slides: Vec<Slide> = extract_item_objects(node)
                    .iter()
                    .map(|o| {
                        let src =
                            str_from_obj(o, &["src", "url"]).unwrap_or_else(|| "image.png".into());
                        let cap = str_from_obj(o, &["label", "content", "alt"]).unwrap_or_default();
                        Slide::new(image_source(&src), cap)
                    })
                    .collect();
                if slides.is_empty() {
                    let src = prop_str(node, "src").unwrap_or_else(|| "image.png".into());
                    slides.push(Slide::new(
                        image_source(&src),
                        best_body(node).unwrap_or_default(),
                    ));
                }
                let at = (*at_state.read(cx)).min(slides.len() - 1);
                let v_close = view.clone();
                let sk_close = state_key.clone();
                let ntype2 = node.node_type.clone();
                let step_state = at_state;
                stack = stack.child(
                    Lightbox::new(eid, slides, at, move |_, cx| {
                        emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                    })
                    .on_step(move |to, _, cx| {
                        step_state.update(cx, |idx, cx| {
                            *idx = to;
                            cx.notify();
                        });
                    }),
                );
            }
            stack.into_any_element()
        }
        "overlays/Popover" => {
            let label = non_empty_or(&best_label(node), "Open");
            let body = best_body(node).unwrap_or_else(|| "Popover content".into());
            let mut pop = Popover::new(eid, label, move |_, _| {
                div().w(px(220.)).child(Paragraph::new(body.clone()))
            })
            .disabled(disabled);
            if prop_str(node, "buttonVariant").as_deref() == Some("link") {
                pop = pop.variant(ButtonVariant::Link);
            }
            let mut row = h_stack().gap_1().flex_wrap();
            if let Some(before) = prop_str(node, "before") {
                row = row.child(Caption::new(before));
            }
            row = row.child(pop);
            if let Some(after) = prop_str(node, "after") {
                row = row.child(Caption::new(after));
            }
            row.into_any_element()
        }
        "overlays/Spotlight" => {
            let open = prop_open(view_state, &state_key, node);
            let label = non_empty_or(&best_label(node), "Show spotlight");
            let target_box = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "spot-box"),
                cx,
                |_, _| Bounds::new(point(px(40.), px(40.)), size(px(120.), px(36.))),
            );
            let at_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "spot-at"),
                cx,
                |_, _| 0usize,
            );
            let tb_meas = target_box.clone();
            let v_open = view.clone();
            let sk_open = state_key.clone();
            let ntype = node.node_type.clone();
            let mut stack = v_stack().gap_2().child(
                Measure::new(
                    SharedString::from(format!("{eid}-meas")),
                    move |b, _, cx| {
                        tb_meas.update(cx, |prev, _| *prev = b);
                    },
                )
                .child(
                    Button::new(SharedString::from(format!("{eid}-open")), label)
                        .variant(ButtonVariant::Secondary)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            emit_event(&v_open, &sk_open, &ntype, "change", json!(true), cx);
                        }),
                ),
            );
            if open {
                let bounds = *target_box.read(cx);
                let raw_steps = node
                    .props
                    .get("steps")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let v_close = view.clone();
                let sk_close = state_key.clone();
                let ntype2 = node.node_type.clone();
                if raw_steps.len() >= 2 {
                    let tour_steps: Vec<TourStep> = raw_steps
                        .iter()
                        .enumerate()
                        .map(|(i, s)| {
                            let t = s
                                .get("label")
                                .or_else(|| s.get("coachTitle"))
                                .and_then(Value::as_str)
                                .unwrap_or("Step");
                            let b = s
                                .get("content")
                                .or_else(|| s.get("coachContent"))
                                .and_then(Value::as_str)
                                .unwrap_or("");
                            TourStep::new(bounds, format!("{t} {}", i + 1), b.to_owned())
                        })
                        .collect();
                    let at = (*at_state.read(cx)).min(tour_steps.len() - 1);
                    let step_st = at_state;
                    stack = stack.child(
                        Tour::new(eid, tour_steps, at, move |_, cx| {
                            emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                        })
                        .on_step(move |to, _, cx| {
                            step_st.update(cx, |idx, cx| {
                                *idx = to;
                                cx.notify();
                            });
                        }),
                    );
                } else {
                    let title = non_empty_or(&best_title(node), "Spotlight");
                    let body = best_body(node).unwrap_or_default();
                    stack = stack.child(Spotlight::new(
                        eid,
                        TourStep::new(bounds, title, body),
                        move |_, cx| {
                            emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                        },
                    ));
                }
            }
            stack.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
