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
        "messaging/CallControls"
            | "messaging/ChannelHeader"
            | "messaging/ChannelItem"
            | "messaging/ChannelList"
            | "messaging/ChatMessage"
            | "messaging/GifPicker"
            | "messaging/IncomingCallDialog"
            | "messaging/MemberList"
            | "messaging/MessageThread"
            | "messaging/OnlineStatus"
            | "messaging/ParticipantTile"
            | "messaging/PinnedMessages"
            | "messaging/ReadReceipt"
            | "messaging/ScreenShareView"
            | "messaging/StatusSetter"
            | "messaging/StickerPicker"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();

    let el: AnyElement = match kind {
        // ---- messaging ----
        "messaging/CallControls" => {
            let disabled = prop_disabled(node);
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            let (v3, nid3, nt3) = (view.clone(), nid.clone(), ntype.clone());
            let (v4, nid4, nt4) = (view.clone(), nid.clone(), ntype.clone());
            CallControls::new(eid)
                .disabled(disabled)
                .mic(prop_bool(node, "mic"), move |on, _, cx| {
                    emit_event(&v1, &nid1, &nt1, "change", json!({ "mic": on }), cx);
                })
                .camera(prop_bool(node, "camera"), move |on, _, cx| {
                    emit_event(&v2, &nid2, &nt2, "change", json!({ "camera": on }), cx);
                })
                .share(prop_bool(node, "share"), move |on, _, cx| {
                    emit_event(&v3, &nid3, &nt3, "change", json!({ "share": on }), cx);
                })
                .on_leave(move |_, cx| {
                    emit_event(&v4, &nid4, &nt4, "ely:action", json!("leave"), cx);
                })
                .into_any_element()
        }
        "messaging/ChannelHeader" => {
            let disabled = prop_disabled(node);
            let name = non_empty_or(&best_title(node), "# general");
            let mut hdr = ChannelHeader::new(eid, name).disabled(disabled);
            if prop_bool(node, "private") {
                hdr = hdr.private();
            }
            if let Some(topic) = best_body(node).filter(|s| !s.trim().is_empty()) {
                hdr = hdr.topic(topic);
            }
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            let (v3, nid3, nt3) = (view.clone(), nid.clone(), ntype.clone());
            hdr.members(
                prop_f64(node, "members")
                    .map(|n| n.max(0.0) as usize)
                    .unwrap_or(12),
                move |_, cx| emit_event(&v1, &nid1, &nt1, "ely:action", json!("members"), cx),
            )
            .pins(
                prop_f64(node, "pins")
                    .map(|n| n.max(0.0) as usize)
                    .unwrap_or(3),
                move |_, cx| emit_event(&v2, &nid2, &nt2, "ely:action", json!("pins"), cx),
            )
            .on_call(move |_, cx| {
                emit_event(&v3, &nid3, &nt3, "ely:action", json!("call"), cx);
            })
            .into_any_element()
        }
        "messaging/ChannelItem" => {
            let items = extract_item_objects(node);
            if items.is_empty() {
                let mut item = ChannelItem::new(eid, non_empty_or(&best_label(node), "general"))
                    .unread(
                        prop_f64(node, "unread")
                            .map(|n| n.max(0.0) as u32)
                            .unwrap_or(0),
                    )
                    .muted(prop_bool(node, "muted"))
                    .pinned(prop_bool(node, "pinned"));
                if prop_bool(node, "private") {
                    item = item.private();
                }
                item.into_any_element()
            } else {
                let mut col = v_stack().gap_1();
                for (ix, it) in items.iter().enumerate() {
                    let name = obj_str(it, &["label", "name"]).unwrap_or_else(|| "channel".into());
                    let mut item = ChannelItem::new(
                        (gpui::ElementId::from(eid.clone()), format!("ch-{ix}")),
                        name,
                    )
                    .unread(it.get("unread").and_then(Value::as_u64).unwrap_or(0) as u32)
                    .muted(obj_bool(it, "muted"))
                    .pinned(obj_bool(it, "pinned"));
                    if obj_bool(it, "private") {
                        item = item.private();
                    }
                    col = col.child(item);
                }
                col.into_any_element()
            }
        }
        "messaging/ChannelList" => {
            let disabled = prop_disabled(node);
            let mut seen_sections = BTreeSet::new();
            let mut seen_keys = BTreeSet::new();
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            let mut list =
                ChannelList::new(eid.clone())
                    .disabled(disabled)
                    .on_open(move |key, _, cx| {
                        emit_event(&v, &sk, &nt, "change", json!(key.to_string()), cx);
                    });
            let mut added_sections = 0usize;
            for (six, sec) in arr_objs(node, "sections").into_iter().enumerate() {
                let title =
                    obj_str(&sec, &["label", "title"]).unwrap_or_else(|| format!("Section {six}"));
                if !seen_sections.insert(title.clone()) {
                    continue;
                }
                let rows: Vec<(String, ChatRow)> = sec
                    .get("items")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_object)
                            .enumerate()
                            .filter_map(|(rix, r)| {
                                let key = obj_str(r, &["value", "id"])
                                    .unwrap_or_else(|| format!("ch-{six}-{rix}"));
                                if !seen_keys.insert(key.clone()) {
                                    return None;
                                }
                                let name =
                                    obj_str(r, &["label", "name"]).unwrap_or_else(|| key.clone());
                                let unread =
                                    r.get("unread").and_then(Value::as_u64).unwrap_or(0) as u32;
                                let row: ChatRow = if r.contains_key("presence") {
                                    DirectMessageItem::new(
                                        (gpui::ElementId::from(eid.clone()), format!("dm-{key}")),
                                        name,
                                        parse_presence(obj_str(r, &["presence"]).as_deref()),
                                    )
                                    .unread(unread)
                                    .into()
                                } else {
                                    let mut ch = ChannelItem::new(
                                        (gpui::ElementId::from(eid.clone()), format!("ch-{key}")),
                                        name,
                                    )
                                    .unread(unread)
                                    .muted(obj_bool(r, "muted"))
                                    .pinned(obj_bool(r, "pinned"));
                                    if obj_bool(r, "private") {
                                        ch = ch.private();
                                    }
                                    ch.into()
                                };
                                Some((key, row))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if !rows.is_empty() {
                    list = list.section(title, rows);
                    added_sections += 1;
                }
            }
            if added_sections == 0 {
                let rows: Vec<(String, ChatRow)> = extract_item_objects(node)
                    .into_iter()
                    .enumerate()
                    .filter_map(|(ix, r)| {
                        let key =
                            obj_str(&r, &["value", "id"]).unwrap_or_else(|| format!("ch-{ix}"));
                        if !seen_keys.insert(key.clone()) {
                            return None;
                        }
                        let name = obj_str(&r, &["label", "name"]).unwrap_or_else(|| key.clone());
                        Some((
                            key.clone(),
                            ChannelItem::new(
                                (gpui::ElementId::from(eid.clone()), format!("ch-{key}")),
                                name,
                            )
                            .into(),
                        ))
                    })
                    .collect();
                if !rows.is_empty() {
                    list = list.section("Channels", rows);
                } else {
                    list = list.section(
                        "Channels",
                        [(
                            "general".to_string(),
                            ChannelItem::new((gpui::ElementId::from(eid), "ch-general"), "general"),
                        )],
                    );
                }
            }
            if let Some(open) = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
            {
                list = list.open(open);
            }
            list.into_any_element()
        }
        "messaging/ChatMessage" => {
            let author = prop_str(node, "author").unwrap_or_else(|| "User".into());
            let content = best_body(node).unwrap_or_default();
            ChatMessage::new(eid, author, Timestamp::UNIX_EPOCH)
                .child(Paragraph::new(content))
                .into_any_element()
        }
        "messaging/GifPicker" => {
            let gifs = if prop_bool(node, "loading") {
                Gifs::Loading
            } else {
                let mut seen = BTreeSet::new();
                let items: Vec<Gif> = extract_item_objects(node)
                    .into_iter()
                    .enumerate()
                    .filter_map(|(ix, g)| {
                        let key = obj_str(&g, &["value", "id", "key"])
                            .unwrap_or_else(|| format!("gif-{ix}"));
                        if !seen.insert(key.clone()) {
                            return None;
                        }
                        let title =
                            obj_str(&g, &["label", "title"]).unwrap_or_else(|| "GIF".into());
                        let url = obj_str(&g, &["url", "src"])
                            .unwrap_or_else(|| "/assets/sample.svg".into());
                        let ratio = safe_ratio(g.get("ratio").and_then(value_to_f64), 1.5);
                        Some(Gif::new(key, title, image_source(&url), ratio))
                    })
                    .collect();
                Gifs::Found(items)
            };
            let cats: Vec<String> = node
                .props
                .get("categories")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, sk, nt2) = (view.clone(), state_key.clone(), ntype.clone());
            GifPicker::new(eid, gifs)
                .categories(cats)
                .disabled(prop_disabled(node))
                .on_query(move |q, _, cx| {
                    emit_event(
                        &v1,
                        &nid1,
                        &nt1,
                        "ely:action",
                        json!({ "query": q.as_ref() }),
                        cx,
                    );
                })
                .on_pick(move |key, _, cx| {
                    emit_event(&v2, &sk, &nt2, "change", json!(key.to_string()), cx);
                })
                .into_any_element()
        }
        "messaging/IncomingCallDialog" => {
            let caller = prop_str(node, "caller")
                .or_else(|| prop_str(node, "author"))
                .unwrap_or_else(|| non_empty_or(&best_title(node), "Caller"));
            let open = dialog_open(view_state, &state_key, node);
            let label = non_empty_or(&best_label(node), &format!("Incoming call: {caller}"));
            let (v_open, sk_open, nt_open) = (view.clone(), state_key.clone(), ntype.clone());
            let mut stack = v_stack().gap_2().child(
                Button::new(SharedString::from(format!("{eid}-open")), label)
                    .debug_selector({
                        let id = nid.clone();
                        move || format!("cat-dlg-open-{id}")
                    })
                    .variant(ButtonVariant::Secondary)
                    .disabled(prop_disabled(node))
                    .on_click(move |_, _, cx| {
                        emit_event(&v_open, &sk_open, &nt_open, "change", json!(true), cx);
                    }),
            );
            if open {
                let (v1, sk1, nid1, nt1) =
                    (view.clone(), state_key.clone(), nid.clone(), ntype.clone());
                let (v2, sk2, nid2, nt2) =
                    (view.clone(), state_key.clone(), nid.clone(), ntype.clone());
                let mut dlg = IncomingCallDialog::new(
                    eid,
                    caller,
                    move |_, cx| {
                        close_dialog_and_emit(&v1, &sk1, &nid1, &nt1, json!("accept"), cx);
                    },
                    move |_, cx| {
                        close_dialog_and_emit(&v2, &sk2, &nid2, &nt2, json!("decline"), cx);
                    },
                );
                if prop_bool(node, "video")
                    || best_body(node).is_some_and(|b| b.to_ascii_lowercase().contains("video"))
                {
                    dlg = dlg.video();
                }
                stack = stack.child(dlg);
            }
            stack.into_any_element()
        }
        "messaging/MemberList" => {
            let disabled = prop_disabled(node);
            let mut seen = BTreeSet::new();
            let members: Vec<MsgMember> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .filter_map(|(ix, m)| {
                    let key =
                        obj_str(&m, &["value", "id", "key"]).unwrap_or_else(|| format!("mem-{ix}"));
                    if !seen.insert(key.clone()) {
                        return None;
                    }
                    let name = obj_str(&m, &["label", "name"]).unwrap_or_else(|| "Member".into());
                    let presence = parse_presence(obj_str(&m, &["presence"]).as_deref());
                    let mut mem = MsgMember::new(key, name, presence);
                    if let Some(role) = obj_str(&m, &["role", "jobTitle"]) {
                        mem = mem.role(role);
                    }
                    if let Some(st) = obj_str(&m, &["statusText"]) {
                        mem = mem.status(st);
                    }
                    Some(mem)
                })
                .collect();
            let (v1, sk, nt1) = (view.clone(), state_key.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            let mut ml = MemberList::new(eid, members)
                .disabled(disabled)
                .on_select(move |key, _, cx| {
                    emit_event(&v1, &sk, &nt1, "change", json!(key.to_string()), cx);
                })
                .on_activate(move |key, _, cx| {
                    emit_event(&v2, &nid2, &nt2, "ely:action", json!(key.to_string()), cx);
                });
            if let Some(sel) = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
            {
                ml = ml.selected(sel);
            }
            ml.into_any_element()
        }
        "messaging/MessageThread" => {
            let count = prop_f64(node, "count")
                .filter(|v| v.is_finite() && *v >= 1.0)
                .map(|v| v as usize)
                .unwrap_or_else(|| extract_item_objects(node).len().max(1));
            let repliers: Vec<Avatar> = arr_objs(node, "repliers")
                .into_iter()
                .take(count)
                .enumerate()
                .map(|(ix, r)| {
                    Avatar::new(
                        (gpui::ElementId::from(eid.clone()), format!("rep-{ix}")),
                        obj_str(&r, &["label", "name"]).unwrap_or_else(|| "User".into()),
                    )
                })
                .collect();
            let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
            let timestamp = ["lastAt", "lastTimestamp", "at"]
                .into_iter()
                .find_map(|key| prop_str(node, key))
                .and_then(|raw| raw.parse::<Timestamp>().ok());
            let mut thread = match timestamp {
                Some(timestamp) => MessageThread::new(eid.clone(), count, timestamp),
                None => MessageThread::without_last(eid.clone(), count),
            };
            if let Some(last_reply) = prop_str(node, "lastReply") {
                thread = thread.last_label(last_reply);
            }
            let open = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "thread-open"),
                cx,
                |_, _| {
                    node.props
                        .get("open")
                        .and_then(Value::as_bool)
                        .unwrap_or(true)
                },
            );
            let toggled = open.clone();
            let (v_open, sk_open, nt_open) = (view.clone(), state_key.clone(), ntype.clone());
            thread = thread
                .repliers(repliers)
                .disabled(prop_disabled(node))
                .on_open(move |_, cx| {
                    let next = toggled.update(cx, |value, cx| {
                        *value = !*value;
                        cx.notify();
                        *value
                    });
                    emit_event(
                        &v_open,
                        &sk_open,
                        &nt_open,
                        "click",
                        json!("open-thread"),
                        cx,
                    );
                    emit_event(&v_open, &sk_open, &nt_open, "change", json!(next), cx);
                });
            if !*open.read(cx) {
                return Some(thread.into_any_element());
            }
            let root = match node.props.get("root") {
                Some(Value::Object(item)) => thread_message(&eid, "root", item),
                _ => div().into_any_element(),
            };
            let replies: Vec<AnyElement> = arr_objs(node, "items")
                .into_iter()
                .enumerate()
                .map(|(ix, item)| thread_message(&eid, &format!("reply-{ix}"), &item))
                .collect();
            let composer_label = prop_str(node, "label")
                .filter(|label| !label.trim().is_empty())
                .unwrap_or_else(|| "Message".to_owned());
            let placeholder = prop_str(node, "placeholder").unwrap_or_default();
            let initial = prop_str(node, "value").unwrap_or_default();
            let disabled = prop_disabled(node);
            let field = keyed_text_input(
                &eid,
                "thread-message",
                &composer_label,
                &placeholder,
                &initial,
                true,
                disabled,
                window,
                cx,
            );
            let (v_send, nid_send, nt_send) = (view.clone(), nid.clone(), ntype.clone());
            let sending = field.clone();
            let composer =
                PromptInput::new(gpui::ElementId::from(eid.clone()), &field, move |_, cx| {
                    let text = sending.read(cx).text().to_owned();
                    emit_event(
                        &v_send,
                        &nid_send,
                        &nt_send,
                        "ely:action",
                        json!({ "send": text }),
                        cx,
                    );
                })
                .disabled(disabled);
            let composer = FormField::new(
                SharedString::from(format!("{eid}-thread-field")),
                composer_label,
            )
            .child(composer)
            .into_any_element();
            let closing = open.clone();
            let (v_close, sk_close, nt_close) = (view.clone(), state_key.clone(), ntype.clone());
            let mut panel = ThreadPanel::new(gpui::ElementId::from(eid.clone()), root)
                .composer(composer)
                .disabled(disabled)
                .on_close(move |_, cx| {
                    closing.update(cx, |value, cx| {
                        *value = false;
                        cx.notify();
                    });
                    emit_event(&v_close, &sk_close, &nt_close, "change", json!(false), cx);
                });
            if let Some(chat) = prop_str(node, "chat").filter(|chat| !chat.trim().is_empty()) {
                panel = panel.chat(chat);
            }
            panel = panel.children(replies);
            div()
                .flex()
                .flex_col()
                .w_full()
                .min_w_0()
                .min_h(px(240.))
                .gap_2()
                .child(thread)
                .child(panel)
                .into_any_element()
        }
        "messaging/OnlineStatus" => {
            let p = prop_str(node, "presence").or_else(|| prop_str(node, "status"));
            OnlineStatus::new(parse_presence(p.as_deref())).into_any_element()
        }
        "messaging/ParticipantTile" => {
            let name = prop_str(node, "author")
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| non_empty_or(&best_title(node), "Participant"));
            let ratio = safe_ratio(prop_f64(node, "ratio"), 16.0 / 9.0);
            let mut tile = ParticipantTile::new(eid, name, ratio)
                .muted(prop_bool(node, "muted"))
                .speaking(prop_bool(node, "speaking"));
            if let Some(url) = prop_str(node, "url").filter(|s| !s.trim().is_empty()) {
                tile = tile.picture(image_source(&url));
            }
            tile.into_any_element()
        }
        "messaging/PinnedMessages" => {
            let disabled = prop_disabled(node);
            let mut seen = BTreeSet::new();
            let pins: Vec<PinnedMessage> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .filter_map(|(ix, p)| {
                    let key =
                        obj_str(&p, &["value", "id", "key"]).unwrap_or_else(|| format!("pin-{ix}"));
                    if !seen.insert(key.clone()) {
                        return None;
                    }
                    Some(PinnedMessage {
                        key: key.into(),
                        author: obj_str(&p, &["author"])
                            .unwrap_or_else(|| "User".into())
                            .into(),
                        at: parse_timestamp(obj_str(&p, &["at"]).as_deref()),
                        text: obj_str(&p, &["label", "text", "content"])
                            .unwrap_or_default()
                            .into(),
                    })
                })
                .collect();
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            PinnedMessages::new(eid, pins)
                .disabled(disabled)
                .on_open(move |key, _, cx| {
                    emit_event(
                        &v1,
                        &nid1,
                        &nt1,
                        "ely:action",
                        json!({ "open": key.as_ref() }),
                        cx,
                    );
                })
                .on_unpin(move |key, _, cx| {
                    emit_event(
                        &v2,
                        &nid2,
                        &nt2,
                        "ely:action",
                        json!({ "unpin": key.as_ref() }),
                        cx,
                    );
                })
                .into_any_element()
        }
        "messaging/ReadReceipt" => {
            let delivery = match prop_str(node, "status")
                .map(|s| s.to_ascii_lowercase())
                .as_deref()
            {
                Some("sent") => Delivery::Sent,
                Some("delivered") => Delivery::Delivered,
                Some("read") => Delivery::Read,
                _ => Delivery::Sending,
            };
            let mut rr = ReadReceipt::new(delivery);
            if delivery == Delivery::Read {
                let readers: Vec<Avatar> = arr_objs(node, "readers")
                    .into_iter()
                    .enumerate()
                    .map(|(ix, r)| {
                        Avatar::new(
                            (gpui::ElementId::from(eid.clone()), format!("rd-{ix}")),
                            obj_str(&r, &["label", "name"]).unwrap_or_else(|| "Reader".into()),
                        )
                    })
                    .collect();
                rr = rr.readers(readers);
            }
            rr.into_any_element()
        }
        "messaging/ScreenShareView" => {
            let presenter = prop_str(node, "presenter").unwrap_or_else(|| "Presenter".into());
            let ratio = safe_ratio(prop_f64(node, "ratio"), 16.0 / 10.0);
            let mut sv = ScreenShareView::new(eid, presenter, ratio);
            if let Some(url) = prop_str(node, "url").filter(|s| !s.trim().is_empty()) {
                sv = sv.frame(image_source(&url));
            }
            let tiles = arr_objs(node, "items")
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    let tile_id = SharedString::from(format!("screen-share-{}-tile-{ix}", node.id));
                    let name = obj_str(&item, &["label", "title", "name", "value"])
                        .unwrap_or_else(|| format!("Participant {}", ix + 1));
                    let ratio = safe_ratio(item.get("ratio").and_then(value_to_f64), 16.0 / 9.0);
                    let mut tile = ParticipantTile::new(tile_id.clone(), name, ratio)
                        .muted(obj_bool(&item, "muted"))
                        .speaking(obj_bool(&item, "speaking"));
                    if let Some(url) = obj_str(&item, &["url", "src"]) {
                        tile = tile.picture(image_source(&url));
                    }
                    div()
                        .debug_selector(move || format!("catalogue-screen-share-{tile_id}"))
                        .child(tile)
                        .into_any_element()
                });
            sv = sv.children(tiles);
            if prop_bool(node, "selfShare") || prop_bool(node, "presenting") {
                let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
                sv = sv.on_stop(move |_, cx| {
                    emit_event(&v, &nid, &nt, "ely:action", json!("stop-share"), cx);
                });
            }
            sv.into_any_element()
        }
        "messaging/StatusSetter" => {
            let parse_clear = |raw: Option<&str>| -> ClearAfter {
                match raw {
                    Some("Don't clear") => ClearAfter::Never,
                    Some("30 minutes") => ClearAfter::ThirtyMinutes,
                    Some("1 hour") => ClearAfter::OneHour,
                    Some("4 hours") => ClearAfter::FourHours,
                    Some("This week") => ClearAfter::ThisWeek,
                    _ => ClearAfter::Today,
                }
            };
            let suggestions: Vec<MsgStatus> = arr_objs(node, "suggestions")
                .into_iter()
                .map(|s| MsgStatus {
                    emoji: obj_str(&s, &["emoji"]).map(Into::into),
                    text: obj_str(&s, &["label", "text"]).unwrap_or_default().into(),
                    clear: parse_clear(obj_str(&s, &["clearAfter"]).as_deref()),
                })
                .collect();
            let (v1, sk, nt1) = (view.clone(), state_key.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            let mut setter = StatusSetter::new(eid)
                .suggestions(suggestions)
                .disabled(prop_disabled(node))
                .on_save(move |st, _, cx| {
                    emit_event(
                        &v1,
                        &sk,
                        &nt1,
                        "change",
                        json!({
                            "emoji": st.emoji.as_deref(),
                            "text": st.text.as_ref(),
                            "clear": st.clear.label(),
                        }),
                        cx,
                    );
                })
                .on_clear(move |_, cx| {
                    emit_event(&v2, &nid2, &nt2, "ely:action", json!("clear-status"), cx);
                });
            if let Some(val) = prop_str(node, "value").filter(|s| !s.trim().is_empty()) {
                setter = setter.status(MsgStatus {
                    emoji: prop_str(node, "emoji")
                        .filter(|s| !s.trim().is_empty())
                        .map(Into::into),
                    text: val.into(),
                    clear: parse_clear(prop_str(node, "clearAfter").as_deref()),
                });
            }
            setter.into_any_element()
        }
        "messaging/StickerPicker" => {
            let mut seen_packs = BTreeSet::new();
            let mut seen_keys = BTreeSet::new();
            let mut packs: Vec<StickerPack> = arr_objs(node, "packs")
                .into_iter()
                .enumerate()
                .filter_map(|(pix, p)| {
                    let name =
                        obj_str(&p, &["label", "name"]).unwrap_or_else(|| format!("Pack {pix}"));
                    if !seen_packs.insert(name.clone()) {
                        return None;
                    }
                    let stickers: Vec<Sticker> = p
                        .get("items")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(Value::as_object)
                                .enumerate()
                                .filter_map(|(six, s)| {
                                    let key = obj_str(s, &["value", "id"])
                                        .unwrap_or_else(|| format!("st-{pix}-{six}"));
                                    if !seen_keys.insert(key.clone()) {
                                        return None;
                                    }
                                    let label = obj_str(s, &["label", "name"])
                                        .unwrap_or_else(|| key.clone());
                                    let url = obj_str(s, &["url", "src"])
                                        .unwrap_or_else(|| "/assets/sample.svg".into());
                                    Some(Sticker::new(key, label, image_source(&url)))
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    Some(StickerPack::new(name, stickers))
                })
                .collect();
            if packs.is_empty() {
                packs.push(StickerPack::new(
                    "Stickers",
                    [Sticker::new(
                        "smile",
                        "Smile",
                        image_source("/assets/sample.svg"),
                    )],
                ));
            }
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            StickerPicker::new(eid, packs)
                .disabled(prop_disabled(node))
                .on_pick(move |key, _, cx| {
                    emit_event(&v, &sk, &nt, "change", json!(key.to_string()), cx);
                })
                .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
