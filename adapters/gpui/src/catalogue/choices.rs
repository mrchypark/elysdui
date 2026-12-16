use super::*;

impl CatalogueView {
    pub(super) fn render_choices(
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
            "forms/AutoResizeInput"
                | "basic/checkbox"
                | "forms/Checkbox"
                | "forms/CheckboxCard"
                | "basic/switch"
                | "forms/Switch"
                | "basic/select"
                | "forms/Select"
                | "forms/TimezoneSelect"
                | "basic/combobox"
                | "forms/Combobox"
                | "basic/multi-select"
                | "forms/MultiSelect"
                | "basic/radio-group"
                | "forms/RadioGroup"
                | "forms/Radio"
                | "basic/slider"
                | "forms/Slider"
                | "basic/progress"
                | "motion/ProgressBar"
                | "data/Meter"
                | "basic/breadcrumb"
                | "navigation/Breadcrumb"
                | "basic/accordion"
                | "layout/Accordion"
                | "layout/Collapsible"
                | "basic/data-table"
                | "basic/table"
                | "tables/DataTable"
                | "tables/Table"
                | "basic/datalist"
                | "basic/description-list"
                | "basic/dl"
                | "data/DescriptionList"
                | "data/PropertyGrid"
                | "basic/timeline"
                | "data/Timeline"
                | "data/TimelineItem"
                | "data/ActivityFeed"
                | "basic/code-block"
                | "typography/Code"
                | "typography/SelectableText"
                | "typography/CopyableText"
                | "basic/kbd"
                | "typography/Kbd"
                | "basic/kbd-group"
                | "typography/KbdCombo"
                | "basic/tag-input"
                | "forms/TagInput"
                | "basic/key-value-input"
                | "forms/KeyValueInput"
                | "basic/calendar"
                | "forms/Calendar"
                | "basic/date-picker"
                | "forms/DatePicker"
        ) {
            return None;
        }
        let eid = eid.clone();
        let state_key = state_key.to_owned();
        let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");
        let readonly = prop_bool(node, "readonly");

        let el: AnyElement = match kind {
            "forms/AutoResizeInput" => crate::catalogue_ext::remaining_aliases::render(
                "forms/TextArea",
                node,
                &eid,
                &state_key,
                self,
                window,
                cx,
                view,
            )
            .unwrap_or_else(|| {
                self.render_text_input_node(node, &eid, &state_key, disabled, readonly, cx, view)
            }),
            "basic/checkbox" | "forms/Checkbox" | "forms/CheckboxCard" => {
                let label = non_empty_or(&best_label(node), "Checkbox");
                let checked = self.current_bool(&state_key, node);
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label.clone())
                    .child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-cb-{id}")
                            })
                            .child(
                                Checkbox::new(eid, checked)
                                    .label(label)
                                    .disabled(disabled || readonly)
                                    .on_change(move |next, _, cx| {
                                        let _ = v.update(cx, |this, cx| {
                                            this.trigger_event(
                                                &sk,
                                                &ntype,
                                                "change",
                                                Value::Bool(next),
                                                cx,
                                            );
                                        });
                                    }),
                            ),
                    )
                    .into_any_element()
            }
            "basic/switch" | "forms/Switch" => {
                let label = non_empty_or(&best_label(node), "Switch");
                let checked = self.current_bool(&state_key, node);
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label.clone())
                    .child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-sw-{id}")
                            })
                            .child(
                                Switch::new(eid, checked)
                                    .label(label)
                                    .disabled(disabled || readonly)
                                    .on_change(move |next, _, cx| {
                                        let _ = v.update(cx, |this, cx| {
                                            this.trigger_event(
                                                &sk,
                                                &ntype,
                                                "change",
                                                Value::Bool(next),
                                                cx,
                                            );
                                        });
                                    }),
                            ),
                    )
                    .into_any_element()
            }
            "basic/select" | "forms/Select" | "forms/TimezoneSelect" => {
                let label = non_empty_or(&best_label(node), "Select");
                let choices = extract_choices(node);
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| choices.first().map(|c| c.value.to_string()))
                    .unwrap_or_default();
                let is_disabled = disabled || readonly || choices.is_empty();
                let safe_choices = if choices.is_empty() {
                    vec![Choice::new("", "None")]
                } else {
                    choices
                };
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label.clone())
                    .child(
                        Select::new(eid, safe_choices)
                            .label(label)
                            .selected(selected)
                            .disabled(is_disabled)
                            .on_change(move |picked, _, cx| {
                                let val = picked.to_string();
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(
                                        &sk,
                                        &ntype,
                                        "change",
                                        Value::String(val),
                                        cx,
                                    );
                                });
                            }),
                    )
                    .into_any_element()
            }
            "basic/combobox" | "forms/Combobox" => {
                let safe_choices = extract_choices(node);
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .filter(|value| safe_choices.iter().any(|choice| choice.value == *value))
                    .map(ToOwned::to_owned)
                    .or_else(|| {
                        prop_str(node, "value").filter(|value| {
                            safe_choices.iter().any(|choice| choice.value == *value)
                        })
                    })
                    .or_else(|| {
                        node.props
                            .get("options")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .find(|option| {
                                option.get("selected").and_then(Value::as_bool) == Some(true)
                            })
                            .and_then(|option| {
                                option
                                    .get("value")
                                    .or_else(|| option.get("id"))
                                    .or_else(|| option.get("name"))
                                    .or_else(|| option.get("label"))
                                    .and_then(Value::as_str)
                            })
                            .filter(|value| {
                                safe_choices.iter().any(|choice| choice.value == *value)
                            })
                            .map(ToOwned::to_owned)
                    });
                if readonly && !disabled {
                    let value = selected
                        .as_deref()
                        .and_then(|value| {
                            safe_choices
                                .iter()
                                .find(|choice| choice.value == value)
                                .map(|choice| choice.label.to_string())
                        })
                        .or_else(|| prop_str(node, "placeholder"))
                        .unwrap_or_default();
                    let colors = &cx.theme().colors;
                    let box_el = div()
                        .id(SharedString::from(format!("{eid}-ro")))
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-combobox-readonly-{id}")
                        })
                        .w_full()
                        .min_h(px(36.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .px_3()
                        .py_1p5()
                        .rounded(px(6.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.bg)
                        .child(div().flex_1().min_w_0().child(SelectableText::new(
                            SharedString::from(format!("{eid}-sel")),
                            value.clone(),
                        )))
                        .child(
                            CopyButton::new(SharedString::from(format!("{eid}-copy")), value)
                                .disabled(disabled),
                        );
                    FormField::new(
                        SharedString::from(format!("{eid}-field")),
                        non_empty_or(&best_label(node), "Combobox"),
                    )
                    .child(box_el)
                    .into_any_element()
                } else if let Some(input_entity) = self.inputs.get(&state_key) {
                    let v = view.clone();
                    let ntype = node.node_type.clone();
                    let sk = state_key.clone();
                    let mut combobox = Combobox::new(eid.clone(), input_entity, safe_choices);
                    if node.node_type == "forms/Autocomplete" || prop_bool(node, "free") {
                        combobox = combobox.free();
                    }
                    if let Some(selected) = selected {
                        combobox = combobox.selected(selected);
                    }
                    if !(disabled || readonly) {
                        combobox = combobox.on_change(move |picked, _, cx| {
                            let val = picked.to_string();
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&sk, &ntype, "change", Value::String(val), cx);
                            });
                        });
                    }
                    FormField::new(
                        SharedString::from(format!("{eid}-field")),
                        non_empty_or(&best_label(node), "Combobox"),
                    )
                    .child(combobox)
                    .into_any_element()
                } else {
                    Label::new(non_empty_or(&best_label(node), "Combobox")).into_any_element()
                }
            }
            "basic/multi-select" | "forms/MultiSelect" => {
                let safe_choices = extract_choices(node);
                let is_disabled = disabled || readonly || safe_choices.is_empty();
                let selected = if let Some(value) = self.values.get(&state_key) {
                    match value {
                        Value::Array(values) => values
                            .iter()
                            .filter_map(Value::as_str)
                            .map(ToOwned::to_owned)
                            .collect(),
                        Value::String(value) => vec![value.clone()],
                        _ => Vec::new(),
                    }
                } else {
                    node.props
                        .get("options")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter(|option| {
                            option.get("selected").and_then(Value::as_bool) == Some(true)
                        })
                        .filter_map(|option| {
                            option
                                .get("value")
                                .or_else(|| option.get("id"))
                                .or_else(|| option.get("name"))
                                .or_else(|| option.get("label"))
                                .and_then(Value::as_str)
                        })
                        .map(ToOwned::to_owned)
                        .collect()
                };
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                MultiSelect::new(eid, safe_choices)
                    .selected(selected)
                    .disabled(is_disabled)
                    .on_change(move |picked, _, cx| {
                        let vals: Vec<Value> = picked
                            .iter()
                            .map(|s| Value::String(s.to_string()))
                            .collect();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::Array(vals), cx);
                        });
                    })
                    .into_any_element()
            }
            "basic/radio-group" | "forms/RadioGroup" | "forms/Radio" => {
                let choices = extract_choices(node);
                let safe_choices = choices;
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| {
                        node.props
                            .get("options")
                            .and_then(Value::as_array)
                            .and_then(|options| {
                                options
                                    .iter()
                                    .find(|option| {
                                        option.get("selected").and_then(Value::as_bool)
                                            == Some(true)
                                    })
                                    .and_then(|option| option.get("value").and_then(Value::as_str))
                                    .map(ToOwned::to_owned)
                            })
                    })
                    .unwrap_or_else(|| safe_choices[0].value.to_string());
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let radio = RadioGroup::new(eid, safe_choices)
                    .selected(selected)
                    .disabled(disabled);
                if disabled || readonly {
                    radio.into_any_element()
                } else {
                    radio
                        .on_change(move |picked, _, cx| {
                            let val = picked.to_string();
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&sk, &ntype, "change", Value::String(val), cx);
                            });
                        })
                        .into_any_element()
                }
            }
            "basic/slider" | "forms/Slider" => {
                let min = prop_f64(node, "min").unwrap_or(0.0);
                let raw_max = prop_f64(node, "max").unwrap_or(100.0);
                let max = if raw_max > min { raw_max } else { min + 100.0 };
                let step = prop_f64(node, "step").filter(|s| *s > 0.0).unwrap_or(1.0);
                let current = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_f64)
                    .or_else(|| prop_f64(node, "value"))
                    .unwrap_or(min)
                    .clamp(min, max);
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let slider = Slider::new(eid, current)
                    .range(min, max)
                    .step(step)
                    .disabled(disabled || readonly)
                    .on_change(move |next, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(next), cx);
                        });
                    });
                if node.node_type == "forms/VerticalSlider" || prop_bool(node, "vertical") {
                    div()
                        .w(px(36.))
                        .h(px(160.))
                        .child(slider.vertical())
                        .into_any_element()
                } else {
                    slider.into_any_element()
                }
            }
            "basic/progress" | "motion/ProgressBar" | "data/Meter" => {
                let max = prop_f64(node, "max").filter(|m| *m > 0.0).unwrap_or(100.0);
                let val = prop_f64(node, "value").unwrap_or(0.5);
                let ratio = ((if val <= 1.0 && max == 100.0 && prop_f64(node, "max").is_none() {
                    val
                } else {
                    val / max
                }) as f32)
                    .clamp(0.0, 1.0);
                if node.node_type == "data/Meter" {
                    Meter::new(eid, non_empty_or(&best_label(node), "Meter"), ratio)
                        .into_any_element()
                } else {
                    ProgressBar::new(eid, ratio).into_any_element()
                }
            }
            "basic/breadcrumb" | "navigation/Breadcrumb" => {
                let items = extract_choices(node);
                let crumbs: Vec<Crumb> = if items.is_empty() {
                    vec![Crumb::new("home", "Home")]
                } else {
                    items
                        .into_iter()
                        .map(|c| Crumb::new(c.value, c.label))
                        .collect()
                };
                let v = view.clone();
                let ntype = node.node_type.clone();
                let nid = node.id.clone();
                Breadcrumb::new(eid, crumbs)
                    .on_select(move |_, picked, _, cx| {
                        let val = picked.to_string();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "change", Value::String(val), cx);
                        });
                    })
                    .into_any_element()
            }
            "basic/accordion" | "layout/Accordion" | "layout/Collapsible" => {
                let mut acc = Accordion::new(eid).first_open();
                let items = extract_item_objects(node);
                if items.is_empty() {
                    acc = acc.item(
                        AccordionItem::new(non_empty_or(&best_title(node), "Section"))
                            .child(Paragraph::new(best_body(node).unwrap_or_default())),
                    );
                } else {
                    for item in items {
                        let title = item
                            .get("title")
                            .or_else(|| item.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or("Section");
                        let body = item
                            .get("text")
                            .or_else(|| item.get("content"))
                            .or_else(|| item.get("body"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        acc = acc.item(AccordionItem::new(title).child(Paragraph::new(body)));
                    }
                }
                acc.into_any_element()
            }
            "basic/data-table" | "basic/table" | "tables/DataTable" | "tables/Table" => {
                render_data_table(
                    node,
                    &eid,
                    &state_key,
                    self.control_is_disabled(node, &state_key),
                    window,
                    cx,
                    view,
                )
            }
            "basic/datalist" | "basic/description-list" | "basic/dl" | "data/DescriptionList" => {
                match description_list_source(node) {
                    DescriptionListSource::TopLevel(items) => div()
                        .id(eid)
                        .w_full()
                        .child(description_list(items, None))
                        .into_any_element(),
                    DescriptionListSource::Columns(columns) => h_stack()
                        .id(eid.clone())
                        .flex_wrap()
                        .items_start()
                        .gap_4()
                        .children(columns.into_iter().enumerate().map(|(index, column)| {
                            div()
                                .id(index)
                                .flex_1()
                                .min_w(px(180.0))
                                .child(description_list(column.items, column.layout.as_deref()))
                        }))
                        .into_any_element(),
                }
            }
            "data/PropertyGrid" => {
                let mut grid = PropertyGrid::new(eid.clone()).disabled(disabled);
                for (group_ix, group) in node
                    .props
                    .get("groups")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_object)
                    .enumerate()
                {
                    let mut rendered = PropertyGroup::new(
                        group
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Properties"),
                    );
                    if group.get("collapsed").and_then(Value::as_bool) == Some(true) {
                        rendered = rendered.folded();
                    }
                    for (field_ix, field) in group
                        .get("fields")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                        .enumerate()
                    {
                        let label = field
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Value");
                        let value = field
                            .get("value")
                            .map(|value| {
                                value
                                    .as_str()
                                    .map(ToOwned::to_owned)
                                    .unwrap_or_else(|| value.to_string())
                            })
                            .unwrap_or_default();
                        let key = format!("{}:group-{group_ix}-field-{field_ix}", node.id);
                        let name = field
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        let field_disabled = disabled
                            || field.get("disabled").and_then(Value::as_bool) == Some(true);
                        let root_id = node.id.clone();
                        let editor = if field.get("switch").and_then(Value::as_bool) == Some(true) {
                            let v = view.clone();
                            let ntype = node.node_type.clone();
                            let key2 = key.clone();
                            let name2 = name.clone();
                            let root = root_id.clone();
                            Checkbox::new(SharedString::from(format!("{eid}-pg-{group_ix}-{field_ix}")), self.values.get(&key).and_then(Value::as_bool).unwrap_or_else(|| field.get("checked").and_then(Value::as_bool).unwrap_or(false)))
                                .label(label).disabled(field_disabled)
                                .on_change(move |next, _, cx| { let _=v.update(cx, |this,cx| { this.values.insert(key2.clone(), Value::Bool(next)); this.trigger_event(&root,&ntype,"ely:change",json!({"name":name2,"value":"on","checked":next,"type":"checkbox"}),cx); }); }).into_any_element()
                        } else if let Some(options) = field.get("options").and_then(Value::as_array)
                        {
                            let choices: Vec<Choice> = options
                                .iter()
                                .filter_map(Value::as_object)
                                .map(|o| {
                                    Choice::new(
                                        o.get("value").and_then(Value::as_str).unwrap_or(""),
                                        o.get("label").and_then(Value::as_str).unwrap_or(""),
                                    )
                                })
                                .collect();
                            let selected = self
                                .values
                                .get(&key)
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                                .or_else(|| {
                                    options
                                        .iter()
                                        .filter_map(Value::as_object)
                                        .find(|o| {
                                            o.get("selected").and_then(Value::as_bool) == Some(true)
                                        })
                                        .and_then(|o| o.get("value"))
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                })
                                .unwrap_or_default();
                            let v = view.clone();
                            let ntype = node.node_type.clone();
                            let key2 = key.clone();
                            let name2 = name.clone();
                            let root = root_id.clone();
                            Select::new(
                                SharedString::from(format!("{eid}-pg-{group_ix}-{field_ix}")),
                                choices,
                            )
                            .label(label)
                            .selected(selected)
                            .disabled(field_disabled)
                            .on_change(move |next, _, cx| {
                                let value = next.to_string();
                                let _ = v.update(cx, |this, cx| {
                                    this.values
                                        .insert(key2.clone(), Value::String(value.clone()));
                                    this.trigger_event(
                                        &root,
                                        &ntype,
                                        "ely:change",
                                        json!({"name":name2,"value":value,"type":"select-one"}),
                                        cx,
                                    );
                                });
                            })
                            .into_any_element()
                        } else if field.get("type").and_then(Value::as_str) == Some("number") {
                            let min = field.get("min").and_then(value_to_f64);
                            let max = field.get("max").and_then(value_to_f64);
                            let step = field
                                .get("step")
                                .and_then(value_to_f64)
                                .filter(|step| *step > 0.0);
                            let current = self
                                .values
                                .get(&key)
                                .and_then(value_to_f64)
                                .or_else(|| field.get("value").and_then(value_to_f64))
                                .unwrap_or_default();
                            let v = view.clone();
                            let ntype = node.node_type.clone();
                            let key2 = key.clone();
                            let name2 = name.clone();
                            let root = root_id.clone();
                            let mut input = NumberInput::new(
                                SharedString::from(format!("{eid}-pg-{group_ix}-{field_ix}")),
                                current,
                            )
                            .label(label)
                            .disabled(field_disabled);
                            if let Some(step) = step {
                                input = input.step(step);
                            }
                            if let (Some(min), Some(max)) = (min, max) {
                                if min <= max {
                                    input = input.range(min, max);
                                }
                            }
                            input.on_change(move |next,_,cx| { let value=next.to_string(); let _=v.update(cx,|this,cx| { this.values.insert(key2.clone(), Value::String(value.clone())); this.trigger_event(&root,&ntype,"ely:change",json!({"name":name2,"value":value,"checked":false,"type":"number"}),cx); }); }).into_any_element()
                        } else {
                            let v = view.clone();
                            let ntype = node.node_type.clone();
                            let key2 = key.clone();
                            let name2 = name.clone();
                            let root = root_id.clone();
                            PropertyGrid::text_input(
                                SharedString::from(format!("{eid}-pg-{group_ix}-{field_ix}")),
                                value,
                                label,
                                field_disabled,
                                move |next, cx| {
                                    let _=v.update(cx,|this,cx| { this.values.insert(key2.clone(), Value::String(next.clone())); this.trigger_event(&root,&ntype,"ely:change",json!({"name":name2,"value":next,"checked":false,"type":"text"}),cx); });
                                },
                                window,
                                cx,
                            )
                        };
                        rendered = rendered.row(
                            label,
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-property-{id}-{group_ix}-{field_ix}")
                                })
                                .child(editor),
                        );
                    }
                    grid = grid.group(rendered);
                }
                grid.into_any_element()
            }
            "basic/timeline" | "data/Timeline" | "data/TimelineItem" | "data/ActivityFeed" => {
                let mut tl = Timeline::new();
                let timeline_items: Vec<_> = node
                    .props
                    .get("timelines")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_object)
                    .flat_map(|timeline| {
                        timeline
                            .get("items")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                    })
                    .filter_map(Value::as_object)
                    .cloned()
                    .collect();
                for item in if timeline_items.is_empty() {
                    extract_item_objects(node)
                } else {
                    timeline_items
                } {
                    let title = item
                        .get("title")
                        .or_else(|| item.get("label"))
                        .and_then(Value::as_str)
                        .unwrap_or("Event");
                    let mut ti = TimelineItem::new(Label::new(title));
                    if let Some(time) = item
                        .get("time")
                        .or_else(|| item.get("date"))
                        .and_then(Value::as_str)
                    {
                        ti = ti.time(Caption::new(time));
                    }
                    if let Some(text) = item
                        .get("text")
                        .or_else(|| item.get("content"))
                        .or_else(|| item.get("description"))
                        .or_else(|| item.get("detail"))
                        .and_then(Value::as_str)
                    {
                        ti = ti.child(Caption::new(text));
                    }
                    ti = ti.tone(data_tone(item.get("tone").and_then(Value::as_str)));
                    tl = tl.item(ti);
                }
                div()
                    .id(eid)
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-timeline-{id}")
                    })
                    .w_full()
                    .child(tl)
                    .into_any_element()
            }
            "basic/code-block"
            | "typography/Code"
            | "typography/SelectableText"
            | "typography/CopyableText" => {
                let text = best_body(node)
                    .or_else(|| prop_str(node, "code"))
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_default();
                if node.node_type == "typography/SelectableText" {
                    SelectableText::new(eid, text).into_any_element()
                } else if node.node_type == "typography/CopyableText" {
                    h_stack()
                        .gap_2()
                        .child(SelectableText::new(eid.clone(), text.clone()))
                        .child(
                            CopyButton::new(SharedString::from(format!("{eid}-copy")), text)
                                .disabled(disabled),
                        )
                        .into_any_element()
                } else {
                    Code::new(text).into_any_element()
                }
            }
            "basic/kbd" | "typography/Kbd" => render_kbd(node),
            "basic/kbd-group" | "typography/KbdCombo" => render_kbd_combo(node),
            "basic/tag-input" | "forms/TagInput" => {
                let tags = self
                    .values
                    .get(&state_key)
                    .or_else(|| node.props.get("value"))
                    .map(|value| match value {
                        Value::Array(values) => values
                            .iter()
                            .filter_map(Value::as_str)
                            .map(ToOwned::to_owned)
                            .collect(),
                        Value::String(value) => value
                            .split(',')
                            .map(str::trim)
                            .filter(|value| !value.is_empty())
                            .map(ToOwned::to_owned)
                            .collect(),
                        _ => Vec::new(),
                    })
                    .unwrap_or_default();
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let caller_label = prop_str(node, "label").unwrap_or_default();
                let visible_label = if caller_label.trim().is_empty() {
                    "Tags".to_owned()
                } else {
                    caller_label.clone()
                };
                let tag_input = TagInput::new(eid.clone(), tags)
                    .label(caller_label)
                    .placeholder(
                        prop_str(node, "placeholder").unwrap_or_else(|| "Add a tag".into()),
                    )
                    .disabled(disabled || readonly)
                    .on_change(move |next, _, cx| {
                        let vals: Vec<Value> =
                            next.iter().map(|s| Value::String(s.to_string())).collect();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::Array(vals), cx);
                        });
                    });
                FormField::new(SharedString::from(format!("{eid}-field")), visible_label)
                    .child(tag_input)
                    .into_any_element()
            }
            "basic/key-value-input" | "forms/KeyValueInput" => {
                let pairs = extract_item_objects(node)
                    .into_iter()
                    .map(|m| {
                        let k = m
                            .get("key")
                            .or_else(|| m.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        let v = m
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        (k, v)
                    })
                    .collect::<Vec<_>>();
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                KeyValueInput::new(eid, pairs)
                    .disabled(disabled)
                    .on_change(move |next, _, cx| {
                        let vals: Vec<Value> = next
                            .into_iter()
                            .map(|(k, val)| json!({"key": k, "value": val}))
                            .collect();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::Array(vals), cx);
                        });
                    })
                    .into_any_element()
            }
            "basic/calendar" | "forms/Calendar" => {
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let mut cal = Calendar::new(eid).disabled(disabled || readonly);
                if let Some(d) = self.current_date(&state_key, node) {
                    cal = cal.selected(d);
                }
                if let Some(d) = prop_str(node, "min").and_then(|s| s.trim().parse::<Date>().ok()) {
                    cal = cal.min(d);
                }
                if let Some(d) = prop_str(node, "max").and_then(|s| s.trim().parse::<Date>().ok()) {
                    cal = cal.max(d);
                }
                cal.on_pick(move |date, _, cx| {
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&sk, &ntype, "change", json!(date.to_string()), cx);
                    });
                })
                .into_any_element()
            }
            "basic/date-picker" | "forms/DatePicker" => {
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let mut dp = DatePicker::new(eid, self.current_date(&state_key, node))
                    .disabled(disabled || readonly);
                let min_d = prop_str(node, "min").and_then(|s| s.trim().parse::<Date>().ok());
                let max_d = prop_str(node, "max").and_then(|s| s.trim().parse::<Date>().ok());
                if min_d.is_some() || max_d.is_some() {
                    dp = dp.range(min_d, max_d);
                }
                dp.on_change(move |date, _, cx| {
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&sk, &ntype, "change", json!(date.to_string()), cx);
                    });
                })
                .into_any_element()
            }
            _ => return None,
        };
        Some(el)
    }
}
