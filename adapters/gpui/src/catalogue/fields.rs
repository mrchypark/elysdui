use super::*;

impl CatalogueView {
    pub(super) fn render_fields(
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
            "forms/DateRangePicker"
                | "basic/color-picker"
                | "forms/ColorPicker"
                | "basic/signature-pad"
                | "forms/SignaturePad"
                | "basic/file-dropzone"
                | "forms/DropZone"
                | "basic/selectable-list"
                | "lists/ListBox"
                | "forms/ListBox"
                | "charts/Sparkline"
                | "basic/field-label"
                | "forms/FormLabel"
                | "basic/field-description"
                | "basic/coordinate-display"
                | "maps/CoordinateDisplay"
                | "basic/map-view"
                | "maps/MapView"
                | "basic/dialog"
                | "basic/popover"
                | "overlays/Dialog"
                | "overlays/AlertDialog"
                | "overlays/ConfirmDialog"
                | "feedback/ConfirmationCard"
                | "basic/menu"
                | "menus/Menu"
                | "menus/DropdownMenu"
                | "menus/ContextMenu"
                | "menus/OverflowMenu"
                | "forms/NumberInput"
                | "forms/Stepper"
                | "forms/Rating"
                | "basic/chip-group"
                | "basic/pin-bar"
                | "forms/ChoiceChips"
                | "forms/RangeSlider"
                | "forms/DateTimePicker"
                | "forms/TimePicker"
                | "forms/SearchInput"
        ) {
            return None;
        }
        let eid = eid.clone();
        let state_key = state_key.to_owned();
        let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");
        let readonly = prop_bool(node, "readonly");

        let el: AnyElement = match kind {
            "forms/DateRangePicker" => {
                let end_key = format!("{state_key}:end");
                let start = self
                    .values
                    .get(&state_key)
                    .or_else(|| node.props.get("value"))
                    .and_then(Value::as_str)
                    .and_then(|value| value.trim().parse::<Date>().ok());
                let end = self
                    .values
                    .get(&end_key)
                    .or_else(|| node.props.get("end"))
                    .and_then(Value::as_str)
                    .and_then(|value| value.trim().parse::<Date>().ok());
                let min = prop_str(node, "min").and_then(|value| value.trim().parse().ok());
                let max = prop_str(node, "max").and_then(|value| value.trim().parse().ok());
                let disabled = disabled || readonly;
                let start_view = view.clone();
                let start_key = state_key.clone();
                let start_type = node.node_type.clone();
                let end_view = view.clone();
                let event_key = state_key.clone();
                let end_type = node.node_type.clone();
                div()
                    .w_full()
                    .min_w_0()
                    .max_w_full()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        div().flex_1().min_w(px(220.)).max_w_full().child(
                            FormField::new(SharedString::from(format!("{eid}-start")), "Start")
                                .child(
                                    DatePicker::new(
                                        (gpui::ElementId::from(eid.clone()), "start"),
                                        start,
                                    )
                                    .disabled(disabled)
                                    .range(min.clone(), max.clone())
                                    .on_change(
                                        move |date, _, cx| {
                                            let _ = start_view.update(cx, |this, cx| {
                                                this.trigger_event(
                                                    &start_key,
                                                    &start_type,
                                                    "change",
                                                    json!(date.to_string()),
                                                    cx,
                                                );
                                            });
                                        },
                                    ),
                                ),
                        ),
                    )
                    .child(
                        div().flex_1().min_w(px(220.)).max_w_full().child(
                            FormField::new(SharedString::from(format!("{eid}-end")), "End").child(
                                DatePicker::new((gpui::ElementId::from(eid), "end"), end)
                                    .disabled(disabled)
                                    .range(min, max)
                                    .on_change(move |date, _, cx| {
                                        let _ = end_view.update(cx, |this, cx| {
                                            let value = json!(date.to_string());
                                            this.values.insert(end_key.clone(), value.clone());
                                            this.push_event(CatalogueEvent {
                                                node_id: event_key.clone(),
                                                component_type: end_type.clone(),
                                                event: "change".into(),
                                                value: value.clone(),
                                            });
                                            this.dispatch_actions(
                                                &event_key,
                                                "change",
                                                &json!({"value": value, "action": "change"}),
                                                cx,
                                            );
                                            cx.notify();
                                        });
                                    }),
                            ),
                        ),
                    )
                    .into_any_element()
            }
            "basic/color-picker" | "forms/ColorPicker" => {
                let raw = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_default();
                let color = parse_color_hsla(&raw, Hsla::default());
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                ColorPicker::new(eid, color)
                    .disabled(disabled || readonly)
                    .on_change(move |picked, _, cx| {
                        let rgba = Rgba::from(picked);
                        let hex = format!(
                            "#{:02x}{:02x}{:02x}",
                            (rgba.r.clamp(0.0, 1.0) * 255.0).round() as u8,
                            (rgba.g.clamp(0.0, 1.0) * 255.0).round() as u8,
                            (rgba.b.clamp(0.0, 1.0) * 255.0).round() as u8
                        );
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(hex), cx);
                        });
                    })
                    .into_any_element()
            }
            "basic/signature-pad" | "forms/SignaturePad" => {
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let value = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_default();
                let ink = signature_image(&value, cx);
                let count = window.use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "stroke-count"),
                    cx,
                    |_, _| 0usize,
                );
                if !value.starts_with("data:image/png;base64,") && *count.read(cx) != 0 {
                    count.update(cx, |count, _| *count = 0);
                }
                let shown_count = *count.read(cx);
                let typed = self.inputs.get(&state_key).cloned();
                let background = value.clone();
                let input = typed.clone();
                let mut pad = SignaturePad::new(eid, [])
                    .label(prop_str(node, "label").unwrap_or_else(|| "Signature".into()))
                    .reset_on(value.clone())
                    .occupied(!value.is_empty())
                    .disabled(disabled || readonly)
                    .on_change(move |strokes, size, _, cx| {
                        let value = match signature_png(strokes, size, &background, cx) {
                            Ok(value) => value,
                            Err(error) => {
                                let _ = v.update(cx, |this, cx| {
                                    this.validation_error = Some(error);
                                    cx.notify();
                                });
                                return;
                            }
                        };
                        count.update(cx, |count, cx| {
                            *count = if strokes.is_empty() {
                                0
                            } else {
                                count.saturating_add(strokes.len())
                            };
                            cx.notify();
                        });
                        if let Some(input) = &input {
                            input.update(cx, |input, cx| input.set_text(String::new(), cx));
                        }
                        let _ = v.update(cx, |this, cx| {
                            this.validation_error = None;
                            this.trigger_event(&sk, &ntype, "change", json!(value), cx);
                        });
                    });
                if let Some(ink) = ink {
                    pad = pad.restored_ink(ink);
                }
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when_some(prop_str(node, "label"), |root, label| {
                        root.child(Label::new(label))
                    })
                    .child(pad)
                    .child(Caption::new(format!(
                        "{shown_count} {}",
                        if shown_count == 1 {
                            "stroke"
                        } else {
                            "strokes"
                        }
                    )))
                    .when_some(typed, |root, input| {
                        root.child(
                            div()
                                .debug_selector(|| "signature-pad-typed-input".into())
                                .child(Input::new(&input)),
                        )
                    })
                    .into_any_element()
            }
            "basic/file-dropzone" | "forms/DropZone" => {
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let multiple = prop_bool(node, "multiple");
                let accept = prop_str(node, "accept").unwrap_or_default();
                let mut zone = DropZone::new(eid).disabled(disabled);
                if multiple {
                    zone = zone.multiple();
                }
                if let Some(label) = prop_str(node, "label").filter(|s| !s.is_empty()) {
                    zone = zone.label(label);
                }
                if let Some(hint) = prop_str(node, "hint")
                    .filter(|s| !s.is_empty())
                    .or_else(|| prop_str(node, "caption").filter(|s| !s.is_empty()))
                {
                    zone = zone.hint(hint);
                }
                zone.on_drop(move |paths, _, cx| {
                    let _ = v.update(cx, |this, cx| {
                        this.select_files(&sk, &ntype, paths, multiple, &accept, cx);
                    });
                })
                .into_any_element()
            }
            "basic/selectable-list" | "lists/ListBox" | "forms/ListBox" => {
                let choices = extract_choices(node);
                let safe_choices = choices;
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned);
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let mut lb = ListBox::new(eid, safe_choices);
                if let Some(sel) = selected {
                    lb = lb.selected([sel]);
                }
                lb.on_change(move |picked, _, cx| {
                    let vals: Vec<Value> = picked
                        .iter()
                        .map(|s| Value::String(s.to_string()))
                        .collect();
                    let next = vals.first().cloned().unwrap_or(Value::Null);
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&sk, &ntype, "change", next, cx);
                    });
                })
                .into_any_element()
            }
            "charts/Sparkline" => {
                let pts: Vec<f32> = node
                    .props
                    .get("values")
                    .or_else(|| node.props.get("points"))
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|value| {
                        value
                            .as_f64()
                            .or_else(|| value.get("y").and_then(Value::as_f64))
                    })
                    .filter(|value| value.is_finite())
                    .map(|value| value as f32)
                    .collect();
                if pts.is_empty() {
                    Caption::new("No chart data").into_any_element()
                } else {
                    Sparkline::new(pts).into_any_element()
                }
            }
            "basic/field-label" | "forms/FormLabel" => {
                FormLabel::new(eid, non_empty_or(&best_label(node), "Label")).into_any_element()
            }
            "basic/field-description" => {
                Caption::new(best_body(node).unwrap_or_default()).into_any_element()
            }
            "basic/coordinate-display" | "maps/CoordinateDisplay" => {
                let title = non_empty_or(&best_title(node), "Coordinates");
                let value = prop_str(node, "value").unwrap_or_else(|| "0.0, 0.0".into());
                Card::new()
                    .header(CardHeader::new(title))
                    .child(
                        h_stack()
                            .gap_2()
                            .items_center()
                            .child(SelectableText::new(eid.clone(), value.clone()))
                            .child(
                                CopyButton::new(SharedString::from(format!("{eid}-copy")), value)
                                    .disabled(disabled),
                            ),
                    )
                    .into_any_element()
            }
            "basic/map-view" | "maps/MapView" => {
                let title = non_empty_or(&best_title(node), "Map");
                let center_text = node
                    .props
                    .get("center")
                    .and_then(|c| {
                        let lat = c.get("latitude").and_then(Value::as_f64)?;
                        let lon = c.get("longitude").and_then(Value::as_f64)?;
                        Some(format!("{lat:.4}, {lon:.4}"))
                    })
                    .unwrap_or_else(|| "Map view".into());
                let mut card = Card::new().header(
                    CardHeader::new(title).description(center_text).action(
                        Badge::new(prop_str(node, "mode").unwrap_or_else(|| "markers".into()))
                            .tone(Tone::Info),
                    ),
                );
                let points = node
                    .props
                    .get("points")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let mut row = h_stack().flex_wrap().gap_1();
                for (idx, pt) in points.iter().take(12).enumerate() {
                    let lbl = pt
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or("Marker")
                        .to_owned();
                    let val = pt
                        .get("value")
                        .and_then(Value::as_str)
                        .unwrap_or(&lbl)
                        .to_owned();
                    let v = view.clone();
                    let sk = state_key.clone();
                    let ntype = node.node_type.clone();
                    row = row.child(
                        Button::new(SharedString::from(format!("{eid}-pt-{idx}")), lbl)
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                                });
                            }),
                    );
                }
                card = card.child(row);
                card.into_any_element()
            }
            "basic/dialog"
            | "basic/popover"
            | "overlays/Dialog"
            | "overlays/AlertDialog"
            | "overlays/ConfirmDialog"
            | "feedback/ConfirmationCard" => {
                let title = non_empty_or(&best_title(node), "Confirm");
                let body = best_body(node).unwrap_or_default();
                let confirm_label =
                    prop_str(node, "actionLabel").unwrap_or_else(|| "Confirm".into());
                let v_ok = view.clone();
                let v_cancel = view.clone();
                let nid_ok = node.id.clone();
                let nid_cancel = node.id.clone();
                let ntype_ok = node.node_type.clone();
                let ntype_cancel = node.node_type.clone();
                let mut card = ConfirmationCard::new(eid, title)
                    .confirm(confirm_label)
                    .disabled(disabled);
                if !body.is_empty() {
                    card = card.body(body);
                }
                if node.node_type == "overlays/AlertDialog" {
                    card = card.destructive();
                }
                card.on_confirm(move |_, cx| {
                    let _ = v_ok.update(cx, |this, cx| {
                        this.trigger_event(&nid_ok, &ntype_ok, "ely:action", json!("confirm"), cx);
                    });
                })
                .on_cancel(move |_, cx| {
                    let _ = v_cancel.update(cx, |this, cx| {
                        this.trigger_event(
                            &nid_cancel,
                            &ntype_cancel,
                            "ely:action",
                            json!("cancel"),
                            cx,
                        );
                    });
                })
                .into_any_element()
            }
            "basic/menu" | "menus/Menu" | "menus/DropdownMenu" | "menus/ContextMenu"
            | "menus/OverflowMenu" => crate::catalogue_ext::native_menus::render(
                kind, node, &eid, &state_key, self, window, cx, view,
            )?,
            "forms/NumberInput" => {
                let label = non_empty_or(&best_label(node), "Number");
                let min = prop_f64(node, "min").unwrap_or(-1_000_000.0);
                let raw_max = prop_f64(node, "max").unwrap_or(1_000_000.0);
                let max = if raw_max >= min { raw_max } else { min };
                let step = prop_f64(node, "step").filter(|s| *s > 0.0).unwrap_or(1.0);
                let val = self
                    .values
                    .get(&state_key)
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "value"))
                    .unwrap_or(min.max(0.0))
                    .clamp(min, max);
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label)
                    .child(
                        NumberInput::new(eid, val)
                            .range(min, max)
                            .step(step)
                            .disabled(disabled || readonly)
                            .on_change(move |next, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&sk, &ntype, "change", json!(next), cx);
                                });
                            }),
                    )
                    .into_any_element()
            }
            "forms/Stepper" => {
                let label = non_empty_or(&best_label(node), "Stepper");
                let min = prop_f64(node, "min").unwrap_or(0.0);
                let raw_max = prop_f64(node, "max").unwrap_or(100.0);
                let max = if raw_max >= min { raw_max } else { min + 10.0 };
                let step = prop_f64(node, "step").filter(|s| *s > 0.0).unwrap_or(1.0);
                let val = self
                    .values
                    .get(&state_key)
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "value"))
                    .unwrap_or(min)
                    .clamp(min, max);
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label)
                    .child(
                        h_stack().child(
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-step-{id}")
                                })
                                .child(
                                    Stepper::new(eid, val)
                                        .range(min, max)
                                        .step(step)
                                        .disabled(disabled || readonly)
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
                        ),
                    )
                    .into_any_element()
            }
            "forms/Rating" => {
                let label = non_empty_or(&best_label(node), "Rating");
                let max = prop_f64(node, "max").unwrap_or(5.0).clamp(1.0, 10.0) as u8;
                let val = self
                    .values
                    .get(&state_key)
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "value"))
                    .unwrap_or(0.0)
                    .clamp(0.0, f64::from(max)) as u8;
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label)
                    .child(
                        h_stack().child(
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-rate-{id}")
                                })
                                .child(
                                    Rating::new(eid, val)
                                        .max(max)
                                        .disabled(disabled || readonly)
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
                        ),
                    )
                    .into_any_element()
            }
            "basic/chip-group" | "basic/pin-bar" | "forms/ChoiceChips" => {
                let label = non_empty_or(&best_label(node), "Choices");
                let choices = extract_choices(node);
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
                FormField::new(SharedString::from(format!("{eid}-field")), label)
                    .child({
                        let chips = ChoiceChips::new(eid, safe_choices).selected(selected);
                        if disabled || readonly {
                            chips.into_any_element()
                        } else {
                            chips
                                .on_change(move |picked, _, cx| {
                                    let vals: Vec<Value> =
                                        picked.iter().map(|s| json!(s.to_string())).collect();
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(
                                            &sk,
                                            &ntype,
                                            "change",
                                            Value::Array(vals),
                                            cx,
                                        );
                                    });
                                })
                                .into_any_element()
                        }
                    })
                    .into_any_element()
            }
            "forms/RangeSlider" => {
                let min = prop_f64(node, "min").unwrap_or(0.0);
                let raw_max = prop_f64(node, "max").unwrap_or(100.0);
                let max = if raw_max > min { raw_max } else { min + 100.0 };
                let step = prop_f64(node, "step").filter(|s| *s > 0.0).unwrap_or(1.0);
                let stored = self.values.get(&state_key).and_then(Value::as_array);
                let low = stored
                    .and_then(|values| values.first())
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "value"))
                    .unwrap_or(min)
                    .clamp(min, max);
                let high = stored
                    .and_then(|values| values.get(1))
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "end"))
                    .unwrap_or(max)
                    .clamp(low, max);
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                RangeSlider::new(eid, low, high)
                    .range(min, max)
                    .step(step)
                    .disabled(disabled || readonly)
                    .on_change(move |(a, b), _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!([a, b]), cx);
                        });
                    })
                    .into_any_element()
            }
            "forms/DateTimePicker" | "forms/TimePicker" => {
                let label = non_empty_or(&best_label(node), "Date & time");
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label)
                    .child(
                        DatePicker::new(eid, self.current_date(&state_key, node))
                            .disabled(disabled || readonly)
                            .on_change(move |date, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(
                                        &sk,
                                        &ntype,
                                        "change",
                                        json!(date.to_string()),
                                        cx,
                                    );
                                });
                            }),
                    )
                    .into_any_element()
            }
            "forms/SearchInput" => {
                let label = non_empty_or(&best_label(node), "Search");
                let mut field = FormField::new(SharedString::from(format!("{eid}-field")), label);
                if let Some(input_entity) = self.inputs.get(&state_key) {
                    field = field.child(SearchInput::new(eid, input_entity));
                } else {
                    field = field.child(Caption::new(prop_str(node, "value").unwrap_or_default()));
                }
                field.into_any_element()
            }
            _ => return None,
        };
        Some(el)
    }
}
