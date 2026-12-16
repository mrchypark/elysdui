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
        "buttons/ShortcutHint"
            | "buttons/Sizes"
            | "buttons/With icons"
            | "calendar/MiniCalendar"
            | "canvas/NodeEditor"
            | "chat/FolderList"
            | "chat/MathBlock"
            | "chat/ModelSelector"
            | "chat/PromptLibrary"
            | "chat/TemperatureSlider"
            | "collab/ActivityLog"
            | "collab/CommentBubble"
    ) {
        return None;
    }
    let disabled = prop_disabled(node);
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();
    let id = gpui::ElementId::from(eid.clone());

    let el: AnyElement = match kind {
        // ---------------- buttons ----------------
        "buttons/ShortcutHint" => {
            let items = extract_item_objects(node);
            let mut row = h_stack().flex_wrap().gap_2();
            if items.is_empty() {
                let lbl = non_empty_or(&best_label(node), "Action");
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                row = row.child(
                    Button::new((id, "btn"), lbl)
                        .variant(button_variant(prop_str(node, "buttonVariant").as_deref()))
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            emit_event(&v1, &sk1, &nt1, "click", json!("action"), cx);
                        }),
                );
            } else {
                for (ix, it) in items.iter().enumerate() {
                    let lbl = obj_str(it, &["label", "title"])
                        .unwrap_or_else(|| format!("Action {}", ix + 1));
                    let val = obj_str(it, &["value", "action"]).unwrap_or_else(|| lbl.clone());
                    let sc = obj_str(it, &["shortcut", "shortcutKeys"]);
                    let var = button_variant(obj_str(it, &["buttonVariant"]).as_deref());
                    let v1 = view.clone();
                    let sk1 = sk.clone();
                    let nt1 = ntype.clone();
                    let mut item_row = h_stack().items_center().gap_1().child(
                        Button::new(SharedString::from(format!("{eid}-sc-{ix}")), lbl)
                            .variant(var)
                            .disabled(disabled || obj_bool(it, "disabled"))
                            .on_click(move |_, _, cx| {
                                emit_event(&v1, &sk1, &nt1, "click", json!(val), cx);
                            }),
                    );
                    if let Some(sc_text) = sc.filter(|s| !s.is_empty()) {
                        item_row = item_row.child(KbdCombo::new(&sc_text));
                    }
                    row = row.child(item_row);
                }
            }
            row.into_any_element()
        }

        "buttons/Sizes" => {
            let items = extract_item_objects(node);
            let mut row = h_stack().flex_wrap().items_center().gap_2();
            if items.is_empty() {
                for (sz, lbl) in [
                    (ControlSize::Sm, "Small"),
                    (ControlSize::Md, "Medium"),
                    (ControlSize::Lg, "Large"),
                ] {
                    let v1 = view.clone();
                    let sk1 = sk.clone();
                    let nt1 = ntype.clone();
                    row = row.child(
                        Button::new(SharedString::from(format!("{eid}-sz-{lbl}")), lbl)
                            .size(sz)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                emit_event(&v1, &sk1, &nt1, "click", json!(lbl), cx);
                            }),
                    );
                }
            } else {
                for (ix, it) in items.iter().enumerate() {
                    let lbl = obj_str(it, &["label"]).unwrap_or_else(|| format!("Size {}", ix + 1));
                    let val = obj_str(it, &["value"]).unwrap_or_else(|| lbl.clone());
                    let sz = match obj_str(it, &["size"]).unwrap_or_default().as_str() {
                        "sm" => ControlSize::Sm,
                        "lg" => ControlSize::Lg,
                        _ => ControlSize::Md,
                    };
                    let var = button_variant(
                        obj_str(it, &["buttonVariant"])
                            .or_else(|| prop_str(node, "buttonVariant"))
                            .as_deref(),
                    );
                    let v1 = view.clone();
                    let sk1 = sk.clone();
                    let nt1 = ntype.clone();
                    row = row.child(
                        Button::new(SharedString::from(format!("{eid}-sz-{ix}")), lbl)
                            .variant(var)
                            .size(sz)
                            .disabled(disabled || obj_bool(it, "disabled"))
                            .on_click(move |_, _, cx| {
                                emit_event(&v1, &sk1, &nt1, "click", json!(val), cx);
                            }),
                    );
                }
            }
            row.into_any_element()
        }

        "buttons/With icons" => {
            let items = extract_item_objects(node);
            let mut row = h_stack().flex_wrap().gap_2();
            if items.is_empty() {
                let lbl = non_empty_or(&best_label(node), "Action");
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                row = row.child(
                    Button::new((id, "ic-btn"), lbl)
                        .icon(IconName::Sparkles)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            emit_event(&v1, &sk1, &nt1, "click", json!("action"), cx);
                        }),
                );
            } else {
                for (ix, it) in items.iter().enumerate() {
                    let lbl =
                        obj_str(it, &["label"]).unwrap_or_else(|| format!("Action {}", ix + 1));
                    let val = obj_str(it, &["value"]).unwrap_or_else(|| lbl.clone());
                    let icon = icon_by_name(
                        obj_str(it, &["icon"]).as_deref(),
                        match val.as_str() {
                            "new" => IconName::Plus,
                            "share" => IconName::Share2,
                            "sort" => IconName::ChevronsUpDown,
                            "delete" => IconName::Trash2,
                            _ => IconName::Circle,
                        },
                    );
                    let var = button_variant(
                        obj_str(it, &["buttonVariant"])
                            .or_else(|| prop_str(node, "buttonVariant"))
                            .as_deref(),
                    );
                    let v1 = view.clone();
                    let sk1 = sk.clone();
                    let nt1 = ntype.clone();
                    row = row.child(
                        Button::new(SharedString::from(format!("{eid}-wi-{ix}")), lbl)
                            .variant(var)
                            .icon(icon)
                            .disabled(disabled || obj_bool(it, "disabled"))
                            .on_click(move |_, _, cx| {
                                emit_event(&v1, &sk1, &nt1, "click", json!(val), cx);
                            }),
                    );
                }
            }
            row.into_any_element()
        }

        // ---------------- calendar ----------------
        "calendar/MiniCalendar" => {
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut cal = Calendar::new(id)
                .disabled(disabled)
                .on_pick(move |d, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(d.to_string()), cx);
                });
            let selected = view_state
                .value(&sk)
                .and_then(Value::as_str)
                .and_then(|s| parse_date(Some(s)))
                .or_else(|| parse_date(prop_str(node, "date").as_deref()));
            if let Some(d) = selected {
                cal = cal.selected(d);
            }
            if let Some(t) = parse_date(prop_str(node, "today").as_deref()) {
                cal = cal.today(t);
            }
            cal.into_any_element()
        }

        // ---------------- canvas ----------------
        "canvas/NodeEditor" => {
            let scene = node.props.get("canvasScene").and_then(Value::as_object);
            let raw_nodes = scene
                .and_then(|s| s.get("nodes"))
                .and_then(Value::as_array)
                .or_else(|| node.props.get("nodes").and_then(Value::as_array))
                .cloned()
                .unwrap_or_default();
            let raw_links = scene
                .and_then(|s| s.get("links"))
                .and_then(Value::as_array)
                .or_else(|| node.props.get("edges").and_then(Value::as_array))
                .cloned()
                .unwrap_or_default();
            let mut nodes: Vec<Node> = raw_nodes
                .iter()
                .enumerate()
                .filter_map(|(ix, v)| {
                    let obj = v.as_object()?;
                    let key = obj_str(obj, &["id", "key"]).unwrap_or_else(|| format!("n-{ix}"));
                    let title =
                        obj_str(obj, &["name", "label", "title"]).unwrap_or_else(|| key.clone());
                    let x = finite_or(obj_f64(obj, "x").unwrap_or(20.0 + ix as f64 * 220.0), 20.0)
                        as f32;
                    let y = finite_or(obj_f64(obj, "y").unwrap_or(40.0), 40.0) as f32;
                    let mut n = Node::new(key, title, (x, y));
                    if let Some(inputs) = obj.get("inputs").and_then(Value::as_array) {
                        for (pix, p) in inputs.iter().filter_map(Value::as_object).enumerate() {
                            let pk =
                                obj_str(p, &["id", "key"]).unwrap_or_else(|| format!("in-{pix}"));
                            let pn = obj_str(p, &["name", "label"]).unwrap_or_else(|| pk.clone());
                            let pkind =
                                obj_str(p, &["kind", "type"]).unwrap_or_else(|| "any".into());
                            n = n.input(Port::new(pk, pn, pkind));
                        }
                    }
                    if let Some(outputs) = obj.get("outputs").and_then(Value::as_array) {
                        for (pix, p) in outputs.iter().filter_map(Value::as_object).enumerate() {
                            let pk =
                                obj_str(p, &["id", "key"]).unwrap_or_else(|| format!("out-{pix}"));
                            let pn = obj_str(p, &["name", "label"]).unwrap_or_else(|| pk.clone());
                            let pkind =
                                obj_str(p, &["kind", "type"]).unwrap_or_else(|| "any".into());
                            n = n.output(Port::new(pk, pn, pkind));
                        }
                    }
                    Some(n)
                })
                .collect();
            if nodes.is_empty() {
                nodes.push(
                    Node::new("n0", non_empty_or(&best_title(node), "Node"), (24.0, 24.0))
                        .output(Port::new("out", "Out", "any")),
                );
            }
            let edges: Vec<Edge> = raw_links
                .iter()
                .filter_map(|v| {
                    let obj = v.as_object()?;
                    let from = obj_str(obj, &["from", "source"])?;
                    let from_port =
                        obj_str(obj, &["fromPort", "sourcePort"]).unwrap_or_else(|| "out".into());
                    let to = obj_str(obj, &["to", "target"])?;
                    let to_port =
                        obj_str(obj, &["toPort", "targetPort"]).unwrap_or_else(|| "in".into());
                    Some(Edge::new((from, from_port), (to, to_port)))
                })
                .collect();
            let view_obj = scene.and_then(|s| s.get("view")).and_then(Value::as_object);
            let vx = finite_or(view_obj.and_then(|v| obj_f64(v, "x")).unwrap_or(0.0), 0.0) as f32;
            let vy = finite_or(view_obj.and_then(|v| obj_f64(v, "y")).unwrap_or(0.0), 0.0) as f32;
            let vz = finite_or(
                view_obj
                    .and_then(|v| obj_f64(v, "zoom"))
                    .or_else(|| prop_f64(node, "zoom"))
                    .unwrap_or(1.0),
                1.0,
            )
            .clamp(0.1, 8.0) as f32;
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let v2 = view.clone();
            let sk2 = sk.clone();
            let nt2 = ntype.clone();
            div()
                .w_full()
                .h(px(260.))
                .child(
                    NodeGraph::new(id, Viewport::new(vx, vy, vz), nodes, edges)
                        .on_select(move |keys, _, cx| {
                            let vals: Vec<Value> =
                                keys.iter().map(|k| json!(k.to_string())).collect();
                            emit_event(&v1, &sk1, &nt1, "change", Value::Array(vals), cx);
                        })
                        .on_connect(move |edge, _, cx| {
                            emit_event(
                                &v2,
                                &sk2,
                                &nt2,
                                "ely:action",
                                json!({
                                    "from": edge.from.0.to_string(),
                                    "to": edge.to.0.to_string()
                                }),
                                cx,
                            );
                        }),
                )
                .into_any_element()
        }

        // ---------------- chat ----------------
        "chat/FolderList" => {
            let mut tree_nodes = parse_tree_nodes(
                node.props
                    .get("items")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            );
            if tree_nodes.is_empty() {
                tree_nodes.push(TreeNode::new(
                    "folder-0",
                    non_empty_or(&best_label(node), "Folders"),
                ));
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let tree = Tree::new((id.clone(), "folders"), tree_nodes)
                .disabled(disabled)
                .on_select(move |keys, _, cx| {
                    let vals: Vec<Value> = keys.iter().map(|k| json!(k.to_string())).collect();
                    emit_event(&v1, &sk1, &nt1, "change", Value::Array(vals), cx);
                });
            let files: Vec<(String, u64)> = arr_objs(node, "files")
                .into_iter()
                .enumerate()
                .map(|(ix, f)| {
                    let name =
                        obj_str(&f, &["name", "label"]).unwrap_or_else(|| format!("file-{ix}"));
                    let sz = obj_str(&f, &["content", "size"])
                        .map(|s| parse_bytes(&s))
                        .unwrap_or(1024);
                    (name, sz)
                })
                .collect();
            if files.is_empty() {
                tree.into_any_element()
            } else {
                let cap = prop_str(node, "capacity")
                    .map(|c| parse_bytes(&c))
                    .unwrap_or(2_000_000)
                    .max(1);
                let v2 = view.clone();
                let sk2 = sk.clone();
                let nt2 = ntype.clone();
                let kp = ProjectKnowledgePanel::new((id, "knowledge"), files, cap)
                    .disabled(disabled)
                    .on_add(move |_, cx| {
                        emit_event(&v2, &sk2, &nt2, "ely:action", json!("add-file"), cx);
                    });
                v_stack().gap_3().child(tree).child(kp).into_any_element()
            }
        }

        "chat/MathBlock" => {
            let formula = prop_str(node, "formula")
                .filter(|s| !s.trim().is_empty())
                .or_else(|| prop_str(node, "value"))
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "c' = c + t(1 - c)".into());
            let title = non_empty_or(&best_label(node), "Formula");
            let rendered = match Latex::parse(&formula) {
                Ok(l) => l.size(TextSize::Lg).into_any_element(),
                Err(_) => Code::new(formula).into_any_element(),
            };
            Card::new()
                .header(CardHeader::new(title))
                .child(div().p_3().child(rendered))
                .into_any_element()
        }

        "chat/ModelSelector" => {
            let mut choices = extract_choices(node);
            if choices.is_empty() {
                choices.push(Choice::new(
                    "default",
                    non_empty_or(&prop_str(node, "currentLabel").unwrap_or_default(), "Model"),
                ));
            }
            let current = view_state
                .value(&sk)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_else(|| choices[0].value.to_string());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let sel = Select::new((id.clone(), "model"), choices)
                .selected(current)
                .disabled(disabled)
                .on_change(move |val, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(val.to_string()), cx);
                });
            let modes: Vec<Choice> = arr_objs(node, "modes")
                .into_iter()
                .enumerate()
                .map(|(ix, m)| {
                    let lbl = obj_str(&m, &["label"]).unwrap_or_else(|| format!("Mode {}", ix + 1));
                    let val = obj_str(&m, &["value"]).unwrap_or_else(|| lbl.clone());
                    Choice::new(val, lbl)
                })
                .collect();
            let mut out = v_stack().gap_2().child(sel);
            if !modes.is_empty() {
                let m_val = modes[0].value.clone();
                let v2 = view.clone();
                let sk2 = sk.clone();
                let nt2 = ntype.clone();
                let mut seg = SegmentedControl::new((id, "modes"), m_val).disabled(disabled);
                for ch in modes {
                    seg = seg.segment(ch.value, ch.label, None);
                }
                out = out.child(seg.on_change(move |val, _, cx| {
                    emit_event(&v2, &sk2, &nt2, "change", json!(val.to_string()), cx);
                }));
            }
            if let Some(note) = prop_str(node, "modelNote").filter(|s| !s.is_empty()) {
                out = out.child(Caption::new(note));
            }
            out.into_any_element()
        }

        "chat/PromptLibrary" => {
            let templates = arr_objs(node, "templates");
            let prompts: Vec<(String, IconName)> = if templates.is_empty() {
                vec![(
                    best_body(node).unwrap_or_else(|| "Summarize this workspace".into()),
                    IconName::Sparkles,
                )]
            } else {
                templates
                    .iter()
                    .enumerate()
                    .map(|(ix, t)| {
                        let lbl = obj_str(t, &["title", "label", "category"])
                            .unwrap_or_else(|| format!("Prompt {}", ix + 1));
                        (lbl, IconName::Sparkles)
                    })
                    .collect()
            };
            let contents: Vec<String> = templates
                .iter()
                .map(|t| obj_str(t, &["content", "value", "title"]).unwrap_or_default())
                .collect();
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let chips = SuggestionChips::new((id, "chips"), prompts, move |ix, _, cx| {
                let chosen = contents
                    .get(ix)
                    .cloned()
                    .unwrap_or_else(|| format!("prompt-{ix}"));
                emit_event(&v1, &sk1, &nt1, "change", json!(chosen), cx);
            })
            .disabled(disabled);
            let ti = held_input(
                SharedString::from(format!("{eid}-prompt-in")),
                &best_body(node).unwrap_or_default(),
                &prop_str(node, "placeholder").unwrap_or_else(|| "Prompt".into()),
                Some((2, 4)),
                disabled,
                view_state,
                &sk,
                &ntype,
                window,
                cx,
                view,
            );
            v_stack()
                .w_full()
                .min_w_0()
                .gap_2()
                .child(div().w_full().min_w_0().child(chips))
                .child(Input::new(&ti))
                .into_any_element()
        }

        "chat/TemperatureSlider" => {
            let mut params: Vec<Parameter> = arr_objs(node, "parameters")
                .into_iter()
                .enumerate()
                .map(|(ix, p)| {
                    let key =
                        obj_str(&p, &["key", "name"]).unwrap_or_else(|| format!("param-{ix}"));
                    let label = obj_str(&p, &["label"]).unwrap_or_else(|| key.clone());
                    let min = finite_or(obj_f64(&p, "min").unwrap_or(0.0), 0.0);
                    let raw_max = finite_or(obj_f64(&p, "max").unwrap_or(2.0), 2.0);
                    let max = if raw_max > min { raw_max } else { min + 1.0 };
                    let step = obj_f64(&p, "step")
                        .filter(|s| s.is_finite() && *s > 0.0)
                        .unwrap_or(0.1);
                    let value = finite_or(obj_f64(&p, "value").unwrap_or((min + max) / 2.0), min)
                        .clamp(min, max);
                    Parameter {
                        key: key.into(),
                        label: label.into(),
                        value,
                        min,
                        max,
                        step,
                        hint: obj_str(&p, &["hint"]).map(Into::into),
                    }
                })
                .collect();
            if params.is_empty() {
                let min = finite_or(prop_f64(node, "min").unwrap_or(0.0), 0.0);
                let raw_max = finite_or(prop_f64(node, "max").unwrap_or(2.0), 2.0);
                let max = if raw_max > min { raw_max } else { min + 1.0 };
                let value = finite_or(prop_f64(node, "value").unwrap_or(0.7), 0.7).clamp(min, max);
                params.push(Parameter {
                    key: "temperature".into(),
                    label: non_empty_or(&best_label(node), "Temperature").into(),
                    value,
                    min,
                    max,
                    step: 0.1,
                    hint: None,
                });
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let panel =
                ParameterPanel::new((id.clone(), "params"), params, move |k, val, _, cx| {
                    emit_event(
                        &v1,
                        &sk1,
                        &nt1,
                        "change",
                        json!({ "key": k.to_string(), "value": val }),
                        cx,
                    );
                })
                .disabled(disabled);
            if let Some(sys) = prop_str(node, "systemPrompt") {
                let ti = held_input(
                    SharedString::from(format!("{eid}-sys")),
                    &sys,
                    "System instructions",
                    Some((2, 4)),
                    disabled,
                    view_state,
                    &sk,
                    &ntype,
                    window,
                    cx,
                    view,
                );
                let tok = prop_f64(node, "systemTokens").unwrap_or(32.0).max(0.0) as usize;
                let lim = prop_f64(node, "systemLimit").unwrap_or(2000.0).max(1.0) as usize;
                v_stack()
                    .gap_2()
                    .child(panel)
                    .child(SystemPromptEditor::new((id, "sys"), &ti, tok, lim).disabled(disabled))
                    .into_any_element()
            } else {
                panel.into_any_element()
            }
        }

        // ---------------- collab ----------------
        "collab/ActivityLog" => {
            let mut feed = ActivityFeed::new(id);
            let entries = arr_objs(node, "activities");
            for (ix, it) in entries.iter().enumerate() {
                let actor = obj_str(it, &["author", "actor"]).unwrap_or_else(|| "User".into());
                let verb = obj_str(it, &["action", "verb"]).unwrap_or_else(|| "updated".into());
                let at = parse_ts(obj_str(it, &["dateTime"]).as_deref());
                let mut act = Activity::new(format!("act-{ix}"), actor.clone(), verb, at).avatar(
                    Avatar::new(SharedString::from(format!("{eid}-av-{ix}")), actor)
                        .size(AvatarSize::Xs),
                );
                if let Some(obj) = obj_str(it, &["target", "object"]).filter(|s| !s.is_empty()) {
                    act = act.object(obj);
                }
                feed = feed.entry(act);
            }
            feed.into_any_element()
        }

        "collab/CommentBubble" => {
            let raw_threads = arr_objs(node, "threads");
            let first = raw_threads.first();
            let t_key = first
                .and_then(|t| obj_str(t, &["id", "key"]))
                .unwrap_or_else(|| "thread-0".into());
            let quote = first
                .and_then(|t| obj_str(t, &["quote"]))
                .or_else(|| prop_str(node, "passage"));
            let mut comments: Vec<Comment> = first
                .and_then(|t| t.get("comments"))
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_object)
                        .enumerate()
                        .map(|(cix, c)| {
                            let author_name =
                                obj_str(c, &["author"]).unwrap_or_else(|| "User".into());
                            let hue = c.get("hue").and_then(Value::as_u64).unwrap_or(0) as usize;
                            Comment {
                                author: Peer::new(
                                    obj_str(c, &["id"]).unwrap_or_else(|| format!("p-{cix}")),
                                    author_name,
                                    hue,
                                ),
                                at: parse_ts(obj_str(c, &["dateTime"]).as_deref()),
                                body: obj_str(c, &["text", "body"]).unwrap_or_default().into(),
                                reactions: Vec::<Reaction>::new(),
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            if comments.is_empty() {
                comments.push(Comment {
                    author: Peer::new("user", "User", 0),
                    at: Timestamp::UNIX_EPOCH,
                    body: best_body(node).unwrap_or_else(|| "Comment".into()).into(),
                    reactions: Vec::new(),
                });
            }
            let thread = Thread {
                key: t_key.into(),
                quote: quote.map(Into::into),
                comments,
                resolved: view_state.current_bool(&sk, node),
            };
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            CommentThread::new(id, thread)
                .active(true)
                .disabled(disabled)
                .on_resolve(move |res, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(res), cx);
                })
                .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
