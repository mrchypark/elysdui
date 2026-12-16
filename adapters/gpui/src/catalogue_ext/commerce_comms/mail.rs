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
        "mail/LabelPicker"
            | "mail/MailComposer"
            | "mail/RecipientInput"
            | "mail/MailList"
            | "mail/MailReader"
            | "mail/MailThreadView"
            | "mail/MailboxList"
            | "mail/ScheduleSend"
            | "mail/SignatureEditor"
            | "mail/SnoozePicker"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();

    let el: AnyElement = match kind {
        // ---- mail ----
        "mail/LabelPicker" => {
            let mut seen_keys = BTreeSet::new();
            let mut seen_names = BTreeSet::new();
            let mut labels = Vec::new();
            let mut selected_init = Vec::new();
            for (ix, item) in extract_item_objects(node).into_iter().enumerate() {
                let key =
                    obj_str(&item, &["value", "id", "key"]).unwrap_or_else(|| format!("lbl-{ix}"));
                let name =
                    obj_str(&item, &["label", "name"]).unwrap_or_else(|| format!("Label {ix}"));
                let lname = name.to_lowercase();
                if !seen_keys.insert(key.clone()) || !seen_names.insert(lname) {
                    continue;
                }
                if obj_bool(&item, "selected") {
                    selected_init.push(key.clone());
                }
                let hue = item.get("hue").and_then(Value::as_u64).unwrap_or(ix as u64) as usize;
                labels.push(MailLabel::new(key, name, hue));
            }
            let selected: Vec<String> = view_state
                .value(&state_key)
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect()
                })
                .unwrap_or(selected_init);
            let (v1, sk, nt1) = (view.clone(), state_key.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            LabelPicker::new(eid, labels)
                .selected(selected)
                .on_change(move |vals, _, cx| {
                    let out: Vec<String> = vals.iter().map(|s| s.to_string()).collect();
                    emit_event(&v1, &sk, &nt1, "change", json!(out), cx);
                })
                .on_create(move |name, _, cx| {
                    emit_event(
                        &v2,
                        &nid2,
                        &nt2,
                        "ely:action",
                        json!({ "createLabel": name.as_ref() }),
                        cx,
                    );
                })
                .into_any_element()
        }
        "mail/MailComposer" | "mail/RecipientInput" => {
            let contacts: Vec<Contact> = arr_objs(node, "contacts")
                .into_iter()
                .filter_map(|c| {
                    let email = obj_str(&c, &["email", "address"])?;
                    let name = obj_str(&c, &["label", "name"]).unwrap_or_else(|| email.clone());
                    Some(Contact::new(name, email))
                })
                .collect();
            let supplied_files = arr_objs(node, "files");
            let files: Vec<Attachment> = if supplied_files.is_empty() {
                arr_objs(node, "attachments")
            } else {
                supplied_files
            }
            .into_iter()
            .enumerate()
            .map(|(ix, f)| Attachment {
                key: obj_str(&f, &["value", "id"])
                    .unwrap_or_else(|| format!("file-{ix}"))
                    .into(),
                name: obj_str(&f, &["name", "label"])
                    .unwrap_or_else(|| "attachment".into())
                    .into(),
                bytes: attachment_bytes(&f),
                preview: None,
                progress: None,
            })
            .collect();
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            let (v3, nid3, nt3) = (view.clone(), nid.clone(), ntype.clone());
            let (v4, nid4, nt4) = (view.clone(), nid.clone(), ntype.clone());
            let (v5, nid5, nt5) = (view.clone(), nid.clone(), ntype.clone());
            let mut mc = MailComposer::new(eid)
                .contacts(contacts)
                .files(files)
                .disabled(prop_disabled(node))
                .on_send(move |draft, _, cx| {
                    emit_event(
                        &v1,
                        &nid1,
                        &nt1,
                        "ely:action",
                        json!({ "send": draft.subject.as_ref() }),
                        cx,
                    );
                })
                .on_schedule(move |draft, at, _, cx| {
                    emit_event(
                        &v2,
                        &nid2,
                        &nt2,
                        "ely:action",
                        json!({ "schedule": at.to_string(), "subject": draft.subject.as_ref() }),
                        cx,
                    );
                })
                .on_discard(move |_, cx| {
                    emit_event(&v3, &nid3, &nt3, "ely:action", json!("discard"), cx);
                })
                .on_attach(move |_, cx| {
                    emit_event(&v4, &nid4, &nt4, "ely:action", json!("attach"), cx);
                })
                .on_remove(move |key, _, cx| {
                    emit_event(
                        &v5,
                        &nid5,
                        &nt5,
                        "ely:action",
                        json!({ "removeFile": key.as_ref() }),
                        cx,
                    );
                });
            if let Some(to) = prop_str(node, "to").filter(|s| !s.trim().is_empty()) {
                mc = mc.to([to]);
            }
            if let Some(subj) = prop_str(node, "subject").filter(|s| !s.trim().is_empty()) {
                mc = mc.subject(subj);
            }
            if let Some(sig) = prop_str(node, "signature").filter(|s| !s.trim().is_empty()) {
                mc = mc.signature(sig);
            }
            div()
                .w_full()
                .min_w_0()
                .max_w_full()
                .child(mc)
                .into_any_element()
        }
        "mail/MailList" => {
            let disabled = prop_disabled(node);
            let mut seen_keys = BTreeSet::new();
            let mut mails = Vec::new();
            let mut selected_init = Vec::new();
            for (ix, item) in extract_item_objects(node).into_iter().enumerate() {
                let key =
                    obj_str(&item, &["value", "id", "key"]).unwrap_or_else(|| format!("mail-{ix}"));
                if !seen_keys.insert(key.clone()) {
                    continue;
                }
                if obj_bool(&item, "selected") {
                    selected_init.push(key.clone());
                }
                let from =
                    obj_str(&item, &["label", "from", "author"]).unwrap_or_else(|| "Sender".into());
                let subject =
                    obj_str(&item, &["title", "subject"]).unwrap_or_else(|| "Message".into());
                let mut mail = Mail::new(key, from, subject, parse_timestamp(None))
                    .unread(obj_bool(&item, "unread"))
                    .starred(obj_bool(&item, "starred"))
                    .attachments(
                        item.get("attachments").and_then(Value::as_u64).unwrap_or(0) as usize
                    );
                if let Some(snip) = obj_str(&item, &["content", "snippet"]) {
                    mail = mail.snippet(snip);
                }
                mails.push(mail);
            }
            let selected: Vec<String> = view_state
                .value(&state_key)
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect()
                })
                .unwrap_or(selected_init);
            let (v1, sk, nt1) = (view.clone(), state_key.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            MailList::new(eid, mails)
                .disabled(disabled)
                .selected(selected)
                .on_select(move |keys, _, cx| {
                    let vals: Vec<String> = keys.iter().map(|s| s.to_string()).collect();
                    emit_event(&v1, &sk, &nt1, "change", json!(vals), cx);
                })
                .on_star(move |key, starred, _, cx| {
                    emit_event(
                        &v2,
                        &nid2,
                        &nt2,
                        "ely:action",
                        json!({ "star": key.as_ref(), "starred": starred }),
                        cx,
                    );
                })
                .into_any_element()
        }
        "mail/MailReader" => {
            let disabled = prop_disabled(node);
            let subject = prop_str(node, "subject")
                .unwrap_or_else(|| non_empty_or(&best_title(node), "Message"));
            let from = Contact::new(
                prop_str(node, "from")
                    .or_else(|| prop_str(node, "author"))
                    .unwrap_or_else(|| "Sender".into()),
                prop_str(node, "email").unwrap_or_else(|| "sender@example.com".into()),
            );
            let mut msg = MailMessage::new(
                prop_str(node, "value").unwrap_or_else(|| "msg-1".into()),
                from,
                Timestamp::UNIX_EPOCH,
            );
            if let Some(to) = prop_str(node, "to").filter(|s| !s.trim().is_empty()) {
                msg = msg.to([Contact::new(to.clone(), to)]);
            }
            if let Some(cc) = prop_str(node, "cc").filter(|s| !s.trim().is_empty()) {
                msg = msg.cc([Contact::new(cc.clone(), cc)]);
            }
            for f in arr_objs(node, "files") {
                let name = obj_str(&f, &["name", "label"]).unwrap_or_else(|| "file".into());
                let bytes = f.get("bytes").and_then(Value::as_u64).unwrap_or(1024);
                msg = msg.file(name, bytes);
            }
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            let (v3, nid3, nt3) = (view.clone(), nid.clone(), ntype.clone());
            let mut reader = MailReader::new(eid, subject, msg)
                .disabled(disabled)
                .on_reply(move |key, _, cx| {
                    emit_event(
                        &v1,
                        &nid1,
                        &nt1,
                        "ely:action",
                        json!({ "reply": key.as_ref() }),
                        cx,
                    );
                })
                .on_reply_all(move |key, _, cx| {
                    emit_event(
                        &v2,
                        &nid2,
                        &nt2,
                        "ely:action",
                        json!({ "replyAll": key.as_ref() }),
                        cx,
                    );
                })
                .on_forward(move |key, _, cx| {
                    emit_event(
                        &v3,
                        &nid3,
                        &nt3,
                        "ely:action",
                        json!({ "forward": key.as_ref() }),
                        cx,
                    );
                });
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
            if !paras.is_empty() {
                for p in paras {
                    reader = reader.child(Paragraph::new(p));
                }
            } else if let Some(body) = best_body(node) {
                reader = reader.child(Paragraph::new(body));
            }
            reader.into_any_element()
        }
        "mail/MailThreadView" => {
            let disabled = prop_disabled(node);
            let subject = prop_str(node, "subject")
                .unwrap_or_else(|| non_empty_or(&best_title(node), "Thread"));
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            let mut tv = MailThreadView::new(eid, subject)
                .disabled(disabled)
                .on_reply(move |key, _, cx| {
                    emit_event(
                        &v1,
                        &nid1,
                        &nt1,
                        "ely:action",
                        json!({ "reply": key.as_ref() }),
                        cx,
                    );
                })
                .on_forward(move |key, _, cx| {
                    emit_event(
                        &v2,
                        &nid2,
                        &nt2,
                        "ely:action",
                        json!({ "forward": key.as_ref() }),
                        cx,
                    );
                });
            let mut seen_keys = BTreeSet::new();
            let mut count = 0usize;
            for (ix, item) in extract_item_objects(node).into_iter().enumerate() {
                let key =
                    obj_str(&item, &["value", "id", "key"]).unwrap_or_else(|| format!("m-{ix}"));
                if !seen_keys.insert(key.clone()) {
                    continue;
                }
                let from = Contact::new(
                    obj_str(&item, &["label", "author"]).unwrap_or_else(|| "Sender".into()),
                    obj_str(&item, &["email"]).unwrap_or_else(|| "sender@example.com".into()),
                );
                let body = obj_str(&item, &["content", "text"]).unwrap_or_default();
                let mut msg = MailMessage::new(key, from, Timestamp::UNIX_EPOCH);
                if let Some(snip) = obj_str(&item, &["snippet"]) {
                    msg = msg.snippet(snip);
                }
                tv = tv.message(msg, Paragraph::new(body));
                count += 1;
            }
            if count == 0 {
                let msg = MailMessage::new(
                    "m-0",
                    Contact::new("Sender", "sender@example.com"),
                    Timestamp::UNIX_EPOCH,
                );
                tv = tv.message(msg, Paragraph::new(best_body(node).unwrap_or_default()));
            }
            tv.into_any_element()
        }
        "mail/MailboxList" => {
            let disabled = prop_disabled(node);
            let mut seen_sections = BTreeSet::new();
            let mut seen_keys = BTreeSet::new();
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            let mut list = MailboxList::new(eid)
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
                let boxes: Vec<Mailbox> = sec
                    .get("items")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_object)
                            .enumerate()
                            .filter_map(|(bix, b)| {
                                let key = obj_str(b, &["value", "id"])
                                    .unwrap_or_else(|| format!("box-{six}-{bix}"));
                                if !seen_keys.insert(key.clone()) {
                                    return None;
                                }
                                let name =
                                    obj_str(b, &["label", "name"]).unwrap_or_else(|| key.clone());
                                let unread =
                                    b.get("unread").and_then(Value::as_u64).unwrap_or(0) as u32;
                                let mb = if let Some(hue) = b.get("hue").and_then(Value::as_u64) {
                                    Mailbox::label(key, name, hue as usize)
                                } else {
                                    let icon = match key.as_str() {
                                        "starred" => IconName::Star,
                                        "snoozed" => IconName::Clock,
                                        "sent" => IconName::Send,
                                        "drafts" => IconName::File,
                                        "archive" => IconName::Archive,
                                        "trash" => IconName::Trash2,
                                        _ => IconName::Inbox,
                                    };
                                    Mailbox::new(key, name, icon)
                                };
                                Some(mb.unread(unread))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if !boxes.is_empty() {
                    list = list.section(title, boxes);
                    added_sections += 1;
                }
            }
            if added_sections == 0 {
                let boxes: Vec<Mailbox> = extract_item_objects(node)
                    .into_iter()
                    .enumerate()
                    .filter_map(|(ix, b)| {
                        let key =
                            obj_str(&b, &["value", "id"]).unwrap_or_else(|| format!("box-{ix}"));
                        if !seen_keys.insert(key.clone()) {
                            return None;
                        }
                        let name = obj_str(&b, &["label", "name"]).unwrap_or_else(|| key.clone());
                        Some(Mailbox::new(key, name, IconName::Inbox))
                    })
                    .collect();
                if !boxes.is_empty() {
                    list = list.section("Mailboxes", boxes);
                } else {
                    list = list.section(
                        "Mailboxes",
                        [Mailbox::new("inbox", "Inbox", IconName::Inbox)],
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
        "mail/ScheduleSend" => {
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, sk, nt2) = (view.clone(), state_key.clone(), ntype.clone());
            ScheduleSend::new(eid)
                .disabled(prop_disabled(node))
                .on_send(move |_, cx| {
                    emit_event(&v1, &nid1, &nt1, "ely:action", json!("send"), cx);
                })
                .on_schedule(move |at, _, cx| {
                    emit_event(&v2, &sk, &nt2, "change", json!(at.to_string()), cx);
                })
                .into_any_element()
        }
        "mail/SignatureEditor" => {
            let text = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_default();
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            SignatureEditor::new(eid, text)
                .on_change(move |val, _, cx| {
                    emit_event(&v, &sk, &nt, "change", json!(val.to_string()), cx);
                })
                .into_any_element()
        }
        "mail/SnoozePicker" => {
            let disabled = prop_disabled(node);
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            SnoozePicker::new(eid)
                .disabled(disabled)
                .on_snooze(move |at, _, cx| {
                    emit_event(&v, &sk, &nt, "change", json!(at.to_string()), cx);
                })
                .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
