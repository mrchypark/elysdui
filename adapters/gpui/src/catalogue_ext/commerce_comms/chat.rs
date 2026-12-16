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
        "chat/ChatContainer"
            | "chat/CitationBadge"
            | "chat/CodeBlock"
            | "chat/ConversationList"
            | "chat/ErrorMessage"
            | "chat/FollowUpSuggestions"
            | "chat/ImageMessage"
            | "chat/PromptInput"
            | "chat/QuoteReply"
            | "chat/SearchProgress"
            | "chat/SharedConversationView"
            | "chat/StreamingText"
            | "chat/ThinkingBlock"
            | "chat/WelcomeScreen"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();

    let el: AnyElement = match kind {
        // ---- chat ----
        "chat/ChatContainer" => {
            let messages = render_message_bubbles(node, &eid);
            let ph = prop_str(node, "placeholder").unwrap_or_else(|| "Ask anything".into());
            let field =
                keyed_text_input(&eid, "chat-composer", &ph, &ph, "", true, false, window, cx);
            let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
            let f2 = field.clone();
            let composer = PromptInput::new(
                (gpui::ElementId::from(eid.clone()), "composer"),
                &field,
                move |_, cx| {
                    let text = f2.read(cx).text().to_owned();
                    emit_event(&v, &nid, &nt, "ely:action", json!({ "send": text }), cx);
                },
            );
            ChatContainer::new(messages)
                .composer(composer)
                .into_any_element()
        }
        "chat/CitationBadge" => {
            let num = prop_f64(node, "number")
                .filter(|v| v.is_finite() && *v >= 1.0)
                .map(|v| v as usize)
                .unwrap_or(1);
            let url = prop_str(node, "href")
                .or_else(|| prop_str(node, "url"))
                .unwrap_or_default();
            let src = Source {
                site: prop_str(node, "sourceSite")
                    .unwrap_or_else(|| "source".into())
                    .into(),
                title: prop_str(node, "sourceTitle")
                    .unwrap_or_else(|| non_empty_or(&best_title(node), "Source"))
                    .into(),
                url: url.clone().into(),
                snippet: best_body(node).map(Into::into),
            };
            let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
            CitationBadge::new(eid, num, src)
                .on_open(move |_, cx| {
                    emit_event(&v, &nid, &nt, "click", json!(url), cx);
                })
                .into_any_element()
        }
        "chat/CodeBlock" => {
            let lines = arr_objs(node, "lines");
            let code = prop_str(node, "code").unwrap_or_else(|| {
                if !lines.is_empty() {
                    lines
                        .iter()
                        .filter_map(|l| l.get("text").and_then(Value::as_str))
                        .collect::<Vec<_>>()
                        .join("\n")
                } else {
                    best_body(node).unwrap_or_default()
                }
            });
            let mut block = CodeBlock::new(eid, code).disabled(prop_disabled(node));
            if let Some(lang) = prop_str(node, "language").filter(|s| !s.trim().is_empty()) {
                block = block.language(lang);
            }
            let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
            block
                .on_run(move |_, cx| {
                    emit_event(&v, &nid, &nt, "ely:action", json!("run"), cx);
                })
                .into_any_element()
        }
        "chat/ConversationList" => {
            let disabled = prop_disabled(node);
            let mut convs = Vec::new();
            let mut active = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(SharedString::from);
            let sections = arr_objs(node, "sections");
            let section_layout: Vec<(String, usize)> = sections
                .iter()
                .map(|section| {
                    (
                        obj_str(section, &["label", "title"]).unwrap_or_default(),
                        section
                            .get("items")
                            .and_then(Value::as_array)
                            .map_or(0, Vec::len),
                    )
                })
                .collect();
            let raw_items: Vec<Map<String, Value>> = if !sections.is_empty() {
                sections
                    .into_iter()
                    .flat_map(|s| {
                        s.get("items")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default()
                    })
                    .filter_map(|v| v.as_object().cloned())
                    .collect()
            } else {
                extract_item_objects(node)
            };
            let mut missing_dates = Vec::new();
            for (ix, item) in raw_items.into_iter().enumerate() {
                let key: SharedString = obj_str(&item, &["value", "id", "key"])
                    .unwrap_or_else(|| format!("conv-{ix}"))
                    .into();
                if active.is_none() && obj_bool(&item, "active") {
                    active = Some(key.clone());
                }
                let at = obj_str(&item, &["at"]).and_then(|raw| raw.parse::<Timestamp>().ok());
                if at.is_none() {
                    missing_dates.push(key.clone());
                }
                convs.push(Conversation {
                    key,
                    title: obj_str(&item, &["label", "title"])
                        .unwrap_or_else(|| "Conversation".into())
                        .into(),
                    at: at.unwrap_or(Timestamp::UNIX_EPOCH),
                    pinned: obj_bool(&item, "pinned"),
                });
            }
            let today = jiff::civil::date(2026, 11, 14);
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            let (v3, nid3, nt3) = (view.clone(), nid.clone(), ntype.clone());
            let caller_groups = if section_layout.is_empty() {
                Vec::new()
            } else {
                let mut offset: usize = 0;
                section_layout
                    .into_iter()
                    .map(|(label, count)| {
                        let end = offset.saturating_add(count).min(convs.len());
                        let keys = convs[offset..end]
                            .iter()
                            .map(|conversation| conversation.key.clone())
                            .collect();
                        offset = end;
                        (label.into(), keys)
                    })
                    .collect::<Vec<(SharedString, Vec<SharedString>)>>()
            };
            let mut list = ConversationList::new(eid, convs, today);
            if caller_groups.is_empty() {
                list = list.hide_date_groups(missing_dates);
            } else {
                list = list.caller_groups(caller_groups);
            }
            list.disabled(disabled)
                .active(active, move |key, _, cx| {
                    emit_event(&v, &sk, &nt, "change", json!(key.to_string()), cx);
                })
                .actions(
                    move |key, _, cx| {
                        emit_event(
                            &v1,
                            &nid1,
                            &nt1,
                            "ely:action",
                            json!({ "rename": key.as_ref() }),
                            cx,
                        );
                    },
                    move |key, _, cx| {
                        emit_event(
                            &v2,
                            &nid2,
                            &nt2,
                            "ely:action",
                            json!({ "pin": key.as_ref() }),
                            cx,
                        );
                    },
                    move |key, _, cx| {
                        emit_event(
                            &v3,
                            &nid3,
                            &nt3,
                            "ely:action",
                            json!({ "delete": key.as_ref() }),
                            cx,
                        );
                    },
                )
                .into_any_element()
        }
        "chat/ErrorMessage" => {
            let disabled = prop_disabled(node);
            let title = non_empty_or(&best_title(node), "Something went wrong");
            let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
            let mut err =
                ErrorMessage::new(eid, title)
                    .disabled(disabled)
                    .on_retry(move |_, cx| {
                        emit_event(&v, &nid, &nt, "ely:action", json!("retry"), cx);
                    });
            if let Some(detail) = best_body(node) {
                err = err.detail(detail);
            }
            err.into_any_element()
        }
        "chat/FollowUpSuggestions" => {
            let mut qs: Vec<String> = extract_choices(node)
                .into_iter()
                .map(|c| c.label.to_string())
                .collect();
            if qs.is_empty() {
                qs.push("Tell me more".into());
            }
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            FollowUpSuggestions::new(eid, qs, move |ix, _, cx| {
                emit_event(&v, &sk, &nt, "change", json!(ix), cx);
            })
            .into_any_element()
        }
        "chat/ImageMessage" => {
            let src = prop_str(node, "url")
                .or_else(|| prop_str(node, "src"))
                .unwrap_or_else(|| "/assets/sample.svg".into());
            let w = safe_ratio(prop_f64(node, "width"), 400.0);
            let h = safe_ratio(prop_f64(node, "height"), 300.0);
            let (v, nid, nt, src_ev) = (view.clone(), nid.clone(), ntype.clone(), src.clone());
            let mut im = ImageMessage::new(eid, src, w, h).on_open(move |_, cx| {
                emit_event(&v, &nid, &nt, "click", json!(src_ev), cx);
            });
            if let Some(cap) = prop_str(node, "caption").filter(|s| !s.trim().is_empty()) {
                im = im.caption(cap);
            }
            im.into_any_element()
        }
        "chat/PromptInput" => {
            let disabled = prop_disabled(node);
            let ph = prop_str(node, "placeholder").unwrap_or_else(|| "Ask anything".into());
            let init = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_default();
            let field =
                keyed_text_input(&eid, "prompt", &ph, &ph, &init, true, disabled, window, cx);
            let (v, nid_s, nt) = (view.clone(), nid.clone(), ntype.clone());
            let f2 = field.clone();
            let mut pi =
                PromptInput::new(gpui::ElementId::from(eid.clone()), &field, move |_, cx| {
                    let text = f2.read(cx).text().to_owned();
                    emit_event(&v, &nid_s, &nt, "ely:action", json!({ "send": text }), cx);
                });
            pi = pi.disabled(disabled);
            for (ix, att) in arr_objs(node, "attachments").into_iter().enumerate() {
                let progress = att
                    .get("progress")
                    .and_then(value_to_f64)
                    .filter(|v| v.is_finite())
                    .map(|v| (v as f32).clamp(0.0, 1.0));
                let mut chip = AttachmentChip::new(
                    (gpui::ElementId::from(eid.clone()), format!("att-{ix}")),
                    Attachment {
                        key: obj_str(&att, &["value", "id"])
                            .unwrap_or_else(|| format!("att-{ix}"))
                            .into(),
                        name: obj_str(&att, &["name", "label"])
                            .unwrap_or_else(|| "file".into())
                            .into(),
                        bytes: att.get("bytes").and_then(Value::as_u64).unwrap_or(0),
                        preview: None,
                        progress,
                    },
                );
                if let Some(detail) = obj_str(&att, &["content"]) {
                    chip = chip.detail(detail);
                } else if att.get("bytes").and_then(Value::as_u64).is_none() {
                    chip = chip.hide_detail();
                }
                pi = pi.above(chip);
            }
            let cmds: Vec<Choice> = arr_objs(node, "commands")
                .into_iter()
                .enumerate()
                .map(|(ix, c)| {
                    let lbl =
                        obj_str(&c, &["label", "value"]).unwrap_or_else(|| format!("/cmd{ix}"));
                    let val = obj_str(&c, &["value", "label"]).unwrap_or_else(|| lbl.clone());
                    Choice::new(val, lbl)
                })
                .collect();
            if !cmds.is_empty() {
                let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
                pi = pi.commands(cmds, move |cmd, _, cx| {
                    emit_event(
                        &v,
                        &nid,
                        &nt,
                        "ely:action",
                        json!({ "command": cmd.as_ref() }),
                        cx,
                    );
                });
            }
            let ctxs: Vec<Choice> = arr_objs(node, "context")
                .into_iter()
                .enumerate()
                .map(|(ix, c)| {
                    let lbl =
                        obj_str(&c, &["label", "value"]).unwrap_or_else(|| format!("ctx{ix}"));
                    let val = obj_str(&c, &["value", "label"]).unwrap_or_else(|| lbl.clone());
                    Choice::new(val, lbl)
                })
                .collect();
            if !ctxs.is_empty() {
                let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
                pi = pi.context(ctxs, move |mention, _, cx| {
                    emit_event(
                        &v,
                        &nid,
                        &nt,
                        "ely:action",
                        json!({ "mention": mention.as_ref() }),
                        cx,
                    );
                });
            }
            pi.into_any_element()
        }
        "chat/QuoteReply" => {
            let disabled = prop_disabled(node);
            let author = prop_str(node, "quoteAuthor")
                .or_else(|| prop_str(node, "author"))
                .unwrap_or_else(|| "Author".into());
            let text = prop_str(node, "quote")
                .or_else(|| best_body(node))
                .unwrap_or_default();
            let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
            QuoteReply::new(eid, author, text)
                .disabled(disabled)
                .on_remove(move |_, cx| {
                    emit_event(&v, &nid, &nt, "ely:action", json!("remove-quote"), cx);
                })
                .into_any_element()
        }
        "chat/SearchProgress" => {
            let steps: Vec<(String, StepState)> = extract_item_objects(node)
                .into_iter()
                .map(|item| {
                    (
                        obj_str(&item, &["label", "title"]).unwrap_or_else(|| "Searching".into()),
                        parse_step_state(obj_str(&item, &["state", "status"]).as_deref()),
                    )
                })
                .collect();
            SearchProgress::new(eid, steps).into_any_element()
        }
        "chat/SharedConversationView" => {
            let disabled = prop_disabled(node);
            let sharer = prop_str(node, "sharedBy")
                .or_else(|| prop_str(node, "author"))
                .unwrap_or_else(|| "User".into());
            let at = parse_timestamp(prop_str(node, "sharedAt").as_deref());
            let messages = render_message_bubbles(node, &eid);
            let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
            SharedConversationView::new(eid, sharer, at, messages)
                .disabled(disabled)
                .on_continue(move |_, cx| {
                    emit_event(&v, &nid, &nt, "ely:action", json!("continue"), cx);
                })
                .into_any_element()
        }
        "chat/StreamingText" => {
            let paras: Vec<String> = node
                .props
                .get("paragraphs")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            let text = if !paras.is_empty() {
                paras.join("\n\n")
            } else {
                best_body(node).unwrap_or_default()
            };
            let live = prop_bool(node, "live")
                || prop_bool(node, "streaming")
                || prop_str(node, "status").as_deref() == Some("Streaming");
            StreamingText::new(eid, text, live).into_any_element()
        }
        "chat/ThinkingBlock" => {
            let reasoning = best_body(node).unwrap_or_default();
            let thinking = prop_bool(node, "thinking") || prop_bool(node, "streaming");
            let secs = prop_f64(node, "seconds")
                .filter(|v| v.is_finite() && *v >= 0.0)
                .unwrap_or(12.0) as u64;
            ThinkingBlock::new(eid, reasoning, thinking, Duration::from_secs(secs))
                .into_any_element()
        }
        "chat/WelcomeScreen" => {
            let disabled = prop_disabled(node);
            let hour = prop_f64(node, "hour")
                .filter(|v| v.is_finite() && *v >= 0.0)
                .map(|v| (v as u8).min(23))
                .unwrap_or(9);
            let mut ws = WelcomeScreen::new(gpui::ElementId::from(eid.clone()), hour);
            if let Some(name) = prop_str(node, "userName").filter(|s| !s.trim().is_empty()) {
                ws = ws.name(name);
            }
            let suggestions: Vec<(String, IconName)> = arr_objs(node, "suggestions")
                .into_iter()
                .map(|s| {
                    (
                        obj_str(&s, &["label", "value"]).unwrap_or_else(|| "Suggest".into()),
                        IconName::Sparkles,
                    )
                })
                .collect();
            if !suggestions.is_empty() {
                let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
                ws = ws.child(
                    div().w_full().min_w_0().child(
                        SuggestionChips::new(
                            (gpui::ElementId::from(eid), "chips"),
                            suggestions,
                            move |ix, _, cx| {
                                emit_event(&v, &sk, &nt, "change", json!(ix), cx);
                            },
                        )
                        .disabled(disabled),
                    ),
                );
            }
            ws.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
