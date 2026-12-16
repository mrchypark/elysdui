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
                let mut stack = if row {
                    h_stack().gap_2().flex_wrap()
                } else {
                    v_stack().gap_2()
                };
                for (idx, child) in node.children.iter().enumerate() {
                    stack = stack.child(self.render_node(
                        child,
                        &format!("{prefix}-c{idx}"),
                        window,
                        cx,
                        view,
                    ));
                }
                stack.into_any_element()
            }
            "basic/grid" | "layout/SimpleGrid" | "layout/Masonry" | "dashboard/DashboardGrid" => {
                let mut grid = SimpleGrid::new(eid, px(220.), px(12.));
                for (idx, child) in node.children.iter().enumerate() {
                    grid = grid.child(self.render_node(
                        child,
                        &format!("{prefix}-g{idx}"),
                        window,
                        cx,
                        view,
                    ));
                }
                grid.into_any_element()
            }
            "basic/card" | "layout/Card" | "layout/Panel" | "layout/Section"
            | "layout/Fieldset" | "layout/Frame" | "layout/Well" => {
                let title = best_title(node);
                let mut card = Card::new();
                if !title.is_empty() {
                    let mut header = CardHeader::new(title);
                    if let Some(desc) = best_body(node) {
                        header = header.description(desc);
                    }
                    card = card.header(header);
                }
                for (idx, child) in node.children.iter().enumerate() {
                    card = card.child(self.render_node(
                        child,
                        &format!("{prefix}-card{idx}"),
                        window,
                        cx,
                        view,
                    ));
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
