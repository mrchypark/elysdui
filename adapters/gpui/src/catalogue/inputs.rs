use super::*;

impl CatalogueView {
    pub(super) fn render_inputs(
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
            "input"
                | "forms/Input"
                | "basic/input"
                | "form"
                | "basic/form"
                | "region"
                | "basic/region"
                | "basic/stack"
                | "layout/Stack"
                | "layout/HStack"
                | "layout/VStack"
                | "basic/grid"
                | "layout/SimpleGrid"
                | "layout/Masonry"
                | "dashboard/DashboardGrid"
                | "basic/card"
                | "layout/Card"
                | "layout/Panel"
                | "layout/Section"
                | "layout/Fieldset"
                | "layout/Group"
                | "layout/Frame"
                | "layout/Well"
                | "basic/separator"
                | "primitives/Divider"
                | "basic/alert"
                | "basic/toast"
                | "feedback/Alert"
                | "feedback/Banner"
                | "feedback/Callout"
                | "feedback/InlineMessage"
                | "feedback/StatusMessage"
                | "feedback/Admonition"
                | "basic/empty-state"
                | "feedback/EmptyState"
                | "feedback/ErrorView"
                | "feedback/ResultView"
        ) {
            return None;
        }
        let eid = eid.clone();
        let state_key = state_key.to_owned();
        let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");
        let readonly = prop_bool(node, "readonly");

        let el: AnyElement = match kind {
            "input" | "forms/Input" | "basic/input"
                if prop_str(node, "type").as_deref() == Some("hidden") =>
            {
                div().into_any_element()
            }
            "input" | "forms/Input" | "basic/input"
                if prop_str(node, "type").as_deref() == Some("file") =>
            {
                let disabled = disabled || readonly;
                let multiple = prop_bool(node, "multiple");
                let accept = prop_str(node, "accept").unwrap_or_default();
                let v = view.clone();
                let key = state_key.clone();
                let ntype = node.node_type.clone();
                let picker_accept = accept.clone();
                let custom_picker = self.file_picker.clone();
                let capture = prop_str(node, "capture");
                let picker = Button::new(
                    SharedString::from(format!("{eid}-browse")),
                    non_empty_or(&best_label(node), "Choose files"),
                )
                .debug_selector(|| "file-input-browse".into())
                .disabled(disabled)
                .on_click(move |_, window, cx| {
                    if disabled {
                        return;
                    }
                    let selected = if let Some(picker) = &custom_picker {
                        picker(
                            FilePickerRequest {
                                accept: picker_accept.clone(),
                                capture: capture.clone(),
                                multiple,
                            },
                            cx,
                        )
                    } else if capture.is_some() {
                        gpui::Task::ready(Err("This host has no media capture picker.".into()))
                    } else {
                        let receiver = cx.prompt_for_paths(gpui::PathPromptOptions {
                            files: true,
                            directories: false,
                            multiple,
                            prompt: Some("Choose files".into()),
                        });
                        cx.foreground_executor().spawn(async move {
                            receiver
                                .await
                                .map_err(|e| e.to_string())?
                                .map_err(|e| e.to_string())
                        })
                    };
                    let v = v.clone();
                    let key = key.clone();
                    let ntype = ntype.clone();
                    let accept = picker_accept.clone();
                    window
                        .spawn(cx, async move |cx| {
                            let result = selected.await;
                            let _ = cx.update(|_, cx| {
                                let _ = v.update(cx, |this, cx| match result {
                                    Ok(Some(paths)) => {
                                        let enabled = this
                                            .screen
                                            .as_ref()
                                            .and_then(|screen| {
                                                runtime::find_node(&screen.root, &key)
                                            })
                                            .is_some_and(|node| {
                                                is_input_contract(node)
                                                    && prop_str(node, "type").as_deref()
                                                        == Some("file")
                                                    && !prop_bool(node, "disabled")
                                                    && !prop_bool(node, "readonly")
                                            });
                                        if enabled {
                                            this.select_files(
                                                &key, &ntype, paths, multiple, &accept, cx,
                                            );
                                        }
                                    }
                                    Ok(None) => {}
                                    Err(error) => {
                                        this.last_error = Some(error);
                                        cx.notify();
                                    }
                                });
                            });
                        })
                        .detach();
                });
                let v = view.clone();
                let key = state_key.clone();
                let ntype = node.node_type.clone();
                let mut zone = DropZone::new(eid)
                    .hint("Drop files here")
                    .disabled(disabled);
                if multiple {
                    zone = zone.multiple();
                }
                v_stack()
                    .w_full()
                    .gap_2()
                    .child(picker)
                    .child(zone.on_drop(move |paths, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.select_files(&key, &ntype, paths, multiple, &accept, cx)
                        });
                    }))
                    .into_any_element()
            }
            "input" | "forms/Input" | "basic/input"
                if prop_str(node, "type").as_deref() == Some("radio") =>
            {
                let v = view.clone();
                let key = state_key.clone();
                let ntype = node.node_type.clone();
                Radio::new(eid, self.current_bool(&state_key, node))
                    .label(non_empty_or(&best_label(node), "Choice"))
                    .disabled(disabled || readonly)
                    .on_select(move |_, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.uncheck_radio_peers(&key, cx);
                            this.trigger_event(&key, &ntype, "change", json!(true), cx);
                        });
                    })
                    .into_any_element()
            }
            "input" | "forms/Input" | "basic/input"
                if prop_str(node, "type").as_deref() == Some("checkbox") =>
            {
                let v = view.clone();
                let key = state_key.clone();
                let ntype = node.node_type.clone();
                Checkbox::new(eid, self.current_bool(&state_key, node))
                    .label(non_empty_or(&best_label(node), "Choice"))
                    .disabled(disabled || readonly)
                    .on_change(move |checked, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&key, &ntype, "change", json!(checked), cx);
                        });
                    })
                    .into_any_element()
            }
            "input" | "forms/Input" | "basic/input"
                if prop_str(node, "type").as_deref() == Some("date") =>
            {
                let v = view.clone();
                let key = state_key.clone();
                let ntype = node.node_type.clone();
                DatePicker::new(eid, self.current_date(&state_key, node))
                    .disabled(disabled || readonly)
                    .range(
                        prop_str(node, "min").and_then(|s| s.parse::<Date>().ok()),
                        prop_str(node, "max").and_then(|s| s.parse::<Date>().ok()),
                    )
                    .on_change(move |date, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&key, &ntype, "change", json!(date.to_string()), cx)
                        });
                    })
                    .into_any_element()
            }
            "form" | "basic/form" => {
                let mut form = Form::new(eid);
                let v = view.clone();
                let id = node.id.clone();
                form = form.on_submit(move |_, cx| {
                    let _ = v.update(cx, |this, cx| this.submit(&id, cx));
                });
                for child in &node.children {
                    form = form.child(self.render_node(child, prefix, window, cx, view));
                }
                form.into_any_element()
            }
            "region" | "basic/region" | "basic/stack" | "layout/Stack" | "layout/HStack"
            | "layout/VStack" => {
                let row = prop_bool(node, "horizontal")
                    || prop_str(node, "direction").as_deref() == Some("row")
                    || node.node_type == "layout/HStack";
                let gap = container_stack_gap(node);
                let mut stack = if row {
                    h_stack().gap(gap).flex_wrap()
                } else {
                    v_stack().gap(gap)
                };
                stack = match container_stack_align(node) {
                    Some("start") => stack.items_start(),
                    Some("center") => stack.items_center(),
                    Some("end") => stack.items_end(),
                    Some("stretch") => stack.items_stretch(),
                    _ => stack,
                };
                if node.children.is_empty() {
                    match node.node_type.as_str() {
                        "basic/stack" => {
                            if let Some(text) = first_prop_text(node, &["body", "content"]) {
                                stack = stack.child(Paragraph::new(text));
                            }
                        }
                        "layout/Stack" | "layout/HStack" | "layout/VStack" => {
                            if let Some(stacks) = node
                                .props
                                .get("stacks")
                                .and_then(Value::as_array)
                                .filter(|stacks| !stacks.is_empty())
                            {
                                let mut examples = h_stack().gap_4().flex_wrap();
                                for item in stacks {
                                    let variant = item
                                        .get("variant")
                                        .and_then(Value::as_str)
                                        .unwrap_or("VStack");
                                    let mut example = if variant == "HStack" {
                                        h_stack().gap_2().flex_wrap()
                                    } else {
                                        v_stack().gap_2()
                                    };
                                    for label in item
                                        .get("items")
                                        .and_then(Value::as_array)
                                        .into_iter()
                                        .flatten()
                                        .filter_map(Value::as_str)
                                    {
                                        example =
                                            example.child(render_prop_chip(label.to_owned(), cx));
                                    }
                                    let mut figure = v_stack().gap_1().child(example);
                                    if let Some(label) = item
                                        .get("label")
                                        .and_then(Value::as_str)
                                        .filter(|label| !label.trim().is_empty())
                                    {
                                        figure = figure.child(Caption::new(label.to_owned()));
                                    }
                                    examples = examples.child(figure);
                                }
                                stack = stack.child(examples);
                            } else {
                                let labels = prop_item_labels(node, &["items"]);
                                if !labels.is_empty() {
                                    stack = stack.child(render_prop_chips(labels, cx));
                                }
                            }
                        }
                        _ => {}
                    }
                } else {
                    for (idx, child) in node.children.iter().enumerate() {
                        stack = stack.child(self.render_node(
                            child,
                            &format!("{prefix}-c{idx}"),
                            window,
                            cx,
                            view,
                        ));
                    }
                }
                stack.into_any_element()
            }
            "basic/grid" | "layout/SimpleGrid" | "layout/Masonry" | "dashboard/DashboardGrid" => {
                let mut grid = SimpleGrid::new(eid, px(220.), px(12.));
                if node.children.is_empty() {
                    match node.node_type.as_str() {
                        "basic/grid" => {
                            if let Some(text) = first_prop_text(node, &["body", "content"]) {
                                grid = grid.child(Paragraph::new(text));
                            }
                        }
                        "layout/Masonry" => {
                            for label in prop_item_labels(node, &["masonryItems", "items"]) {
                                grid = grid.child(render_prop_chip(label, cx));
                            }
                        }
                        "layout/SimpleGrid" => {
                            for label in prop_item_labels(node, &["items"]) {
                                grid = grid.child(render_prop_chip(label, cx));
                            }
                        }
                        _ => {}
                    }
                } else {
                    for (idx, child) in node.children.iter().enumerate() {
                        grid = grid.child(self.render_node(
                            child,
                            &format!("{prefix}-g{idx}"),
                            window,
                            cx,
                            view,
                        ));
                    }
                }
                grid.into_any_element()
            }
            "basic/card" | "layout/Card" | "layout/Panel" | "layout/Section"
            | "layout/Fieldset" | "layout/Group" | "layout/Frame" | "layout/Well" => {
                let (title, description, body, captions) = container_card_content(node);
                let mut card = Card::new();
                if !title.is_empty() {
                    let mut header = CardHeader::new(title);
                    if let Some(desc) = description {
                        header = header.description(desc);
                    }
                    card = card.header(header);
                }
                if node.children.is_empty() {
                    let labels = prop_item_labels(node, &["items"]);
                    if !labels.is_empty() {
                        card = card.child(render_prop_chips(labels, cx));
                    } else if let Some(text) = body {
                        card = card.child(Paragraph::new(text));
                    }
                    for caption in captions {
                        card = card.child(Caption::new(caption));
                    }
                } else {
                    for (idx, child) in node.children.iter().enumerate() {
                        card = card.child(self.render_node(
                            child,
                            &format!("{prefix}-card{idx}"),
                            window,
                            cx,
                            view,
                        ));
                    }
                }
                card.into_any_element()
            }
            "basic/separator" | "primitives/Divider" => Divider::horizontal().into_any_element(),
            "basic/alert"
            | "basic/toast"
            | "feedback/Alert"
            | "feedback/Banner"
            | "feedback/Callout"
            | "feedback/InlineMessage"
            | "feedback/StatusMessage"
            | "feedback/Admonition" => {
                let title = best_title(node);
                let body = best_body(node).unwrap_or_default();
                let tone = prop_str(node, "variant")
                    .or_else(|| prop_str(node, "tone"))
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let severity = match tone.as_str() {
                    "error" | "destructive" | "danger" => Severity::Danger,
                    "warning" => Severity::Warning,
                    "success" | "approved" => Severity::Success,
                    _ if prop_bool(node, "urgent") => Severity::Warning,
                    _ => Severity::Info,
                };
                if node.node_type == "feedback/Banner" {
                    Banner::new(eid, severity, if body.is_empty() { title } else { body })
                        .into_any_element()
                } else if matches!(
                    node.node_type.as_str(),
                    "feedback/Callout" | "feedback/Admonition"
                ) {
                    Callout::new(severity)
                        .title(if title.is_empty() {
                            "Note".into()
                        } else {
                            title
                        })
                        .child(Paragraph::new(body))
                        .into_any_element()
                } else {
                    let mut alert = Alert::new(
                        eid,
                        severity,
                        if title.is_empty() {
                            "Notice".into()
                        } else {
                            title
                        },
                    );
                    if !body.is_empty() {
                        alert = alert.body(body);
                    }
                    alert.into_any_element()
                }
            }
            "basic/empty-state"
            | "feedback/EmptyState"
            | "feedback/ErrorView"
            | "feedback/ResultView" => {
                let title = non_empty_or(&best_title(node), "Empty");
                let mut es = EmptyState::new(eid, IconName::Inbox, title);
                let desc = prop_str(node, "description").filter(|s| !s.is_empty());
                let body = best_body(node).filter(|s| !s.is_empty());
                let combined = match (desc, body) {
                    (Some(d), Some(b)) if d != b => Some(format!("{d}\n{b}")),
                    (Some(d), _) => Some(d),
                    (None, b) => b,
                };
                if let Some(text) = combined {
                    es = es.body(text);
                }
                es.into_any_element()
            }
            _ => return None,
        };
        Some(el)
    }
}

fn nonempty_prop(node: &ScreenNode, key: &str) -> Option<String> {
    prop_str(node, key).filter(|value| !value.trim().is_empty())
}

fn container_stack_gap(node: &ScreenNode) -> gpui::Pixels {
    if node.node_type != "stack" {
        return px(8.);
    }
    match prop_str(node, "gap").as_deref() {
        Some("none") => px(0.),
        Some("xs") => px(4.),
        Some("sm") => px(8.),
        Some("md") => px(16.),
        Some("lg") => px(24.),
        _ => px(16.),
    }
}

fn container_stack_align(node: &ScreenNode) -> Option<&'static str> {
    let align = prop_str(node, "align");
    match (align.as_deref(), node.node_type.as_str()) {
        (Some("start"), _) => Some("start"),
        (Some("center"), _) => Some("center"),
        (Some("end"), _) => Some("end"),
        (Some("stretch"), _) => Some("stretch"),
        (None, "stack") => Some("stretch"),
        _ => None,
    }
}

fn first_prop_text(node: &ScreenNode, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| nonempty_prop(node, key))
}

fn prop_item_labels(node: &ScreenNode, keys: &[&str]) -> Vec<String> {
    for key in keys {
        let Some(items) = node.props.get(*key).and_then(Value::as_array) else {
            continue;
        };
        let labels: Vec<String> = items
            .iter()
            .filter_map(|item| match item {
                Value::String(label) => Some(label.clone()),
                Value::Object(fields) => ["label", "title", "value", "name", "content"]
                    .iter()
                    .find_map(|field| fields.get(*field).and_then(Value::as_str))
                    .map(ToOwned::to_owned),
                _ => None,
            })
            .filter(|label| !label.trim().is_empty())
            .collect();
        if !labels.is_empty() {
            return labels;
        }
    }
    Vec::new()
}

fn render_prop_chip(label: String, cx: &App) -> AnyElement {
    let border = cx.theme().colors.border;
    div()
        .px_2()
        .py_1()
        .rounded(px(4.))
        .border_1()
        .border_color(border)
        .child(Label::new(label))
        .into_any_element()
}

fn render_prop_chips(labels: Vec<String>, cx: &App) -> AnyElement {
    h_stack()
        .flex_wrap()
        .gap_2()
        .children(labels.into_iter().map(|label| render_prop_chip(label, cx)))
        .into_any_element()
}

fn container_card_content(
    node: &ScreenNode,
) -> (String, Option<String>, Option<String>, Vec<String>) {
    let mut captions = Vec::new();
    let (title, description, body) = match node.node_type.as_str() {
        "basic/card" => (
            nonempty_prop(node, "title").unwrap_or_default(),
            nonempty_prop(node, "description"),
            first_prop_text(node, &["body", "content"]),
        ),
        "layout/Card" => {
            captions.extend(nonempty_prop(node, "secondaryText"));
            captions.extend(nonempty_prop(node, "secondaryLabel"));
            (
                first_prop_text(node, &["title", "label", "value"]).unwrap_or_default(),
                nonempty_prop(node, "caption"),
                first_prop_text(node, &["text", "value"]),
            )
        }
        "layout/Panel" => (
            first_prop_text(node, &["title", "label", "value"]).unwrap_or_default(),
            None,
            first_prop_text(node, &["text", "value"]),
        ),
        "layout/Section" => (
            first_prop_text(node, &["title", "label"]).unwrap_or_default(),
            nonempty_prop(node, "text"),
            None,
        ),
        "layout/Fieldset" | "layout/Group" => (
            first_prop_text(node, &["label", "value"]).unwrap_or_default(),
            None,
            first_prop_text(node, &["value"]),
        ),
        "layout/Frame" | "layout/Well" => (
            String::new(),
            None,
            first_prop_text(node, &["value", "text", "label"]),
        ),
        _ => (String::new(), None, None),
    };
    (title, description, body, captions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn node(node_type: &str, props: Value) -> ScreenNode {
        serde_json::from_value(json!({
            "id": "node",
            "type": node_type,
            "props": props
        }))
        .expect("valid screen node")
    }

    #[test]
    fn core_stack_uses_contract_gap_and_align_tokens() {
        for (token, expected) in [
            ("none", 0.),
            ("xs", 4.),
            ("sm", 8.),
            ("md", 16.),
            ("lg", 24.),
        ] {
            let stack = node("stack", json!({"gap": token}));
            assert_eq!(container_stack_gap(&stack), px(expected));
        }
        assert_eq!(container_stack_gap(&node("stack", json!({}))), px(16.));
        assert_eq!(
            container_stack_gap(&node("layout/Stack", json!({}))),
            px(8.)
        );
        assert_eq!(
            container_stack_align(&node("stack", json!({}))),
            Some("stretch")
        );
        assert_eq!(
            container_stack_align(&node("layout/Stack", json!({"align": "center"}))),
            Some("center")
        );
        assert_eq!(
            container_stack_align(&node("layout/Stack", json!({}))),
            None
        );
    }

    #[test]
    fn prop_items_preserve_their_declared_order() {
        let masonry = node(
            "layout/Masonry",
            json!({
                "items": ["fallback"],
                "masonryItems": [{"label": "First"}, {"label": "Second"}]
            }),
        );
        assert_eq!(
            prop_item_labels(&masonry, &["masonryItems", "items"]),
            vec!["First", "Second"]
        );
        let fieldset = node("layout/Fieldset", json!({"items": ["Street", "City"]}));
        assert_eq!(
            prop_item_labels(&fieldset, &["items"]),
            vec!["Street", "City"]
        );
    }

    #[test]
    fn container_card_content_reads_the_shared_props() {
        let card = node(
            "layout/Card",
            json!({
                "title": "Storage",
                "caption": "Across workspaces",
                "text": "42.8 GB",
                "secondaryText": "Media takes the most room.",
                "secondaryLabel": "Later"
            }),
        );
        assert_eq!(
            container_card_content(&card),
            (
                "Storage".to_owned(),
                Some("Across workspaces".to_owned()),
                Some("42.8 GB".to_owned()),
                vec!["Media takes the most room.".to_owned(), "Later".to_owned()]
            )
        );
        let well = node(
            "layout/Well",
            json!({"label": "Note", "text": "Secondary", "value": "Wells hold material."}),
        );
        assert_eq!(
            container_card_content(&well),
            (
                String::new(),
                None,
                Some("Wells hold material.".to_owned()),
                Vec::new()
            )
        );
    }
}
