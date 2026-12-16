use super::*;

impl CatalogueView {
    pub(super) fn render_widgets(
        &self,
        kind: &str,
        node: &ScreenNode,
        eid: &SharedString,
        state_key: &str,
        prefix: &str,
        window: &mut Window,
        cx: &mut App,
        view: &gpui::WeakEntity<Self>,
    ) -> Option<AnyElement> {
        if !matches!(
            kind,
            "motion/Spinner"
                | "buttons/ToggleButton"
                | "buttons/ConfirmButton"
                | "buttons/FloatingActionButton"
                | "buttons/BulkActionBar"
                | "buttons/SplitButton"
                | "data/Stars"
                | "data/QRCode"
                | "data/Comparison"
                | "data/BeforeAfter"
                | "basic/diff"
                | "basic/diff-row"
                | "basic/field"
                | "dashboard/AlertList"
                | "dashboard/EventStream"
                | "charts/RadarChart"
                | "charts/FunnelChart"
                | "charts/Bullet Chart"
                | "charts/WaterfallChart"
                | "charts/Histogram"
                | "project/Burndown Chart"
                | "feedback/SavingIndicator"
                | "motion/ProgressRing"
                | "motion/Skeleton"
        ) {
            return None;
        }
        let eid = eid.clone();
        let state_key = state_key.to_owned();
        let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");

        let el: AnyElement = match kind {
            "motion/Spinner" => Spinner::new(eid).into_any_element(),
            "buttons/ToggleButton" => {
                let on = self.current_bool(&state_key, node);
                let label = non_empty_or(&best_label(node), "Toggle");
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                ToggleButton::new(eid, ToggleItem::new(sk.clone()).label(label), on)
                    .disabled(disabled)
                    .on_toggle(move |next, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(next), cx);
                        });
                    })
                    .into_any_element()
            }
            "buttons/ConfirmButton" => {
                if let Some(items) = node.props.get("items").and_then(Value::as_array) {
                    let mut row = h_stack().flex_wrap().gap_2();
                    for (index, item) in items.iter().filter_map(Value::as_object).enumerate() {
                        let label = item
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Confirm")
                            .to_owned();
                        let value = item
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or(&label)
                            .to_owned();
                        let v = view.clone();
                        let nid = node.id.clone();
                        let ntype = node.node_type.clone();
                        if disabled || item.get("disabled").and_then(Value::as_bool) == Some(true) {
                            row = row.child(
                                Button::new(
                                    SharedString::from(format!("{eid}-confirm-{index}")),
                                    label,
                                )
                                .variant(ButtonVariant::Danger)
                                .disabled(true),
                            );
                        } else {
                            row = row.child(
                                ConfirmButton::new(
                                    SharedString::from(format!("{eid}-confirm-{index}")),
                                    label,
                                    ConfirmMode::Hold,
                                )
                                .on_confirm(move |_, cx| {
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(&nid, &ntype, "click", json!(value), cx)
                                    });
                                }),
                            );
                        }
                    }
                    return Some(row.into_any_element());
                }
                let label = non_empty_or(&best_label(node), "Confirm");
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                ConfirmButton::new(eid, label, ConfirmMode::Twice)
                    .disabled(disabled)
                    .on_confirm(move |_, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "ely:action", json!("confirm"), cx);
                        });
                    })
                    .into_any_element()
            }
            "buttons/FloatingActionButton" => {
                if let Some(items) = node.props.get("items").and_then(Value::as_array) {
                    let mut row = h_stack().flex_wrap().gap_2();
                    for (index, item) in items.iter().filter_map(Value::as_object).enumerate() {
                        let label = item
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Add")
                            .to_owned();
                        let value = item
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or(&label)
                            .to_owned();
                        let icon = item
                            .get("icon")
                            .and_then(Value::as_str)
                            .and_then(|name| {
                                IconName::ALL
                                    .iter()
                                    .copied()
                                    .find(|icon| icon.name() == name)
                            })
                            .unwrap_or(IconName::Plus);
                        let v = view.clone();
                        let nid = node.id.clone();
                        let ntype = node.node_type.clone();
                        if disabled || item.get("disabled").and_then(Value::as_bool) == Some(true) {
                            row = row.child(
                                Button::new(
                                    SharedString::from(format!("{eid}-fab-{index}")),
                                    label,
                                )
                                .icon(icon)
                                .disabled(true),
                            );
                        } else {
                            row = row.child(
                                FloatingActionButton::new(
                                    SharedString::from(format!("{eid}-fab-{index}")),
                                    icon,
                                )
                                .label(label)
                                .on_click(move |_, _, cx| {
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(&nid, &ntype, "click", json!(value), cx)
                                    });
                                }),
                            );
                        }
                    }
                    return Some(row.into_any_element());
                }
                let label = non_empty_or(&best_label(node), "Add");
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                FloatingActionButton::new(eid, IconName::Plus)
                    .label(label)
                    .on_click(move |_, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "click", json!("fab"), cx);
                        });
                    })
                    .into_any_element()
            }
            "buttons/BulkActionBar" => {
                let count = extract_choices(node).len().max(1);
                let mut bar = BulkActionBar::new(eid, count);
                for (idx, ch) in extract_choices(node).into_iter().enumerate() {
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let val = ch.value.to_string();
                    bar = bar.action(
                        Button::new(SharedString::from(format!("{nid}-bulk-{idx}")), ch.label)
                            .size(ControlSize::Sm)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&nid, &ntype, "click", json!(val), cx);
                                });
                            }),
                    );
                }
                bar.into_any_element()
            }
            "buttons/SplitButton" => {
                let choices = extract_choices(node);
                let primary = non_empty_or(&best_label(node), "Run");
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                let mut grp = ButtonGroup::new().button(
                    Button::new(SharedString::from(format!("{eid}-main")), primary)
                        .variant(ButtonVariant::Primary)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&nid, &ntype, "click", json!("primary"), cx);
                            });
                        }),
                );
                if let Some(first) = choices.into_iter().next() {
                    let v2 = view.clone();
                    let nid2 = node.id.clone();
                    let ntype2 = node.node_type.clone();
                    let val2 = first.value.to_string();
                    grp = grp.button(
                        Button::new(SharedString::from(format!("{eid}-alt")), first.label)
                            .variant(ButtonVariant::Secondary)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                let _ = v2.update(cx, |this, cx| {
                                    this.trigger_event(&nid2, &ntype2, "click", json!(val2), cx);
                                });
                            }),
                    );
                }
                grp.into_any_element()
            }
            "data/Stars" => {
                let max = prop_f64(node, "max").unwrap_or(5.0).clamp(1.0, 10.0) as u8;
                let score = prop_f64(node, "value")
                    .unwrap_or(4.0)
                    .clamp(0.0, f64::from(max)) as f32;
                Stars::new(score).max(max).into_any_element()
            }
            "data/QRCode" => {
                let value = prop_str(node, "value").unwrap_or_else(|| "https://ely.dev".into());
                match QrCode::new(value.as_bytes()) {
                    Ok(qr) => qr.into_any_element(),
                    Err(_) => Badge::new(value).tone(Tone::Info).into_any_element(),
                }
            }
            "data/Comparison" => {
                let plans = node
                    .props
                    .get("plans")
                    .and_then(Value::as_array)
                    .map(|plans| {
                        plans
                            .iter()
                            .filter_map(Value::as_object)
                            .map(|plan| {
                                (
                                    plan.get("label")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned(),
                                    plan.get("featured")
                                        .and_then(Value::as_bool)
                                        .unwrap_or(false),
                                )
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                if plans.is_empty() {
                    div().into_any_element()
                } else {
                    let comparison_id = gpui::ElementId::from(eid.clone());
                    let comparison_selector =
                        SharedString::from(format!("cat-comparison-{}", node.id));
                    let mut comparison =
                        Comparison::new(plans.iter().map(|(label, _)| label.clone()))
                            .id(comparison_id.clone())
                            .debug_selector(comparison_selector);
                    if let Some(featured) = plans.iter().position(|(_, featured)| *featured) {
                        comparison = comparison.featured(featured);
                    }
                    if let Some(features) = node.props.get("features").and_then(Value::as_array) {
                        for feature in features.iter().filter_map(Value::as_object) {
                            let label = feature
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or_default();
                            let values = feature
                                .get("values")
                                .and_then(Value::as_array)
                                .cloned()
                                .unwrap_or_default();
                            if !values.is_empty() && values.iter().all(Value::is_boolean) {
                                comparison = comparison.marks(
                                    label,
                                    plans.iter().enumerate().map(|(index, _)| {
                                        values.get(index).and_then(Value::as_bool).unwrap_or(false)
                                    }),
                                );
                            } else {
                                comparison = comparison.row(
                                    label,
                                    plans.iter().enumerate().map(|(index, _)| {
                                        values
                                            .get(index)
                                            .map(|value| match value {
                                                Value::String(value) => value.clone(),
                                                Value::Number(value) => value.to_string(),
                                                Value::Bool(value) => value.to_string(),
                                                Value::Null
                                                | Value::Array(_)
                                                | Value::Object(_) => String::new(),
                                            })
                                            .unwrap_or_default()
                                    }),
                                );
                            }
                        }
                    }
                    div()
                        .id((comparison_id, "comparison-scroll"))
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-comparison-{id}-scroll")
                        })
                        .w_full()
                        .overflow_x_scroll()
                        .child(
                            div()
                                .min_w(px(160. + plans.len() as f32 * 128.))
                                .child(comparison),
                        )
                        .into_any_element()
                }
            }
            "data/BeforeAfter" => {
                let before_url = prop_str(node, "beforeURL").unwrap_or_default();
                let after_url = prop_str(node, "afterURL").unwrap_or_default();
                let before_alt = prop_str(node, "beforeAlt").unwrap_or_default();
                let after_alt = prop_str(node, "afterAlt").unwrap_or_default();
                let comparison_id = gpui::ElementId::from(eid.clone());
                let initial_share =
                    (prop_f64(node, "value").unwrap_or(50.0) / 100.0).clamp(0.0, 1.0) as f32;
                let comparison_view = view.clone();
                let comparison_key = state_key.clone();
                let comparison_type = node.node_type.clone();
                BeforeAfter::new(
                    eid,
                    div()
                        .id((comparison_id.clone(), "before-image"))
                        .debug_selector({
                            let selector = format!("cat-before-after-{}-before", node.id);
                            move || selector.clone()
                        })
                        .size_full()
                        .role(gpui::Role::Image)
                        .aria_label(before_alt)
                        .child(img(before_url).size_full()),
                    div()
                        .id((comparison_id, "after-image"))
                        .debug_selector({
                            let selector = format!("cat-before-after-{}-after", node.id);
                            move || selector.clone()
                        })
                        .size_full()
                        .role(gpui::Role::Image)
                        .aria_label(after_alt)
                        .child(img(after_url).size_full()),
                )
                .initial_share(initial_share)
                .on_change(move |share, cx| {
                    let percent = (share * 100.0).round() as i64;
                    let _ = comparison_view.update(cx, |this, cx| {
                        this.trigger_event(
                            &comparison_key,
                            &comparison_type,
                            "change",
                            json!(percent),
                            cx,
                        );
                    });
                })
                .w_full()
                .aspect_ratio(16. / 9.)
                .into_any_element()
            }
            "basic/diff" | "basic/diff-row" => {
                let before = prop_str(node, "before").unwrap_or_else(|| "Before".into());
                let after = prop_str(node, "after").unwrap_or_else(|| "After".into());
                let ba =
                    BeforeAfter::new(eid, Label::new(before), Label::new(after)).into_any_element();
                if let Some(lbl) = prop_str(node, "label").filter(|s| !s.is_empty()) {
                    let status = prop_str(node, "status").unwrap_or_default();
                    let header = if status.is_empty() {
                        lbl
                    } else {
                        format!("{lbl} ({status})")
                    };
                    v_stack()
                        .gap_1()
                        .child(Caption::new(header))
                        .child(ba)
                        .into_any_element()
                } else {
                    ba
                }
            }
            "basic/field" => {
                let lbl = non_empty_or(&best_label(node), "Field");
                let mut ff = FormField::new(eid.clone(), lbl);
                for child in &node.children {
                    ff = ff.child(self.render_node(child, &eid, window, cx, view));
                }
                ff.into_any_element()
            }
            "dashboard/AlertList" => {
                let now = Timestamp::UNIX_EPOCH;
                let items: Vec<MonitorAlert> = extract_item_objects(node)
                    .into_iter()
                    .enumerate()
                    .map(|(i, m)| MonitorAlert {
                        key: format!("alert-{i}").into(),
                        title: m
                            .get("title")
                            .or_else(|| m.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or("Alert")
                            .to_owned()
                            .into(),
                        source: m
                            .get("source")
                            .and_then(Value::as_str)
                            .unwrap_or("system")
                            .to_owned()
                            .into(),
                        severity: Severity::Warning,
                        state: AlertState::Firing,
                        since: now,
                    })
                    .collect();
                AlertList::new(eid, items, now).into_any_element()
            }
            "dashboard/EventStream" => {
                let now = Timestamp::UNIX_EPOCH;
                let events: Vec<StreamEvent> = extract_item_objects(node)
                    .into_iter()
                    .enumerate()
                    .map(|(i, m)| StreamEvent {
                        key: format!("ev-{i}").into(),
                        at: now,
                        kind: m
                            .get("kind")
                            .or_else(|| m.get("source"))
                            .and_then(Value::as_str)
                            .unwrap_or("app")
                            .to_owned()
                            .into(),
                        text: m
                            .get("text")
                            .or_else(|| m.get("message"))
                            .or_else(|| m.get("title"))
                            .and_then(Value::as_str)
                            .unwrap_or("Event")
                            .to_owned()
                            .into(),
                        tone: Tone::Info,
                    })
                    .collect();
                EventStream::new(eid, events, now).into_any_element()
            }
            "charts/RadarChart"
            | "charts/FunnelChart"
            | "charts/Bullet Chart"
            | "charts/WaterfallChart"
            | "charts/Histogram" => render_ely_chart(kind, node, &eid, cx),
            "project/Burndown Chart" => {
                let first = prop_str(node, "start")
                    .and_then(|value| value.trim().parse::<Date>().ok())
                    .unwrap_or_else(|| jiff::civil::date(2026, 11, 1));
                let last = prop_str(node, "end")
                    .and_then(|value| value.trim().parse::<Date>().ok())
                    .filter(|end| *end > first)
                    .unwrap_or_else(|| first.checked_add(9_i32.days()).expect("valid sprint end"));
                let remaining_limit = last
                    .since(first)
                    .ok()
                    .map(|span| span.get_days().saturating_add(1) as usize)
                    .unwrap_or(1);
                let remaining: Vec<f64> = node
                    .props
                    .get("remaining")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_f64)
                    .filter(|value| {
                        value.is_finite()
                            && *value >= 0.0
                            && *value <= ely_gpui_component::charts::LIMIT
                    })
                    .collect();
                if remaining.len() > remaining_limit {
                    return Some(
                        v_stack()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("burndown-{id}")
                            })
                            .gap_2()
                            .child(Heading::new(
                                2,
                                prop_str(node, "title").unwrap_or_else(|| "Sprint burndown".into()),
                            ))
                            .child(Caption::new(
                                "Burndown remaining observations exceed sprint days.",
                            ))
                            .into_any_element(),
                    );
                }
                let scope = prop_f64(node, "scope")
                    .or_else(|| prop_f64(node, "max"))
                    .or_else(|| remaining.iter().copied().reduce(f64::max))
                    .filter(|value| {
                        value.is_finite()
                            && *value > 0.0
                            && *value <= ely_gpui_component::charts::LIMIT
                    })
                    .unwrap_or(30.0);
                let mut chart = BurndownChart::new(eid, first, last, scope).left(remaining);
                if let Some(today) =
                    prop_str(node, "today").and_then(|value| value.trim().parse::<Date>().ok())
                {
                    chart = chart.today(today);
                }
                let title = prop_str(node, "title").unwrap_or_else(|| "Sprint burndown".into());
                let node_id = node.id.clone();
                let mut host = v_stack()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("burndown-{id}")
                    })
                    .gap_2()
                    .child(
                        div()
                            .debug_selector({
                                let id = node_id.clone();
                                move || format!("burndown-title-{id}")
                            })
                            .child(Heading::new(2, title)),
                    )
                    .when_some(prop_str(node, "content"), |host, content| {
                        host.child(
                            div()
                                .debug_selector({
                                    let id = node_id.clone();
                                    move || format!("burndown-content-{id}")
                                })
                                .child(Paragraph::new(content)),
                        )
                    })
                    .child(chart);
                if let Some(value) = prop_str(node, "value") {
                    host = host.child(
                        div()
                            .debug_selector({
                                let id = node_id.clone();
                                move || format!("burndown-value-{id}")
                            })
                            .child(Caption::new(format!("Current remaining: {value}"))),
                    );
                }
                host.when(disabled, |host| host.opacity(0.5))
                    .into_any_element()
            }
            "feedback/SavingIndicator" => {
                let saving = prop_bool(node, "saving") || prop_bool(node, "loading");
                SavingIndicator::new(
                    eid,
                    if saving {
                        SaveState::Saving
                    } else {
                        SaveState::Saved
                    },
                )
                .into_any_element()
            }
            "motion/ProgressRing" => {
                let val = prop_f64(node, "value").unwrap_or(0.6).clamp(0.0, 1.0) as f32;
                ProgressRing::new(eid, val).into_any_element()
            }
            "motion/Skeleton" => SkeletonText::new(eid, 3).into_any_element(),
            _ => return None,
        };
        Some(el)
    }
}
