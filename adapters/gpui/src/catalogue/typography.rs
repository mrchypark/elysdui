use super::*;

impl CatalogueView {
    pub(super) fn render_typography(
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
            "typography/Heading"
                | "typography/Title"
                | "typography/Subtitle"
                | "typography/Label"
                | "typography/Caption"
                | "typography/Overline"
                | "typography/Paragraph"
                | "typography/Blockquote"
                | "typography/ExternalLink"
                | "typography/Link"
                | "typography/Latex"
                | "typography/AnimatedNumber"
                | "typography/Highlight"
                | "typography/Emoji"
                | "misc/Clock"
                | "misc/Stopwatch"
                | "misc/Calculator"
                | "misc/Poll"
        ) {
            return None;
        }
        let eid = eid.clone();
        let state_key = state_key.to_owned();
        let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");
        let readonly = prop_bool(node, "readonly");

        let el: AnyElement = match kind {
            "typography/Heading" => {
                let headings = typography_headings(node);
                if headings.is_empty() {
                    Heading::new(
                        typography_heading_level(node.props.get("level")),
                        non_empty_or(&typography_text(node), "Heading"),
                    )
                    .into_any_element()
                } else {
                    v_stack()
                        .children(
                            headings
                                .into_iter()
                                .map(|(level, text)| Heading::new(level, text)),
                        )
                        .into_any_element()
                }
            }
            "typography/Title" => v_stack()
                .gap_1()
                .child(Title::new(non_empty_or(
                    &prop_str(node, "value").unwrap_or_default(),
                    "Title",
                )))
                .children(
                    prop_str(node, "text")
                        .filter(|text| !text.is_empty())
                        .map(Subtitle::new),
                )
                .into_any_element(),
            "typography/Subtitle" => {
                Subtitle::new(non_empty_or(&typography_text(node), "Subtitle")).into_any_element()
            }
            "typography/Label" => {
                if let Some(labels) = node.props.get("labels").and_then(Value::as_array) {
                    v_stack()
                        .gap_1()
                        .children(labels.iter().filter_map(Value::as_str).enumerate().map(
                            |(index, label)| {
                                div()
                                    .debug_selector({
                                        let selector =
                                            format!("typography-label-{}-{index}-{label}", node.id);
                                        move || selector
                                    })
                                    .child(Label::new(label))
                            },
                        ))
                        .into_any_element()
                } else {
                    return Some(self.render_text_input_node(
                        node, &eid, &state_key, disabled, readonly, cx, view,
                    ));
                }
            }
            "typography/Caption" => Caption::new(typography_text(node)).into_any_element(),
            "typography/Overline" => {
                Overline::new(non_empty_or(&typography_label(node), "SECTION")).into_any_element()
            }
            "typography/Paragraph" => Paragraph::new(typography_text(node)).into_any_element(),
            "typography/Blockquote" => Blockquote::new()
                .child(Paragraph::new(typography_text(node)))
                .into_any_element(),
            "typography/ExternalLink" | "typography/Link" => {
                let label = non_empty_or(&best_label(node), "Open");
                let before = prop_str(node, "before").filter(|text| !text.is_empty());
                let after = prop_str(node, "after").filter(|text| !text.is_empty());
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                let target = prop_str(node, "href").unwrap_or_else(|| label.clone());
                let link = Link::new(eid, label, move |_, _, cx| {
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&nid, &ntype, "click", json!(target), cx);
                    });
                })
                .disabled(disabled)
                .debug_selector({
                    let selector = format!("typography-link-{}", node.id);
                    move || selector
                });
                let before = before.map(|text| {
                    let selector = format!("typography-link-before-{}", node.id);
                    div()
                        .debug_selector(move || selector.clone())
                        .flex_none()
                        .max_w_full()
                        .child(Paragraph::new(text))
                });
                let after = after.map(|text| {
                    let selector = format!("typography-link-after-{}", node.id);
                    div()
                        .debug_selector(move || selector.clone())
                        .flex_none()
                        .max_w_full()
                        .child(Paragraph::new(text))
                });
                let link_selector = format!("typography-link-fragment-{}", node.id);
                h_stack()
                    .flex_wrap()
                    .gap_1()
                    .items_center()
                    .children(before)
                    .child(
                        div()
                            .debug_selector(move || link_selector.clone())
                            .flex_none()
                            .max_w_full()
                            .child(link),
                    )
                    .children(after)
                    .into_any_element()
            }
            "typography/Latex" => {
                if let Some(latexes) = node.props.get("latexes").and_then(Value::as_array) {
                    let mut stack = v_stack().gap_2();
                    for (index, latex) in latexes.iter().enumerate() {
                        let value = latex
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        let label = latex
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        stack = stack.child(
                            div()
                                .debug_selector({
                                    let selector =
                                        format!("typography-latex-{}-{index}-{label}", node.id);
                                    move || selector
                                })
                                .child(render_latex(value))
                                .child(Caption::new(label)),
                        );
                    }
                    if let Some(source) =
                        prop_str(node, "latexSource").filter(|source| !source.is_empty())
                    {
                        stack = stack.child(Code::new(source));
                    }
                    stack.into_any_element()
                } else {
                    render_latex(
                        &best_body(node)
                            .or_else(|| prop_str(node, "value"))
                            .unwrap_or_else(|| "x^2".into()),
                    )
                }
            }
            "typography/AnimatedNumber" => {
                if let Some(numbers) = node.props.get("animatedNumbers").and_then(Value::as_array) {
                    let mut stack = ely_gpui_component::layout::v_stack().gap_2();
                    for (index, number) in numbers.iter().enumerate() {
                        let value = number.get("value").and_then(value_to_f64).unwrap_or(0.0);
                        let decimals = number
                            .get("decimals")
                            .and_then(value_to_f64)
                            .unwrap_or(0.0)
                            .clamp(0.0, 12.0) as usize;
                        let count_up = number.get("mode").and_then(Value::as_str) == Some("count");
                        let from = number.get("from").and_then(value_to_f64);
                        let duration =
                            number.get("duration").and_then(value_to_f64).map(|millis| {
                                Duration::from_millis(millis.clamp(0.0, 10_000.0) as u64)
                            });
                        let values = number.get("values").and_then(Value::as_str).map(|raw| {
                            raw.split(',')
                                .filter_map(|value| value.trim().parse::<f64>().ok())
                                .collect::<Vec<_>>()
                        });
                        let label = number
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        stack = stack.child(
                            div()
                                .debug_selector({
                                    let selector =
                                        format!("typography-animated-{}-{index}-{label}", node.id);
                                    move || selector
                                })
                                .flex()
                                .gap_2()
                                .child({
                                    let mut animated = AnimatedNumber::new(
                                        gpui::ElementId::from(format!("{eid}-animated-{index}")),
                                        value,
                                    )
                                    .decimals(decimals);
                                    if count_up {
                                        animated = animated.count_up();
                                    }
                                    if let Some(from) = from {
                                        animated = animated.from(from);
                                    }
                                    if let Some(duration) = duration {
                                        animated = animated.duration(duration);
                                    }
                                    if let Some(values) = values {
                                        animated = animated.values(values);
                                    }
                                    animated
                                })
                                .child(Label::new(label)),
                        );
                    }
                    stack.into_any_element()
                } else {
                    let value = prop_f64(node, "value").unwrap_or(0.0);
                    let mut animated = AnimatedNumber::new(eid, value).decimals(
                        prop_f64(node, "decimals").unwrap_or(0.0).clamp(0.0, 12.0) as usize,
                    );
                    if prop_str(node, "mode").as_deref() == Some("count") {
                        animated = animated.count_up();
                    }
                    if let Some(from) = prop_f64(node, "from") {
                        animated = animated.from(from);
                    }
                    if let Some(duration) = prop_f64(node, "duration") {
                        animated = animated
                            .duration(Duration::from_millis(duration.clamp(0.0, 10_000.0) as u64));
                    }
                    if let Some(values) = prop_str(node, "values") {
                        animated = animated.values(
                            values
                                .split(',')
                                .filter_map(|value| value.trim().parse::<f64>().ok()),
                        );
                    }
                    animated.into_any_element()
                }
            }
            "typography/Highlight" => {
                let query = prop_str(node, "query").unwrap_or_default();
                if let Some(text) = best_body(node) {
                    Highlight::matching(text, &query).into_any_element()
                } else {
                    let value = prop_str(node, "value").unwrap_or_default();
                    let marked = if query.is_empty() {
                        Highlight::new(value.clone(), vec![0..value.len()])
                    } else {
                        Highlight::matching(value, &query)
                    };
                    h_stack()
                        .gap_1()
                        .items_center()
                        .child(Label::new(best_label(node)))
                        .child(marked)
                        .into_any_element()
                }
            }
            "typography/Emoji" => {
                if let Some(emojis) = node.props.get("emojis").and_then(Value::as_array) {
                    v_stack()
                        .gap_2()
                        .children(emojis.iter().enumerate().map(|(index, emoji)| {
                            let value = emoji
                                .get("value")
                                .and_then(Value::as_str)
                                .unwrap_or_default();
                            let text = emoji
                                .get("text")
                                .and_then(Value::as_str)
                                .unwrap_or_default();
                            let alt = emoji.get("alt").and_then(Value::as_str).unwrap_or(text);
                            let size = emoji_size(emoji.get("size").and_then(Value::as_str));
                            div()
                                .id(gpui::ElementId::from(format!("{eid}-emoji-{index}")))
                                .aria_label(alt)
                                .debug_selector({
                                    let selector =
                                        format!("typography-emoji-{}-{index}-{text}", node.id);
                                    move || selector
                                })
                                .flex()
                                .gap_2()
                                .items_center()
                                .child(Emoji::new(value).size(size))
                                .child(Caption::new(text))
                        }))
                        .into_any_element()
                } else {
                    let text = prop_str(node, "text").unwrap_or_default();
                    let alt = prop_str(node, "alt").unwrap_or_else(|| text.clone());
                    h_stack()
                        .id(gpui::ElementId::from(format!("{eid}-emoji")))
                        .aria_label(alt)
                        .gap_2()
                        .items_center()
                        .child(
                            Emoji::new(prop_str(node, "value").unwrap_or_else(|| "✨".into()))
                                .size(emoji_size(prop_str(node, "size").as_deref())),
                        )
                        .children(
                            prop_str(node, "text")
                                .filter(|text| !text.is_empty())
                                .map(Caption::new),
                        )
                        .into_any_element()
                }
            }
            "misc/Clock" => Clock::new(eid).into_any_element(),
            "misc/Stopwatch" => Stopwatch::new(eid).disabled(disabled).into_any_element(),
            "misc/Calculator" => Calculator::new(eid).disabled(disabled).into_any_element(),
            "misc/Poll" => {
                let q = non_empty_or(&best_title(node), "Poll");
                let opts: Vec<String> = extract_choices(node)
                    .into_iter()
                    .map(|c| c.label.to_string())
                    .collect();
                let opts = if opts.is_empty() {
                    vec!["Yes".into(), "No".into()]
                } else {
                    opts
                };
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                Poll::new(eid, q, opts, move |idx, _, cx| {
                    if disabled {
                        return;
                    }
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&sk, &ntype, "change", json!(idx), cx);
                    });
                })
                .disabled(disabled)
                .into_any_element()
            }
            _ => return None,
        };
        Some(el)
    }
}
