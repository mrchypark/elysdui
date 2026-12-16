use super::*;

impl CatalogueView {
    pub(super) fn render_navigation(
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
            "forms/EyeDropper"
                | "forms/ColorSwatch"
                | "forms/InlineForm"
                | "forms/UnitInput"
                | "forms/PathInput"
                | "lists/TreeSelect"
                | "lists/SelectableList"
                | "lists/List"
                | "lists/DirectoryListing"
                | "lists/GroupedList"
                | "lists/Outline"
                | "navigation/BackForwardNavigation"
                | "navigation/LoadMore"
                | "motion/LoadMore"
                | "project/PriorityIndicator"
                | "shell/StatusBar"
                | "shell/TitleBar"
                | "shell/TabBar"
                | "terminal/AnsiText"
        ) {
            return None;
        }
        let eid = eid.clone();
        let state_key = state_key.to_owned();
        let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");
        let readonly = prop_bool(node, "readonly");

        let el: AnyElement = match kind {
            "forms/EyeDropper" => {
                color_sampling::render(self, node, &eid, &state_key, window, cx, view)
            }
            "forms/ColorSwatch" => {
                let raw_sel = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_default();
                let choices = extract_choices(node);
                if choices.is_empty() {
                    let swatches = node.props.get("swatches").and_then(Value::as_array)
                        .filter(|items| !items.is_empty()).cloned()
                        .unwrap_or_else(|| vec![json!({"value":raw_sel,"label":prop_str(node,"label").unwrap_or_default(),"selected":prop_bool(node,"selected")})]);
                    let mut row = h_stack().gap_2().flex_wrap();
                    for (index, item) in swatches.iter().enumerate() {
                        let value = item
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        let label = item
                            .get("label")
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty())
                            .unwrap_or(value);
                        let selected = item
                            .get("selected")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        row = row.child(
                            div()
                                .id(SharedString::from(format!("{eid}-static-{index}")))
                                .role(gpui::Role::Image)
                                .aria_label(label.to_owned())
                                .aria_description(if selected { "Selected color" } else { "Color" })
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-static-swatch-{id}-{index}")
                                })
                                .size(px(32.))
                                .rounded_full()
                                .bg(parse_color_hsla(value, Hsla::default()))
                                .when(selected, |cell| {
                                    cell.border_2().border_color(cx.theme().colors.fg)
                                }),
                        );
                    }
                    return Some(
                        v_stack()
                            .gap_2()
                            .child(row)
                            .when_some(prop_str(node, "caption"), |host, caption| {
                                host.child(Caption::new(caption))
                            })
                            .into_any_element(),
                    );
                }
                let mut row = h_stack().gap_2().flex_wrap();
                for (ix, ch) in choices.into_iter().enumerate() {
                    let val = ch.value.to_string();
                    let selected = raw_sel.eq_ignore_ascii_case(&val);
                    let color = parse_color_hsla(&val, Hsla::default());
                    let swatch_disabled = disabled;
                    let v = view.clone();
                    let sk = state_key.clone();
                    let ntype = node.node_type.clone();
                    row = row.child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-color-swatch-{id}-{ix}")
                            })
                            .child(
                                ColorSwatch::new(
                                    SharedString::from(format!("{eid}-sw-{ix}")),
                                    color,
                                )
                                .selected(selected)
                                .disabled(swatch_disabled)
                                .tooltip(ch.label)
                                .on_click(move |_, cx| {
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                                    });
                                }),
                            ),
                    );
                }
                v_stack()
                    .gap_2()
                    .child(row)
                    .when_some(prop_str(node, "caption"), |host, caption| {
                        host.child(Caption::new(caption))
                    })
                    .into_any_element()
            }
            "forms/InlineForm" => {
                let mut form = InlineForm::new();
                let fields = node
                    .props
                    .get("fields")
                    .or_else(|| {
                        node.props
                            .get("items")
                            .filter(|_| node.node_type == "forms/InlineForm")
                    })
                    .and_then(Value::as_array);
                for (index, field) in fields.into_iter().flatten().enumerate() {
                    let field_key = format!("{}:field-{index}", node.id);
                    let label = field
                        .get("label")
                        .and_then(Value::as_str)
                        .or_else(|| field.get("name").and_then(Value::as_str))
                        .unwrap_or("Field");
                    let field_disabled = disabled
                        || readonly
                        || field.get("disabled").and_then(Value::as_bool) == Some(true)
                        || field.get("readonly").and_then(Value::as_bool) == Some(true);
                    let mut control =
                        FormField::new(SharedString::from(format!("{eid}-field-{index}")), label);
                    if field.get("required").and_then(Value::as_bool) == Some(true) {
                        control = control.required();
                    }
                    if let Some(description) = field
                        .get("description")
                        .or_else(|| field.get("hint"))
                        .and_then(Value::as_str)
                    {
                        control = control.description(description);
                    }
                    if let Some(error) = field.get("error").and_then(Value::as_str) {
                        control = control.error(error);
                    }
                    if let Some(input_entity) = self.inputs.get(&field_key) {
                        control = control.child(
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("inline-form-{id}-input-{index}")
                                })
                                .child(Input::new(input_entity)),
                        );
                    } else if field_disabled {
                        control = control.child(Caption::new(
                            self.values
                                .get(&field_key)
                                .and_then(Value::as_str)
                                .unwrap_or_default(),
                        ));
                    }
                    form = form.child(
                        div()
                            .debug_selector({
                                let selector = format!("inline-form-{}-field-{index}", node.id);
                                move || selector
                            })
                            .child(control),
                    );
                }
                let label = prop_str(node, "actionLabel").unwrap_or_else(|| "Apply".into());
                let v = view.clone();
                let nid = node.id.clone();
                form.child(
                    Button::new(eid, label)
                        .primary()
                        .disabled(disabled || readonly)
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| this.submit(&nid, cx));
                        }),
                )
                .into_any_element()
            }
            "forms/UnitInput" => {
                return crate::catalogue_ext::remaining_aliases::render(
                    "forms/CurrencyInput",
                    node,
                    &eid,
                    &state_key,
                    self,
                    window,
                    cx,
                    view,
                );
            }
            "forms/PathInput" => {
                if let Some(input_entity) = self.inputs.get(&state_key) {
                    div()
                        .w_full()
                        .min_w_0()
                        .max_w_full()
                        .child(PathInput::new(eid, input_entity).disabled(disabled))
                        .into_any_element()
                } else {
                    Label::new(prop_str(node, "value").unwrap_or_else(|| "/".into()))
                        .into_any_element()
                }
            }
            "lists/TreeSelect" => {
                let nodes = parse_tree_nodes(
                    node.props
                        .get("items")
                        .and_then(Value::as_array)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                );
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                TreeSelect::new(eid, nodes)
                    .on_change(move |picked, _, cx| {
                        let val = picked.to_string();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                        });
                    })
                    .into_any_element()
            }
            "lists/SelectableList"
            | "lists/List"
            | "lists/DirectoryListing"
            | "lists/GroupedList"
            | "lists/Outline" => list_family::render(kind, node, eid, &state_key, self, view),
            "navigation/BackForwardNavigation" => {
                let choices = extract_choices(node);
                let safe = if choices.is_empty() {
                    vec![Choice::new("home", "Home"), Choice::new("next", "Detail")]
                } else {
                    choices
                };
                let seeded = extract_item_objects(node)
                    .iter()
                    .position(|o| o.get("selected").and_then(Value::as_bool) == Some(true))
                    .unwrap_or(0);
                let cur = self
                    .values
                    .get(&state_key)
                    .and_then(value_to_f64)
                    .map(|n| n as usize)
                    .unwrap_or(seeded)
                    .min(safe.len().saturating_sub(1));
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                BackForwardNavigation::new(eid, safe, cur)
                    .disabled(prop_disabled(node))
                    .on_go(move |ix, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(ix), cx);
                        });
                    })
                    .into_any_element()
            }
            "navigation/LoadMore" | "motion/LoadMore" => {
                return Some(crate::catalogue_ext::paging::more(
                    node, &eid, &state_key, self, window, cx, view,
                ));
            }
            "project/PriorityIndicator" => PriorityIndicator::new(eid, Priority::High)
                .labeled()
                .into_any_element(),
            "shell/StatusBar" => {
                let items = node.props.get("items").and_then(Value::as_array);
                let right_items = node.props.get("rightItems").and_then(Value::as_array);
                let action = prop_str(node, "action").filter(|action| !action.is_empty());
                let mut bar = StatusBar::new();
                if items.is_some() || right_items.is_some() || action.is_some() {
                    for (ix, item) in items.into_iter().flatten().enumerate() {
                        bar = bar.left(status_bar_item(
                            item,
                            &eid,
                            "left",
                            ix,
                            disabled,
                            &state_key,
                            &node.node_type,
                            view,
                        ));
                    }
                    for (ix, item) in right_items.into_iter().flatten().enumerate() {
                        bar = bar.right(status_bar_item(
                            item,
                            &eid,
                            "right",
                            ix,
                            disabled,
                            &state_key,
                            &node.node_type,
                            view,
                        ));
                    }
                    if let Some(action) = action {
                        let label = prop_str(node, "actionLabel")
                            .filter(|label| !label.is_empty())
                            .unwrap_or_else(|| "Request host action".into());
                        let mut button = StatusBarItem::new(gpui::ElementId::from(SharedString::from(
                            format!("{eid}-status-action"),
                        )))
                        .label(label);
                        if !disabled {
                            let v = view.clone();
                            let sk = state_key.clone();
                            let nt = node.node_type.clone();
                            button = button.on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(
                                        &sk,
                                        &nt,
                                        "ely:action",
                                        json!({"action": action.clone(), "value": ""}),
                                        cx,
                                    );
                                });
                            });
                        }
                        bar = bar.right(button);
                    }
                } else {
                    bar = bar.left(
                        StatusBarItem::new(eid)
                            .label(prop_str(node, "status").unwrap_or_else(|| "Ready".into())),
                    );
                }
                bar.into_any_element()
            }
            "shell/TitleBar" => TitleBar::new(eid)
                .title(non_empty_or(&best_title(node), "Window"))
                .into_any_element(),
            "shell/TabBar" => {
                let disabled = prop_disabled(node);
                let mut bar = TabBar::new(eid);
                for ch in extract_choices(node) {
                    bar = bar.tab(WindowTab::new(ch.value, ch.label));
                }
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "selected"))
                    .or_else(|| {
                        extract_item_objects(node).iter().find_map(|item| {
                            (item.get("selected").and_then(Value::as_bool) == Some(true))
                                .then(|| {
                                    item.get("value")
                                        .or_else(|| item.get("id"))
                                        .or_else(|| item.get("label"))
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                })
                                .flatten()
                        })
                    });
                if let Some(sel) = selected {
                    bar = bar.selected(sel.to_owned());
                }
                bar = bar.disabled(disabled);
                let v1 = view.clone();
                let sk1 = state_key.clone();
                let nt1 = node.node_type.clone();
                let v2 = view.clone();
                let nid2 = node.id.clone();
                let nt2 = node.node_type.clone();
                bar.on_select(move |key, _, cx| {
                    let _ = v1.update(cx, |this, cx| {
                        this.trigger_event(&sk1, &nt1, "change", json!(key.to_string()), cx);
                    });
                })
                .on_close(move |key, _, cx| {
                    let _ = v2.update(cx, |this, cx| {
                        this.trigger_event(
                            &nid2,
                            &nt2,
                            "ely:action",
                            json!({"close": key.as_ref()}),
                            cx,
                        );
                    });
                })
                .into_any_element()
            }
            "terminal/AnsiText" => {
                let spans = node
                    .props
                    .get("ansiSpans")
                    .and_then(Value::as_array)
                    .filter(|spans| !spans.is_empty());
                let source = spans.map_or_else(
                    || {
                        prop_str(node, "output")
                            .or_else(|| best_body(node))
                            .or_else(|| prop_str(node, "value"))
                            .unwrap_or_default()
                    },
                    |spans| {
                        let mut source = String::new();
                        for span in spans {
                            let Some(text) = span.get("text").and_then(Value::as_str) else {
                                continue;
                            };
                            let tone = span
                                .get("tone")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .trim()
                                .to_ascii_lowercase();
                            let mut codes = match tone.as_str() {
                                "0" => "30".to_owned(),
                                "1" | "red" => "31".to_owned(),
                                "2" | "green" => "32".to_owned(),
                                "3" => "33".to_owned(),
                                "4" => "34".to_owned(),
                                "5" => "35".to_owned(),
                                "6" => "36".to_owned(),
                                "7" => "37".to_owned(),
                                "8" => "90".to_owned(),
                                "9" => "91".to_owned(),
                                "10" => "92".to_owned(),
                                "11" => "93".to_owned(),
                                "12" => "94".to_owned(),
                                "13" => "95".to_owned(),
                                "14" => "96".to_owned(),
                                "15" => "97".to_owned(),
                                "bold" => "1".to_owned(),
                                "dim" => "2".to_owned(),
                                "italic" => "3".to_owned(),
                                "underline" => "4".to_owned(),
                                "inverse" => "7".to_owned(),
                                "struck" => "9".to_owned(),
                                "pass" => "38;2;23;33;28;48;2;117;183;152".to_owned(),
                                "fail" => "38;2;255;255;255;48;2;204;119;113".to_owned(),
                                "skip" => "38;2;39;33;22;48;2;213;184;120".to_owned(),
                                _ => String::new(),
                            };
                            if let Some(color) = span.get("color").and_then(Value::as_str) {
                                if color.len() == 7
                                    && color.starts_with('#')
                                    && color[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
                                {
                                    if let (Ok(red), Ok(green), Ok(blue)) = (
                                        u8::from_str_radix(&color[1..3], 16),
                                        u8::from_str_radix(&color[3..5], 16),
                                        u8::from_str_radix(&color[5..7], 16),
                                    ) {
                                        codes = format!("38;2;{red};{green};{blue}");
                                    }
                                }
                            }
                            if !codes.is_empty() {
                                source.push_str("\x1b[");
                                source.push_str(&codes);
                                source.push('m');
                            }
                            source.push_str(text);
                            if !codes.is_empty() {
                                source.push_str("\x1b[0m");
                            }
                        }
                        source
                    },
                );
                div()
                    .id(eid.clone())
                    .role(gpui::Role::Group)
                    .aria_label("ANSI output")
                    .debug_selector(|| "terminal-ansi-text".into())
                    .child(AnsiText::new(source))
                    .into_any_element()
            }
            _ => return None,
        };
        Some(el)
    }
}

#[allow(clippy::too_many_arguments)]
fn status_bar_item(
    item: &Value,
    eid: &SharedString,
    side: &str,
    index: usize,
    root_disabled: bool,
    state_key: &str,
    node_type: &str,
    view: &gpui::WeakEntity<CatalogueView>,
) -> StatusBarItem {
    let object = item.as_object();
    let label = object
        .and_then(|item| item.get("label").or_else(|| item.get("value")))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let tooltip = object
        .and_then(|item| item.get("tooltip"))
        .and_then(Value::as_str)
        .filter(|tooltip| !tooltip.is_empty());
    let icon = object
        .and_then(|item| item.get("icon"))
        .and_then(Value::as_str)
        .and_then(status_icon);
    let action = object
        .and_then(|item| item.get("action"))
        .and_then(Value::as_str)
        .filter(|action| !action.is_empty())
        .map(ToOwned::to_owned);
    let value = object
        .and_then(|item| item.get("value"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let item_id = gpui::ElementId::from(SharedString::from(format!(
        "{eid}-status-{side}-{index}"
    )));
    let mut rendered = StatusBarItem::new(item_id);
    if !label.is_empty() {
        rendered = rendered.label(label.to_owned());
    }
    if let Some(tooltip) = tooltip {
        rendered = rendered.tooltip(tooltip.to_owned());
    }
    if let Some(icon) = icon {
        rendered = rendered.icon(icon);
    }
    if let Some(action) = action.filter(|_| !root_disabled) {
        let v = view.clone();
        let sk = state_key.to_owned();
        let nt = node_type.to_owned();
        rendered = rendered.on_click(move |_, _, cx| {
            let _ = v.update(cx, |this, cx| {
                this.trigger_event(
                    &sk,
                    &nt,
                    "ely:action",
                    json!({"action": action, "value": value.clone()}),
                    cx,
                );
            });
        });
    }
    rendered
}

fn status_icon(name: &str) -> Option<IconName> {
    let key = name.trim().to_ascii_lowercase();
    IconName::ALL
        .iter()
        .copied()
        .find(|icon| icon.name() == key)
}
