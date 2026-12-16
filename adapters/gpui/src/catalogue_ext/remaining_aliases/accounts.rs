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
        "account/SubscriptionCard"
            | "agent/InterruptButton"
            | "agent/SubAgentTree"
            | "agent/TokenUsageChart"
            | "agent/TraceViewer"
    ) {
        return None;
    }
    let disabled = prop_disabled(node);
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();
    let id = gpui::ElementId::from(eid.clone());

    let el: AnyElement = match kind {
        // ---------------- account ----------------
        "account/SubscriptionCard" => {
            if node.node_type == "account/PaymentMethodForm" {
                let disabled = disabled || prop_bool(node, "ariaDisabled");
                let fields = arr_objs(node, "fields");
                let mut body = div()
                    .id((id.clone(), "payment-method-form"))
                    .debug_selector(|| "account-payment-method-form".into())
                    .flex()
                    .flex_col()
                    .gap_4();
                if !prop_bool(node, "compact") {
                    body = body.child(
                        prop_str(node, "label")
                            .filter(|label| !label.is_empty())
                            .unwrap_or_else(|| "Payment method".into()),
                    );
                    if let Some(text) = prop_str(node, "text").filter(|text| !text.is_empty()) {
                        body = body.child(text);
                    }
                }
                let (account_fields, field_elements) = crate::catalogue_ext::account_fields::render(
                    eid,
                    &fields,
                    disabled,
                    "account-payment-method-field",
                    &sk,
                    &ntype,
                    view,
                    window,
                    cx,
                );
                for field in field_elements {
                    body = body.child(field);
                }
                let submit_fields = account_fields.clone();
                let (v_submit, sk_submit, nt_submit) = (view.clone(), sk.clone(), ntype.clone());
                let action = prop_str(node, "action")
                    .filter(|action| !action.is_empty())
                    .unwrap_or_else(|| "update-payment-method".into());
                let now = payment_now(prop_str(node, "now").as_deref());
                body.child(
                    div()
                        .debug_selector(|| "account-payment-method-submit".into())
                        .child(
                            Button::new(
                                (id.clone(), "payment-method-submit"),
                                prop_str(node, "actionLabel")
                                    .filter(|label| !label.is_empty())
                                    .unwrap_or_else(|| "Save card".into()),
                            )
                            .variant(ButtonVariant::Primary)
                            .disabled(disabled)
                            .on_click(move |_, window, cx| {
                                if disabled {
                                    return;
                                }
                                let Some(mut submission) = submit_fields.submission(window, cx)
                                else {
                                    return;
                                };
                                if let Some(message) = payment_submission_error(&submission, now) {
                                    submit_fields.show_error(message, window, cx);
                                    return;
                                }
                                let Some(event) = submission.as_object_mut() else {
                                    return;
                                };
                                event.insert("action".into(), Value::String(action.clone()));
                                emit_event(
                                    &v_submit,
                                    &sk_submit,
                                    &nt_submit,
                                    "ely:action",
                                    submission,
                                    cx,
                                );
                            }),
                        ),
                )
                .into_any_element()
            } else if node.node_type == "account/UsageQuota" {
                let mut body = div()
                    .id((id.clone(), "usage-quota"))
                    .debug_selector(|| "account-usage-quota".into())
                    .flex()
                    .flex_col()
                    .gap_4();
                for (ix, item) in extract_item_objects(node).into_iter().enumerate() {
                    let max = obj_f64(&item, "max")
                        .filter(|max| max.is_finite() && *max > 0.0)
                        .unwrap_or(100.0);
                    let value = obj_f64(&item, "value")
                        .filter(|value| value.is_finite() && *value >= 0.0)
                        .unwrap_or(0.0);
                    let label = obj_str(&item, &["label", "name"])
                        .unwrap_or_else(|| format!("Quota {}", ix + 1));
                    let detail =
                        obj_str(&item, &["text"]).unwrap_or_else(|| format!("{value} of {max}"));
                    body = body.child(
                        div()
                            .debug_selector({
                                let selector = format!("account-usage-quota-item-{ix}");
                                move || selector
                            })
                            .child(
                                Meter::new(
                                    (id.clone(), format!("quota-{ix}")),
                                    label,
                                    (value / max).clamp(0.0, 1.0) as f32,
                                )
                                .detail(detail),
                            ),
                    );
                }
                if let Some(resets) = prop_str(node, "resets").filter(|resets| !resets.is_empty()) {
                    body = body.child(
                        div()
                            .debug_selector(|| "account-usage-quota-resets".into())
                            .child(resets),
                    );
                }
                body.into_any_element()
            } else {
                let plan = prop_str(node, "plan")
                    .or_else(|| prop_str(node, "label"))
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "Pro".into());
                let price_raw = prop_str(node, "price").unwrap_or_default();
                let price = prop_f64(node, "price")
                    .or_else(|| {
                        let cleaned: String = price_raw
                            .chars()
                            .filter(|c| c.is_ascii_digit() || *c == '.')
                            .collect();
                        cleaned.parse::<f64>().ok()
                    })
                    .filter(|p| p.is_finite() && *p >= 0.0)
                    .unwrap_or(20.0);
                let currency = prop_str(node, "currency")
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "$".into());
                let renews_raw =
                    prop_str(node, "renews").unwrap_or_else(|| "1 October 2026".into());
                let standing = match prop_str(node, "standing")
                    .unwrap_or_default()
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "trial" => Standing::Trial {
                        ends: component_date(&renews_raw, "The trial ends on ").into(),
                    },
                    "canceled" | "cancelled" => Standing::Canceled {
                        ends: component_date(&renews_raw, "Ends on ").into(),
                    },
                    "pastdue" | "past_due" | "past due" => Standing::PastDue,
                    _ => Standing::Active {
                        renews: component_date(&renews_raw, "Renews on ").into(),
                    },
                };
                let canceled = matches!(standing, Standing::Canceled { .. });
                let sub = Subscription {
                    plan: plan.into(),
                    price,
                    currency: currency.into(),
                    yearly: price_raw.to_ascii_lowercase().contains("year"),
                    standing,
                };
                let mut card = SubscriptionCard::new(id.clone(), sub);
                if !disabled {
                    let (v1, sk1, nt1) = (view.clone(), sk.clone(), ntype.clone());
                    card = card.on_change(move |_, cx| {
                        emit_event(&v1, &sk1, &nt1, "ely:action", json!("change"), cx);
                    });
                    if canceled {
                        let (v2, sk2, nt2) = (view.clone(), sk.clone(), ntype.clone());
                        card = card.on_resume(move |_, cx| {
                            emit_event(&v2, &sk2, &nt2, "ely:action", json!("resume"), cx);
                        });
                    } else {
                        let (v2, sk2, nt2) = (view.clone(), sk.clone(), ntype.clone());
                        card = card.on_cancel(move |_, cx| {
                            emit_event(&v2, &sk2, &nt2, "ely:action", json!("cancel"), cx);
                        });
                    }
                }
                card.into_any_element()
            }
        }

        // ---------------- agent ----------------
        "agent/InterruptButton" => {
            let question = prop_str(node, "question")
                .or_else(|| best_body(node))
                .unwrap_or_else(|| "How should the agent continue?".into());
            let choices: Vec<String> = extract_item_objects(node)
                .into_iter()
                .chain(arr_objs(node, "choices"))
                .filter_map(|m| obj_str(&m, &["label", "value"]))
                .collect();
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let field =
                window.use_keyed_state((id.clone(), "input"), cx, |w, cx| TextInput::new(w, cx));
            let mut req =
                HumanInputRequest::new(id.clone(), question, &field, move |ans, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(ans), cx);
                });
            if !choices.is_empty() {
                req = req.choices(choices);
            }
            let answered = view_state
                .value(&sk)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "answer"))
                .filter(|s| !s.is_empty());
            if let Some(ans) = answered {
                req = req.answered(ans);
            }
            let interrupt_lbl = prop_str(node, "interruptLabel")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Interrupt".into());
            let v2 = view.clone();
            let sk2 = sk.clone();
            let nt2 = ntype.clone();
            let btn = Button::new((id, "interrupt"), interrupt_lbl)
                .variant(ButtonVariant::Danger)
                .size(ControlSize::Sm)
                .icon(IconName::Square)
                .disabled(disabled)
                .on_click(move |_, _, cx| {
                    emit_event(&v2, &sk2, &nt2, "ely:action", json!("interrupt"), cx);
                });
            v_stack().gap_2().child(req).child(btn).into_any_element()
        }

        "agent/SubAgentTree" => {
            let items = node
                .props
                .get("items")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let (mut nodes, open) = sub_agent_nodes(items);
            if nodes.is_empty() {
                nodes = parse_tree_nodes(
                    node.props
                        .get("items")
                        .and_then(Value::as_array)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                );
            }
            if nodes.is_empty() {
                nodes.push(TreeNode::new(
                    "root",
                    non_empty_or(&best_label(node), "Agent"),
                ));
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut tree = Tree::new(id, nodes)
                .disabled(disabled)
                .on_select(move |keys, _, cx| {
                    let vals: Vec<Value> = keys.iter().map(|k| json!(k.to_string())).collect();
                    emit_event(&v1, &sk1, &nt1, "change", Value::Array(vals), cx);
                });
            if let Some(sel) = view_state.value(&sk).and_then(Value::as_str) {
                tree = tree.selected([sel.to_owned()]);
            }
            tree.open(open).h(px(240.)).into_any_element()
        }

        "agent/TokenUsageChart" => {
            let max_tokens = prop_f64(node, "max")
                .filter(|m| m.is_finite() && *m >= 1.0)
                .unwrap_or(100.0) as usize;
            let used_tokens = (prop_f64(node, "value")
                .filter(|u| u.is_finite() && *u >= 0.0)
                .unwrap_or(25.0) as usize)
                .min(max_tokens.saturating_mul(10));
            let share = (used_tokens as f32 / max_tokens.max(1) as f32).clamp(0.0, 1.0);
            let series = ChartSeries::new(
                "Tokens",
                vec![
                    (used_tokens as f64 * 0.4).min(CHART_LIMIT * 0.5),
                    (used_tokens as f64 * 0.6).min(CHART_LIMIT * 0.5),
                    (used_tokens as f64).min(CHART_LIMIT * 0.5),
                ],
            );
            v_stack()
                .gap_2()
                .child(TokenCounter::new(used_tokens).limit(max_tokens))
                .child(Meter::new((id.clone(), "meter"), "Token budget", share))
                .child(BarChart::new((id, "bar"), ["Prompt", "Tools", "Total"]).series(series))
                .into_any_element()
        }

        "agent/TraceViewer" => {
            if node.node_type == "agent/EvalResultTable" {
                return Some(render_eval_result_table(
                    node, eid, state_key, view_state, disabled, view, window, cx,
                ));
            }
            let duration = prop_f64(node, "duration")
                .filter(|d| d.is_finite() && *d > 0.0)
                .unwrap_or(4600.0);
            let raw_tracks = arr_objs(node, "tracks");
            let mut track_names: Vec<String> = Vec::new();
            let mut spans: Vec<DebugSpan> = Vec::new();
            let mut selected_idx: Option<usize> = None;
            for (t_ix, tr) in raw_tracks.iter().enumerate() {
                let tname = obj_str(tr, &["label", "name"])
                    .unwrap_or_else(|| format!("Track {}", t_ix + 1));
                track_names.push(tname);
                if let Some(arr) = tr.get("spans").and_then(Value::as_array) {
                    for sp in arr.iter().filter_map(Value::as_object) {
                        let start = obj_f64(sp, "start").unwrap_or(0.0).clamp(0.0, duration);
                        let end = obj_f64(sp, "end")
                            .unwrap_or(start + 1.0)
                            .clamp(start + 0.1, duration.max(start + 0.1));
                        let name = obj_str(sp, &["label", "name", "value"])
                            .unwrap_or_else(|| "span".into());
                        if obj_bool(sp, "selected") {
                            selected_idx = Some(spans.len());
                        }
                        spans.push(DebugSpan {
                            track: t_ix,
                            name: name.into(),
                            start,
                            end,
                        });
                    }
                }
            }
            if track_names.is_empty() {
                track_names.push("Session".into());
            }
            if spans.is_empty() {
                spans.push(DebugSpan {
                    track: 0,
                    name: non_empty_or(&best_title(node), "trace").into(),
                    start: 0.0,
                    end: duration,
                });
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut tp = TimelineProfiler::new(id, track_names, spans, (0.0, duration)).on_select(
                move |ix, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(ix), cx);
                },
            );
            if let Some(sel) = view_state
                .value(&sk)
                .and_then(Value::as_u64)
                .map(|u| u as usize)
                .or(selected_idx)
            {
                tp = tp.selected(sel);
            }
            tp.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
