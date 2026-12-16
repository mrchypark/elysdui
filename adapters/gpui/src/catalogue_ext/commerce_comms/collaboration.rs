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
        "collab/Annotation"
            | "collab/CommentSidebar"
            | "collab/CommentThread"
            | "collab/PresenceAvatars"
            | "collab/ShareDialog"
            | "collab/SuggestionMode"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();

    let el: AnyElement = match kind {
        // ---- collab ----
        "collab/Annotation" => {
            let mut text = String::new();
            let mut annotations = Vec::new();
            for part in arr_objs(node, "annotationParts") {
                let seg = obj_str(&part, &["text"]).unwrap_or_default();
                if seg.is_empty() {
                    continue;
                }
                let start = text.len();
                text.push_str(&seg);
                let end = text.len();
                if let Some(author_name) = obj_str(&part, &["author"]) {
                    let hue = part.get("hue").and_then(Value::as_u64).unwrap_or(0) as usize;
                    let key = obj_str(&part, &["id"]).unwrap_or_else(|| author_name.clone());
                    annotations.push(Annotation {
                        range: start..end,
                        author: Peer::new(key, author_name, hue),
                        note: obj_str(&part, &["note"]).map(Into::into),
                    });
                }
            }
            if text.is_empty() {
                text = best_body(node).unwrap_or_else(|| "Annotated text".into());
            }
            let picked = view_state
                .value(&state_key)
                .and_then(value_to_f64)
                .filter(|v| v.is_finite() && *v >= 0.0)
                .map(|v| v as usize);
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            AnnotatedText::new(eid, text, annotations)
                .picked(picked, move |ix, _, cx| {
                    emit_event(&v, &sk, &nt, "change", json!(ix), cx);
                })
                .into_any_element()
        }
        "collab/CommentSidebar" | "collab/CommentThread" => {
            let disabled = prop_disabled(node);
            let threads: Vec<Thread> = arr_objs(node, "threads")
                .into_iter()
                .enumerate()
                .filter_map(|(tix, t)| {
                    let key: SharedString = obj_str(&t, &["id", "key", "value"])
                        .unwrap_or_else(|| format!("thread-{tix}"))
                        .into();
                    let comments: Vec<Comment> = t
                        .get("comments")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(Value::as_object)
                                .enumerate()
                                .map(|(cix, c)| {
                                    let author_name =
                                        obj_str(c, &["author"]).unwrap_or_else(|| "User".into());
                                    let hue =
                                        c.get("hue").and_then(Value::as_u64).unwrap_or(0) as usize;
                                    let reactions = c
                                        .get("reactions")
                                        .and_then(Value::as_array)
                                        .map(|rs| {
                                            rs.iter()
                                                .filter_map(Value::as_object)
                                                .map(|r| Reaction {
                                                    emoji: obj_str(r, &["emoji", "value"])
                                                        .unwrap_or_else(|| "👍".into())
                                                        .into(),
                                                    count: r
                                                        .get("count")
                                                        .and_then(Value::as_u64)
                                                        .unwrap_or(1)
                                                        as usize,
                                                    mine: obj_bool(r, "mine"),
                                                })
                                                .collect()
                                        })
                                        .unwrap_or_default();
                                    Comment {
                                        author: Peer::new(
                                            obj_str(c, &["id"])
                                                .unwrap_or_else(|| format!("p-{tix}-{cix}")),
                                            author_name,
                                            hue,
                                        ),
                                        at: parse_timestamp(obj_str(c, &["at"]).as_deref()),
                                        body: obj_str(c, &["text", "body", "content"])
                                            .unwrap_or_default()
                                            .into(),
                                        reactions,
                                    }
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if comments.is_empty() {
                        None
                    } else {
                        Some(Thread {
                            key,
                            quote: obj_str(&t, &["quote"]).map(Into::into),
                            comments,
                            resolved: obj_bool(&t, "resolved"),
                        })
                    }
                })
                .collect();
            let reply_field = keyed_text_input(
                &eid,
                "comment-reply",
                "Reply",
                "Reply",
                "",
                disabled,
                false,
                window,
                cx,
            );
            if kind == "collab/CommentThread" {
                let thread = threads.into_iter().next().unwrap_or_else(|| Thread {
                    key: "thread-0".into(),
                    quote: None,
                    comments: vec![Comment {
                        author: Peer::new("user", "User", 0),
                        at: Timestamp::UNIX_EPOCH,
                        body: best_body(node).unwrap_or_else(|| "Comment".into()).into(),
                        reactions: Vec::new(),
                    }],
                    resolved: false,
                });
                let (v1, nid1, nt1, rf) = (
                    view.clone(),
                    nid.clone(),
                    ntype.clone(),
                    reply_field.clone(),
                );
                let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
                let (v3, nid3, nt3) = (view.clone(), nid.clone(), ntype.clone());
                CommentThread::new(eid, thread)
                    .disabled(disabled)
                    .reply(&reply_field, move |_, cx| {
                        let text = rf.read(cx).text().to_owned();
                        emit_event(&v1, &nid1, &nt1, "ely:action", json!({ "reply": text }), cx);
                    })
                    .on_resolve(move |resolved, _, cx| {
                        emit_event(
                            &v2,
                            &nid2,
                            &nt2,
                            "ely:action",
                            json!({ "resolved": resolved }),
                            cx,
                        );
                    })
                    .on_react(move |ix, emoji, _, cx| {
                        emit_event(
                            &v3,
                            &nid3,
                            &nt3,
                            "ely:action",
                            json!({ "index": ix, "emoji": emoji.as_ref() }),
                            cx,
                        );
                    })
                    .into_any_element()
            } else {
                let active = view_state
                    .value(&state_key)
                    .and_then(Value::as_str)
                    .map(SharedString::from)
                    .or_else(|| prop_str(node, "activeThread").map(SharedString::from));
                let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
                let (v1, nid1, nt1, rf) = (
                    view.clone(),
                    nid.clone(),
                    ntype.clone(),
                    reply_field.clone(),
                );
                let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
                let (v3, nid3, nt3) = (view.clone(), nid.clone(), ntype.clone());
                CommentSidebar::new(eid, threads)
                    .disabled(disabled)
                    .active(active, move |key, _, cx| {
                        emit_event(&v, &sk, &nt, "change", json!(key.to_string()), cx);
                    })
                    .reply(&reply_field, move |_, cx| {
                        let text = rf.read(cx).text().to_owned();
                        emit_event(&v1, &nid1, &nt1, "ely:action", json!({ "reply": text }), cx);
                    })
                    .on_resolve(move |key, resolved, _, cx| {
                        emit_event(
                            &v2,
                            &nid2,
                            &nt2,
                            "ely:action",
                            json!({ "thread": key.as_ref(), "resolved": resolved }),
                            cx,
                        );
                    })
                    .on_react(move |key, ix, emoji, _, cx| {
                        emit_event(
                            &v3,
                            &nid3,
                            &nt3,
                            "ely:action",
                            json!({ "thread": key.as_ref(), "index": ix, "emoji": emoji.as_ref() }),
                            cx,
                        );
                    })
                    .into_any_element()
            }
        }
        "collab/PresenceAvatars" => {
            let peers: Vec<Peer> = arr_objs(node, "people")
                .into_iter()
                .enumerate()
                .map(|(ix, p)| {
                    let mut peer = Peer::new(
                        obj_str(&p, &["id", "key", "value"])
                            .unwrap_or_else(|| format!("peer-{ix}")),
                        obj_str(&p, &["name", "label"]).unwrap_or_else(|| "User".into()),
                        p.get("hue").and_then(Value::as_u64).unwrap_or(ix as u64) as usize,
                    );
                    peer.place = obj_str(&p, &["status", "place"]).map(Into::into);
                    peer
                })
                .collect();
            let max = prop_f64(node, "max")
                .filter(|v| v.is_finite() && *v >= 1.0)
                .map(|v| v as usize)
                .unwrap_or(4)
                .max(1);
            let following = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(SharedString::from);
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            PresenceAvatars::new(eid, peers)
                .max(max)
                .follow(following, move |key, _, cx| {
                    emit_event(&v, &sk, &nt, "change", json!(key.to_string()), cx);
                })
                .into_any_element()
        }
        "collab/ShareDialog" => {
            let title = prop_str(node, "documentTitle")
                .unwrap_or_else(|| non_empty_or(&best_title(node), "Document"));
            let open = dialog_open(view_state, &state_key, node);
            let label = non_empty_or(&best_label(node), &format!("Share “{title}”"));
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
                let emails: Vec<String> = arr_objs(node, "invitees")
                    .into_iter()
                    .filter_map(|i| obj_str(&i, &["email"]))
                    .collect();
                let members: Vec<CollabMember> = arr_objs(node, "members")
                    .into_iter()
                    .map(|m| CollabMember {
                        name: obj_str(&m, &["name", "label"])
                            .unwrap_or_else(|| "Member".into())
                            .into(),
                        email: obj_str(&m, &["email"]).unwrap_or_default().into(),
                        picture: None,
                        role: parse_collab_role(obj_str(&m, &["role"]).as_deref()),
                        owner: obj_bool(&m, "owner"),
                    })
                    .collect();
                let share_url =
                    prop_str(node, "shareURL").unwrap_or_else(|| "https://example.com".into());
                let anyone = match prop_str(node, "linkAccess")
                    .map(|s| s.to_ascii_lowercase())
                    .as_deref()
                {
                    Some("restricted") | None => None,
                    Some(r) => Some(parse_collab_role(Some(r))),
                };
                let (v_close, sk_c, nid_c, nt_c) =
                    (view.clone(), state_key.clone(), nid.clone(), ntype.clone());
                let (v_ic, nid_ic, nt_ic) = (view.clone(), nid.clone(), ntype.clone());
                let (v_ii, nid_ii, nt_ii) = (view.clone(), nid.clone(), ntype.clone());
                let (v_ar, nid_ar, nt_ar) = (view.clone(), nid.clone(), ntype.clone());
                let (v_ax, nid_ax, nt_ax) = (view.clone(), nid.clone(), ntype.clone());
                let (v_la, nid_la, nt_la) = (view.clone(), nid.clone(), ntype.clone());
                stack = stack.child(
                    ShareDialog::new(gpui::ElementId::from(eid.clone()), title, move |_, cx| {
                        close_dialog_and_emit(&v_close, &sk_c, &nid_c, &nt_c, json!("close"), cx);
                    })
                    .invite(InviteInput::new(
                        (gpui::ElementId::from(eid.clone()), "invite"),
                        emails,
                        move |list, _, cx| {
                            let vals: Vec<String> = list.iter().map(|s| s.to_string()).collect();
                            emit_event(&v_ic, &nid_ic, &nt_ic, "change", json!(vals), cx);
                        },
                        move |_, cx| {
                            emit_event(&v_ii, &nid_ii, &nt_ii, "ely:action", json!("invite"), cx);
                        },
                    ))
                    .access(
                        AccessList::new((gpui::ElementId::from(eid.clone()), "access"), members)
                            .on_role(move |ix, role, _, cx| {
                                emit_event(
                                    &v_ar,
                                    &nid_ar,
                                    &nt_ar,
                                    "change",
                                    json!({ "memberIndex": ix, "role": collab_role_str(role) }),
                                    cx,
                                );
                            })
                            .on_remove(move |ix, _, cx| {
                                emit_event(
                                    &v_ax,
                                    &nid_ax,
                                    &nt_ax,
                                    "ely:action",
                                    json!({ "removeMember": ix }),
                                    cx,
                                );
                            }),
                    )
                    .link(LinkAccess::new(
                        (gpui::ElementId::from(eid), "link"),
                        share_url,
                        anyone,
                        move |role, _, cx| {
                            emit_event(
                                &v_la,
                                &nid_la,
                                &nt_la,
                                "change",
                                json!(role.map(collab_role_str)),
                                cx,
                            );
                        },
                    )),
                );
            }
            stack.into_any_element()
        }
        "collab/SuggestionMode" => {
            let raw = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "mode"));
            let mode = match raw.map(|s| s.to_ascii_lowercase()).as_deref() {
                Some("editing") => EditMode::Editing,
                Some("viewing") => EditMode::Viewing,
                _ => EditMode::Suggesting,
            };
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            SuggestionMode::new(eid, mode, move |next, _, cx| {
                let val = match next {
                    EditMode::Editing => "editing",
                    EditMode::Suggesting => "suggesting",
                    EditMode::Viewing => "viewing",
                };
                emit_event(&v, &sk, &nt, "change", json!(val), cx);
            })
            .disabled(prop_disabled(node))
            .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
