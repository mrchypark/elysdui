use super::*;

impl CatalogueView {
    pub(super) fn render_actions(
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
            "buttons/SegmentedControl"
                | "buttons/ToggleGroup"
                | "basic/action-bar"
                | "basic/sticky-footer"
                | "buttons/ActionBar"
                | "buttons/ButtonGroup"
                | "buttons/ActionSheet"
                | "basic/pagination"
                | "basic/pager"
                | "navigation/Pagination"
                | "basic/stepper"
                | "navigation/Steps"
                | "navigation/Wizard"
                | "basic/drawer"
                | "overlays/Sheet"
                | "overlays/Drawer"
        ) {
            return None;
        }
        let eid = eid.clone();
        let state_key = state_key.to_owned();
        let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");
        let readonly = prop_bool(node, "readonly");

        let el: AnyElement = match kind {
            "buttons/SegmentedControl" => {
                let choices = extract_grouped_choices(node);
                let safe_choices = choices;
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .filter(|s| safe_choices.iter().any(|c| c.value.as_ref() == *s))
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_else(|| safe_choices[0].value.to_string());
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let mut seg = SegmentedControl::new(eid, selected).disabled(disabled || readonly);
                for ch in safe_choices {
                    seg = seg.segment(ch.value, ch.label, None);
                }
                h_stack()
                    .child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-seg-{id}")
                            })
                            .child(seg.on_change(move |picked, _, cx| {
                                let val = picked.to_string();
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                                });
                            })),
                    )
                    .into_any_element()
            }
            "buttons/ToggleGroup" => {
                let choices = extract_grouped_choices(node);
                let safe_choices = choices;
                let selected: Vec<String> = match self.values.get(&state_key) {
                    Some(Value::Array(arr)) => arr
                        .iter()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect(),
                    Some(Value::String(s)) => vec![s.clone()],
                    _ => node
                        .props
                        .get("options")
                        .and_then(Value::as_array)
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(Value::as_object)
                                .cloned()
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_else(|| extract_item_objects(node))
                        .into_iter()
                        .filter(|item| {
                            item.get("pressed")
                                .and_then(Value::as_bool)
                                .unwrap_or(false)
                                || item
                                    .get("selected")
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false)
                        })
                        .filter_map(|item| {
                            item.get("value")
                                .or_else(|| item.get("id"))
                                .or_else(|| item.get("label"))
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                        })
                        .collect(),
                };
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let mut tg = ToggleGroup::new(eid)
                    .selected(selected)
                    .disabled(disabled || readonly);
                for ch in safe_choices {
                    tg = tg.item(
                        ToggleItem::new(ch.value)
                            .label(ch.label)
                            .disabled(ch.disabled),
                    );
                }
                if disabled || readonly {
                    tg.into_any_element()
                } else {
                    tg.on_change(move |picked, _, cx| {
                        let vals: Vec<Value> =
                            picked.iter().map(|s| json!(s.to_string())).collect();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::Array(vals), cx);
                        });
                    })
                    .into_any_element()
                }
            }
            "basic/action-bar"
            | "basic/sticky-footer"
            | "buttons/ActionBar"
            | "buttons/ButtonGroup" => {
                let button = |idx: usize, ch: Choice| {
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let val = ch.value.to_string();
                    Button::new(SharedString::from(format!("{eid}-ab-{idx}")), ch.label)
                        .size(ControlSize::Sm)
                        .disabled(disabled || ch.disabled)
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-btn-{id}-{idx}")
                        })
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&nid, &ntype, "click", json!(val), cx);
                            });
                        })
                };
                if node.node_type == "buttons/ButtonGroup"
                    && node
                        .props
                        .get("groups")
                        .and_then(Value::as_array)
                        .is_some_and(|groups| !groups.is_empty())
                {
                    let mut groups = v_stack().gap_2();
                    let mut button_index = 0usize;
                    for group in node
                        .props
                        .get("groups")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                    {
                        let label = group
                            .get("label")
                            .or_else(|| group.get("value"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let mut button_group = ButtonGroup::new();
                        for (item_index, item) in group
                            .get("items")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .enumerate()
                        {
                            let choice = if let Some(value) = item.as_str() {
                                Some(Choice::new(value, value))
                            } else {
                                item.as_object().map(|item| {
                                    let label = item
                                        .get("label")
                                        .or_else(|| item.get("title"))
                                        .or_else(|| item.get("name"))
                                        .or_else(|| item.get("value"))
                                        .and_then(Value::as_str)
                                        .unwrap_or("Item");
                                    let value = item
                                        .get("value")
                                        .or_else(|| item.get("id"))
                                        .or_else(|| item.get("name"))
                                        .or_else(|| item.get("label"))
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                        .unwrap_or_else(|| format!("item-{item_index}"));
                                    let choice = Choice::new(value, label);
                                    if item.get("disabled").and_then(Value::as_bool) == Some(true) {
                                        choice.disabled()
                                    } else {
                                        choice
                                    }
                                })
                            };
                            if let Some(choice) = choice {
                                button_group = button_group.button(button(button_index, choice));
                                button_index += 1;
                            }
                        }
                        let mut section = v_stack().gap_1();
                        if !label.is_empty() {
                            section = section.child(Label::new(label));
                        }
                        groups = groups.child(section.child(button_group));
                    }
                    groups.into_any_element()
                } else {
                    let choices = extract_choices(node);
                    if node.node_type == "buttons/ButtonGroup" {
                        choices
                            .into_iter()
                            .enumerate()
                            .fold(ButtonGroup::new(), |group, (idx, choice)| {
                                group.button(button(idx, choice))
                            })
                            .into_any_element()
                    } else {
                        choices
                            .into_iter()
                            .enumerate()
                            .fold(ActionBar::new(), |bar, (idx, choice)| {
                                bar.child(button(idx, choice))
                            })
                            .into_any_element()
                    }
                }
            }
            "buttons/ActionSheet" => {
                let title = non_empty_or(&best_title(node), "Actions");
                let choices = extract_choices(node);
                let card = Card::new().header(CardHeader::new(title));
                let mut list = v_stack().gap_1();
                for (idx, ch) in choices.into_iter().enumerate() {
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let val = ch.value.to_string();
                    list = list.child(
                        Button::new(SharedString::from(format!("{eid}-as-{idx}")), ch.label)
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Secondary)
                            .disabled(disabled || ch.disabled)
                            .on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&nid, &ntype, "click", json!(val), cx);
                                });
                            }),
                    );
                }
                card.child(list).into_any_element()
            }
            "basic/pagination" | "basic/pager" | "navigation/Pagination" => {
                if node.props.contains_key("items") {
                    return Some(crate::catalogue_ext::paging::declared_pages(
                        node, &eid, &state_key, self, view,
                    ));
                }
                let total = prop_f64(node, "total").unwrap_or(1.0).clamp(1.0, 10_000.0) as usize;
                let current = self
                    .values
                    .get(&state_key)
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "page"))
                    .unwrap_or(1.0)
                    .clamp(1.0, total as f64) as usize;
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                h_stack()
                    .child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-page-{id}")
                            })
                            .child(
                                Pagination::new(eid, current, total)
                                    .disabled(disabled)
                                    .previous_disabled(prop_bool(node, "previousDisabled"))
                                    .next_disabled(prop_bool(node, "nextDisabled"))
                                    .when(prop_bool(node, "jump"), |pagination| pagination.jump())
                                    .on_change(move |next, _, cx| {
                                        let _ = v.update(cx, |this, cx| {
                                            this.trigger_event(
                                                &sk,
                                                &ntype,
                                                "change",
                                                json!(next),
                                                cx,
                                            );
                                        });
                                    }),
                            ),
                    )
                    .into_any_element()
            }
            "basic/stepper" | "navigation/Steps" | "navigation/Wizard" => {
                let compact = window.viewport_size().width < window.rem_size() * 48.;
                let choices = extract_choices(node);
                let items = node
                    .props
                    .get("items")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let current = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .and_then(|value| {
                        choices
                            .iter()
                            .position(|choice| choice.value.as_ref() == value)
                    })
                    .or_else(|| choices.iter().position(|choice| !choice.disabled))
                    .unwrap_or(0);
                let completed = items
                    .iter()
                    .map(|item| item.get("completed").and_then(Value::as_bool) == Some(true))
                    .collect::<Vec<_>>();
                let markers = items
                    .iter()
                    .map(|item| {
                        item.get("number")
                            .or_else(|| item.get("ordinal"))
                            .and_then(Value::as_str)
                            .map(SharedString::from)
                    })
                    .collect::<Vec<_>>();
                let values = choices
                    .iter()
                    .map(|choice| choice.value.to_string())
                    .collect::<Vec<_>>();
                let change_values = values.clone();
                let change_view = view.clone();
                let change_key = state_key.clone();
                let change_type = node.node_type.clone();
                let change = move |ix: usize, cx: &mut App| {
                    let value = change_values.get(ix).cloned().unwrap_or_default();
                    let v = change_view.clone();
                    let sk = change_key.clone();
                    let ntype = change_type.clone();
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&sk, &ntype, "change", json!(value), cx);
                    });
                };
                let steps_vertical = prop_bool(node, "vertical")
                    || (node.node_type == "navigation/Steps" && compact);
                if node.node_type == "basic/stepper" || steps_vertical {
                    let steps = Steps::new(eid, choices, current)
                        .completed(completed)
                        .markers(markers)
                        .disabled(disabled)
                        .debug_prefix(node.id.clone())
                        .on_select(move |ix, _, cx| change(ix, cx));
                    steps
                        .when(steps_vertical, Steps::vertical)
                        .into_any_element()
                } else {
                    let stage = items
                        .get(current)
                        .and_then(Value::as_object)
                        .and_then(|item| {
                            item.get("stageContent")
                                .or_else(|| item.get("content"))
                                .and_then(Value::as_str)
                        })
                        .map(ToOwned::to_owned)
                        .or_else(|| prop_str(node, "content"))
                        .unwrap_or_default();
                    let finish = {
                        let value = values.get(current).cloned().unwrap_or_default();
                        let v = view.clone();
                        let sk = state_key.clone();
                        let ntype = node.node_type.clone();
                        move |cx: &mut App| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&sk, &ntype, "change", json!(value), cx);
                            });
                        }
                    };
                    div()
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("wizard-root-{id}")
                        })
                        .child(
                            Wizard::new(
                                eid,
                                choices,
                                current,
                                move |ix, _, cx| change(ix, cx),
                                move |_, cx| finish(cx),
                            )
                            .content(
                                div()
                                    .debug_selector({
                                        let id = node.id.clone();
                                        let value =
                                            values.get(current).cloned().unwrap_or_default();
                                        move || format!("wizard-stage-{id}-{value}")
                                    })
                                    .child(Paragraph::new(stage)),
                            )
                            .completed(completed)
                            .markers(markers)
                            .disabled(disabled)
                            .debug_prefix(node.id.clone())
                            .compact_steps(compact)
                            .next_label(
                                prop_str(node, "actionLabel").unwrap_or_else(|| "Next".into()),
                            ),
                        )
                        .into_any_element()
                }
            }
            "basic/drawer" | "overlays/Sheet" | "overlays/Drawer" => {
                let open = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_bool)
                    .unwrap_or_else(|| prop_bool(node, "open") || prop_bool(node, "checked"));
                let title = non_empty_or(&best_title(node), "Sheet");
                let trigger_label = non_empty_or(&best_label(node), &title);
                let body = best_body(node).unwrap_or_default();
                let v_open = view.clone();
                let v_close = view.clone();
                let sk_open = state_key.clone();
                let sk_close = state_key.clone();
                let ntype_open = node.node_type.clone();
                let ntype_close = node.node_type.clone();
                let mut box_el = v_stack().gap_2().child(
                    Button::new(SharedString::from(format!("{eid}-open")), trigger_label)
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-sheet-open-{id}")
                        })
                        .variant(ButtonVariant::Secondary)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            let _ = v_open.update(cx, |this, cx| {
                                this.trigger_event(
                                    &sk_open,
                                    &ntype_open,
                                    "change",
                                    json!(true),
                                    cx,
                                );
                            });
                        }),
                );
                if open {
                    let place = match prop_str(node, "side")
                        .map(|s| s.to_ascii_lowercase())
                        .as_deref()
                    {
                        Some("left") => Place::Left,
                        Some("right") => Place::Right,
                        Some("top") => Place::Top,
                        Some("bottom") => Place::Bottom,
                        _ => Place::Bottom,
                    };
                    let mut sheet = Sheet::new(eid.clone(), place, title, move |_, cx| {
                        let _ = v_close.update(cx, |this, cx| {
                            this.trigger_event(&sk_close, &ntype_close, "change", json!(false), cx);
                        });
                    });
                    let mut has_children = false;
                    if let Some(items) = node.slots.get("body") {
                        for child in items {
                            has_children = true;
                            sheet = sheet.child(self.render_node(child, &eid, window, cx, view));
                        }
                    }
                    for child in &node.children {
                        has_children = true;
                        sheet = sheet.child(self.render_node(child, &eid, window, cx, view));
                    }
                    if !has_children || !body.is_empty() {
                        sheet = sheet.child(Paragraph::new(body));
                    }
                    box_el = box_el.child(sheet);
                }
                box_el.into_any_element()
            }
            _ => return None,
        };
        Some(el)
    }
}
