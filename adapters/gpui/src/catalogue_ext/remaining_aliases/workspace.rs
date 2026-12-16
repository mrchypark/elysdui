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
        "debug/MemoryViewer"
            | "debug/PerformanceProfiler"
            | "devtools/QueryEditor"
            | "documents/Block types"
            | "documents/FocusMode"
            | "documents/OfficePreview"
            | "documents/PageTree"
            | "editor/InlineDiff"
            | "editor/WhitespaceRenderer"
            | "feedback/Result"
            | "files/DragDropFiles"
            | "files/FileContextMenu"
            | "files/RenameInline"
            | "files/StorageUsage"
    ) {
        return None;
    }
    let disabled = prop_disabled(node);
    let readonly = prop_bool(node, "readonly");
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();
    let id = gpui::ElementId::from(eid.clone());

    let el: AnyElement = match kind {
        // ---------------- debug ----------------
        "debug/MemoryViewer" => {
            let mut bytes: Vec<u8> = Vec::new();
            for row in arr_objs(node, "hexRows") {
                if let Some(cells) = row.get("cells").and_then(Value::as_array) {
                    for cell in cells.iter().filter_map(Value::as_object) {
                        if let Some(hx) = obj_str(cell, &["hex"])
                            && let Ok(b) = u8::from_str_radix(hx.trim(), 16)
                        {
                            bytes.push(b);
                        }
                    }
                }
            }
            if bytes.is_empty()
                && let Some(arr) = node.props.get("bytes").and_then(Value::as_array)
            {
                for v in arr {
                    if let Some(u) = v.as_u64() {
                        bytes.push((u & 0xff) as u8);
                    }
                }
            }
            if bytes.is_empty() {
                bytes = vec![0x45, 0x6c, 0x79, 0x20, 0x4d, 0x65, 0x6d, 0x00];
            }
            let max_base = u64::MAX.saturating_sub(bytes.len() as u64);
            let base = node
                .props
                .get("offset")
                .and_then(Value::as_u64)
                .unwrap_or(0x1000)
                .min(max_base);
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            HexViewer::new(id, bytes)
                .base(base)
                .on_select(move |ix, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(ix), cx);
                })
                .into_any_element()
        }

        "debug/PerformanceProfiler" => {
            let frames = arr_objs(node, "profileFrames");
            let mut root = ProfileFrame {
                name: "root".into(),
                own: 1,
                calls: Vec::new(),
            };
            if let Some(first) = frames.first() {
                root.name = obj_str(first, &["name"])
                    .unwrap_or_else(|| "main".into())
                    .into();
                root.own = first
                    .get("samples")
                    .and_then(Value::as_u64)
                    .unwrap_or(100)
                    .max(1);
                for child in frames.iter().skip(1) {
                    let cname = obj_str(child, &["name"]).unwrap_or_else(|| "frame".into());
                    let csamples = child
                        .get("samples")
                        .and_then(Value::as_u64)
                        .unwrap_or(10)
                        .max(1);
                    root.calls.push(ProfileFrame {
                        name: cname.into(),
                        own: csamples,
                        calls: Vec::new(),
                    });
                }
            }
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            Flamegraph::new(id, root)
                .on_focus(move |path, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(path), cx);
                })
                .into_any_element()
        }

        // ---------------- devtools ----------------
        "devtools/QueryEditor" => {
            let dt = node.props.get("devtools").and_then(Value::as_object);
            let sql_init = prop_str(node, "value").unwrap_or_else(|| "SELECT * FROM users;".into());
            let sql_in = held_input(
                SharedString::from(format!("{eid}-sql")),
                &sql_init,
                "SQL query",
                Some((2, 5)),
                disabled || readonly,
                view_state,
                &sk,
                &ntype,
                window,
                cx,
                view,
            );
            let search_in = held_input(
                SharedString::from(format!("{eid}-qsearch")),
                "",
                "Filter history",
                None,
                disabled,
                view_state,
                &format!("{sk}:search"),
                &ntype,
                window,
                cx,
                view,
            );
            let runs: Vec<QueryRun> = dt
                .and_then(|d| d.get("history"))
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .enumerate()
                        .filter_map(|(ix, v)| {
                            let obj = v.as_object()?;
                            let key = obj_str(obj, &["key"]).unwrap_or_else(|| format!("r-{ix}"));
                            let sql = obj_str(obj, &["sql"]).unwrap_or_default();
                            let at = parse_ts(obj_str(obj, &["at"]).as_deref());
                            let took_ms = obj.get("ms").and_then(Value::as_u64).unwrap_or(1) as u32;
                            let outcome = if let Some(err) = obj_str(obj, &["error"]) {
                                Outcome::Failed(err.into())
                            } else {
                                Outcome::Rows(obj.get("rows").and_then(Value::as_u64).unwrap_or(0))
                            };
                            Some(QueryRun {
                                key: key.into(),
                                sql: sql.into(),
                                at,
                                took_ms,
                                outcome,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            let now = parse_ts(dt.and_then(|d| obj_str(d, &["now"])).as_deref());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut hist = QueryHistory::new((id.clone(), "hist"), runs, &search_in, now).on_run(
                move |k, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "ely:action", json!(k.to_string()), cx);
                },
            );
            hist = hist.disabled(disabled);
            let mut out = v_stack().gap_2().child(Input::new(&sql_in)).child(hist);
            if let Some(plan_val) = dt.and_then(|d| d.get("plan")) {
                let step = parse_plan_step(plan_val, 0, 0);
                out = out.child(QueryPlanViewer::new((id, "plan"), step));
            }
            out.into_any_element()
        }

        // ---------------- documents ----------------
        "documents/Block types" => {
            let blocks: Vec<BlockData> = arr_objs(node, "blocks")
                .into_iter()
                .map(|b| {
                    let text = obj_str(&b, &["text", "label"]).unwrap_or_default();
                    let btype = obj_str(&b, &["type"])
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    let kind = match btype.as_str() {
                        "h1" | "heading" => BlockKind::Heading(1),
                        "h2" => BlockKind::Heading(2),
                        "h3" => BlockKind::Heading(3),
                        "bullet" => BlockKind::Bullet,
                        "numbered" => BlockKind::Numbered,
                        "todo" => BlockKind::Todo(obj_bool(&b, "checked")),
                        "quote" => BlockKind::Quote,
                        "callout" => BlockKind::Callout,
                        "code" => BlockKind::Code,
                        "math" => BlockKind::Math,
                        "diagram" => BlockKind::Diagram,
                        "divider" => {
                            return BlockData::new(BlockKind::Divider, Vec::<String>::new());
                        }
                        _ => BlockKind::Paragraph,
                    };
                    BlockData::new(kind, [text])
                })
                .collect();
            let blocks = if blocks.is_empty() {
                vec![BlockData::new(
                    BlockKind::Paragraph,
                    [best_body(node).unwrap_or_default()],
                )]
            } else {
                blocks
            };
            let editor = window.use_keyed_state(
                SharedString::from(format!("{eid}-block-editor")),
                cx,
                |window, cx| BlockEditor::new(blocks, window, cx),
            );
            div()
                .w_full()
                .min_h(px(140.))
                .child(editor)
                .into_any_element()
        }

        "documents/FocusMode" => {
            let title = non_empty_or(&best_title(node), "Focus mode");
            let body = best_body(node).unwrap_or_else(|| "Distraction-free prose.".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            ZenMode::new(id, true)
                .on_exit(move |_, cx| {
                    emit_event(&v1, &sk1, &nt1, "ely:action", json!("exit"), cx);
                })
                .child(
                    Card::new()
                        .header(CardHeader::new(title))
                        .child(div().p_3().child(Paragraph::new(body))),
                )
                .into_any_element()
        }

        "documents/OfficePreview" => {
            let title = non_empty_or(
                &prop_str(node, "filename").unwrap_or_else(|| best_title(node)),
                "Document",
            );
            let mut chapters: Vec<Chapter> = arr_objs(node, "chapters")
                .into_iter()
                .chain(arr_objs(node, "pages"))
                .enumerate()
                .map(|(ix, c)| Chapter {
                    title: obj_str(&c, &["title", "label"])
                        .unwrap_or_else(|| format!("Page {}", ix + 1))
                        .into(),
                    markdown: obj_str(&c, &["content", "markdown"])
                        .unwrap_or_default()
                        .into(),
                })
                .collect();
            if chapters.is_empty() {
                chapters.push(Chapter {
                    title: title.clone().into(),
                    markdown: best_body(node).unwrap_or_default().into(),
                });
            }
            div()
                .w_full()
                .h(px(260.))
                .child(EpubReader::new(id, title, chapters))
                .into_any_element()
        }

        "documents/PageTree" => {
            // PageTree's Go contract is Favorites[].Value/Label. The native Favorites
            // component also needs an internal glyph, but callers do not supply one here.
            let initial_favs: Vec<Favorite> = arr_objs(node, "favorites")
                .into_iter()
                .filter_map(|f| {
                    let value = obj_str(&f, &["value"])?;
                    Some(Favorite {
                        title: obj_str(&f, &["label"])
                            .filter(|label| !label.is_empty())
                            .unwrap_or_else(|| value.clone())
                            .into(),
                        key: value.into(),
                        icon: "📄".into(),
                    })
                })
                .collect();
            let favorites =
                window
                    .use_keyed_state((id.clone(), "page-tree-favorites"), cx, |_, _| initial_favs);
            let favs = favorites.read(cx).clone();
            let disabled = prop_disabled(node);
            let tree_nodes = parse_tree_nodes(
                node.props
                    .get("items")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            );
            let tree = if disabled {
                Tree::new((id.clone(), "tree"), tree_nodes)
            } else {
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                Tree::new((id.clone(), "tree"), tree_nodes).on_select(move |keys, _, cx| {
                    let vals: Vec<Value> = keys.iter().map(|k| json!(k.to_string())).collect();
                    emit_event(&v1, &sk1, &nt1, "change", Value::Array(vals), cx);
                })
            };
            if favs.is_empty() {
                tree.into_any_element()
            } else {
                let v2 = view.clone();
                let sk2 = sk.clone();
                let nt2 = ntype.clone();
                let fav_el = Favorites::new((id, "favs"), favs);
                let fav_el = if disabled {
                    fav_el
                } else {
                    let favs_for_unpin = favorites.clone();
                    let v3 = view.clone();
                    let sk3 = sk.clone();
                    let nt3 = ntype.clone();
                    let favs_for_move = favorites.clone();
                    let v4 = view.clone();
                    let sk4 = sk.clone();
                    let nt4 = ntype.clone();
                    fav_el
                        .on_open(move |key, _, cx| {
                            emit_event(&v2, &sk2, &nt2, "change", json!(key.to_string()), cx);
                        })
                        .on_unpin(move |key, _, cx| {
                            let (value, order) = favs_for_unpin.update(cx, |favs, cx| {
                                let value = key.to_string();
                                favs.retain(|favorite| favorite.key != *key);
                                let order = favs
                                    .iter()
                                    .map(|favorite| Value::String(favorite.key.to_string()))
                                    .collect::<Vec<_>>();
                                cx.notify();
                                (value, order)
                            });
                            emit_event(
                                &v3,
                                &sk3,
                                &nt3,
                                "ely:action",
                                json!({"action": "unpin-favorite", "value": value, "order": order}),
                                cx,
                            );
                            emit_event(
                                &v3,
                                &sk3,
                                &nt3,
                                "change",
                                json!({"name": "favorites", "value": order}),
                                cx,
                            );
                        })
                        .on_move(move |from, to, _, cx| {
                            let order = favs_for_move.update(cx, |favs, cx| {
                                if from < favs.len() && to < favs.len() {
                                    let favorite = favs.remove(from);
                                    favs.insert(to, favorite);
                                    cx.notify();
                                }
                                favs.iter()
                                    .map(|favorite| Value::String(favorite.key.to_string()))
                                    .collect::<Vec<_>>()
                            });
                            emit_event(
                                &v4,
                                &sk4,
                                &nt4,
                                "change",
                                json!({"name": "favorites", "value": order}),
                                cx,
                            );
                        })
                };
                v_stack()
                    .gap_2()
                    .child(fav_el)
                    .child(tree)
                    .into_any_element()
            }
        }

        // ---------------- editor ----------------
        "editor/InlineDiff" => {
            let path = prop_str(node, "path").unwrap_or_else(|| "src/lib.rs".into());
            let mut old_lines = Vec::new();
            let mut new_lines = Vec::new();
            for h in arr_objs(node, "hunks") {
                if let Some(lines) = h.get("lines").and_then(Value::as_array) {
                    for l in lines.iter().filter_map(Value::as_object) {
                        let txt = obj_str(l, &["text"]).unwrap_or_default();
                        match obj_str(l, &["type"])
                            .unwrap_or_default()
                            .to_ascii_lowercase()
                            .as_str()
                        {
                            "remove" | "deleted" => old_lines.push(txt),
                            "add" | "added" => new_lines.push(txt),
                            _ => {
                                old_lines.push(txt.clone());
                                new_lines.push(txt);
                            }
                        }
                    }
                }
            }
            let old = if old_lines.is_empty() {
                prop_str(node, "readonlyCode").unwrap_or_else(|| "let before = 1;".into())
            } else {
                old_lines.join("\n")
            };
            let new_txt = if new_lines.is_empty() {
                prop_str(node, "value").unwrap_or_else(|| "let after = 2;".into())
            } else {
                new_lines.join("\n")
            };
            let layout =
                match view_state
                    .value(&sk)
                    .and_then(Value::as_str)
                    .or(prop_str(node, "diffLayout").as_deref())
                {
                    Some("split") => DiffLayout::Split,
                    _ => DiffLayout::Unified,
                };
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            div()
                .w_full()
                .h(px(220.))
                .child(
                    DiffViewer::new(id, path, &old, &new_txt)
                        .layout(layout)
                        .disabled(disabled)
                        .on_layout(move |next, _, cx| {
                            let tag = match next {
                                DiffLayout::Split => "split",
                                DiffLayout::Unified => "unified",
                            };
                            emit_event(&v1, &sk1, &nt1, "change", json!(tag), cx);
                        }),
                )
                .into_any_element()
        }

        "editor/WhitespaceRenderer" => {
            let text = prop_str(node, "value").unwrap_or_else(|| "a b\tc\n".into());
            let editor = window.use_keyed_state(
                SharedString::from(format!("{eid}-ws-editor")),
                cx,
                |window, cx| {
                    CodeEditor::new(text, window, cx)
                        .show_whitespace()
                        .read_only()
                        .disabled(disabled)
                },
            );
            if editor.read(cx).is_disabled() != disabled {
                editor.update(cx, |editor, cx| editor.set_disabled(disabled, window, cx));
            }
            div().w_full().h(px(160.)).child(editor).into_any_element()
        }

        // ---------------- feedback ----------------
        "feedback/Result" => {
            let title = non_empty_or(&best_title(node), "Result");
            let sev = prop_str(node, "severity")
                .unwrap_or_default()
                .to_ascii_lowercase();
            let mut rv = if sev == "danger" || sev == "error" {
                ResultView::failure(id.clone(), title)
            } else {
                ResultView::success(id.clone(), title)
            };
            if let Some(body) = best_body(node).filter(|s| !s.is_empty()) {
                rv = rv.body(body);
            }
            let actions = arr_objs(node, "actions");
            let extra_actions = actions.iter().skip(2).cloned().collect::<Vec<_>>();
            if actions.is_empty() {
                if let Some(lbl) = prop_str(node, "actionLabel").filter(|s| !s.is_empty()) {
                    let val = prop_str(node, "action").unwrap_or_else(|| lbl.clone());
                    let v1 = view.clone();
                    let sk1 = sk.clone();
                    let nt1 = ntype.clone();
                    rv = rv.action(
                        Button::new((id, "act-0"), lbl)
                            .variant(button_variant(prop_str(node, "buttonVariant").as_deref()))
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                emit_event(&v1, &sk1, &nt1, "ely:action", json!(val), cx);
                            }),
                    );
                }
            } else {
                for (ix, act) in actions.iter().take(2).enumerate() {
                    let lbl = obj_str(act, &["label"]).unwrap_or_else(|| "Done".into());
                    let val = obj_str(act, &["action", "value"]).unwrap_or_else(|| lbl.clone());
                    let v1 = view.clone();
                    let sk1 = sk.clone();
                    let nt1 = ntype.clone();
                    rv = rv.action(
                        Button::new(SharedString::from(format!("{eid}-act-{ix}")), lbl)
                            .variant(button_variant(obj_str(act, &["buttonVariant"]).as_deref()))
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                emit_event(&v1, &sk1, &nt1, "ely:action", json!(val), cx);
                            }),
                    );
                }
            }
            if extra_actions.is_empty() {
                rv.into_any_element()
            } else {
                let mut extra = v_stack().gap_1();
                for (ix, act) in extra_actions.iter().enumerate() {
                    let lbl = obj_str(act, &["label"]).unwrap_or_else(|| "Done".into());
                    let val = obj_str(act, &["action", "value"]).unwrap_or_else(|| lbl.clone());
                    let v1 = view.clone();
                    let sk1 = sk.clone();
                    let nt1 = ntype.clone();
                    extra = extra.child(
                        Button::new(SharedString::from(format!("{eid}-extra-act-{ix}")), lbl)
                            .variant(button_variant(obj_str(act, &["buttonVariant"]).as_deref()))
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                emit_event(&v1, &sk1, &nt1, "ely:action", json!(val), cx);
                            }),
                    );
                }
                v_stack().gap_1().child(rv).child(extra).into_any_element()
            }
        }

        // ---------------- files ----------------
        "files/DragDropFiles" => {
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let accept = prop_str(node, "accept").unwrap_or_default();
            let rejected =
                window.use_keyed_state((id.clone(), "rejected-files"), cx, |_, _| 0usize);
            let rejected_count = *rejected.read(cx);
            let selected: Vec<String> = view_state
                .value(&sk)
                .and_then(Value::as_array)
                .map(|paths| {
                    paths
                        .iter()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            let mut dz = DropZone::new(id.clone())
                .disabled(disabled)
                .multiple()
                .on_drop(move |paths, _, cx| {
                    let _ = v1.update(cx, |this, cx| {
                        let mut selected: Vec<PathBuf> = this
                            .value(&sk1)
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .map(PathBuf::from)
                            .collect();
                        let mut names: BTreeSet<String> = selected
                            .iter()
                            .map(|path| {
                                path.file_name()
                                    .map(|name| name.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| path.to_string_lossy().into_owned())
                            })
                            .collect();
                        let mut ignored = 0;
                        for path in paths {
                            if !accepted_file(&path, &accept) {
                                ignored += 1;
                                continue;
                            }
                            let name = path
                                .file_name()
                                .map(|name| name.to_string_lossy().into_owned())
                                .unwrap_or_else(|| path.to_string_lossy().into_owned());
                            if names.insert(name) {
                                selected.push(path);
                            }
                        }
                        rejected.update(cx, |count, cx| {
                            *count = ignored;
                            cx.notify();
                        });
                        this.select_files(&sk1, &nt1, selected, true, &accept, cx);
                    });
                });
            if let Some(hint) = prop_str(node, "hint").filter(|s| !s.is_empty()) {
                dz = dz.hint(hint);
            }
            let mut files = v_stack()
                .gap_1()
                .debug_selector(|| "drag-drop-files-selected".into());
            for (index, path) in selected.iter().enumerate() {
                let name = PathBuf::from(path)
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.clone());
                let label = std::fs::metadata(path)
                    .map(|metadata| format!("{name} · {} bytes", metadata.len()))
                    .unwrap_or_else(|_| name.clone());
                let v_remove = view.clone();
                let sk_remove = sk.clone();
                let nt_remove = ntype.clone();
                let removed_path = path.clone();
                files = files.child(
                    div()
                        .id((id.clone(), format!("selected-file-{index}")))
                        .role(Role::ListItem)
                        .aria_label(label.clone())
                        .debug_selector(move || format!("drag-drop-files-selected-{index}"))
                        .w_full()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().flex_1().min_w_0().child(Ellipsis::new(label)))
                        .child(
                            Button::new((id.clone(), format!("remove-file-{index}")), "Remove")
                                .debug_selector(move || format!("drag-drop-files-remove-{index}"))
                                .disabled(disabled)
                                .on_click(move |_, _, cx| {
                                    let _ = v_remove.update(cx, |this, cx| {
                                        let remaining: Vec<Value> = this
                                            .value(&sk_remove)
                                            .and_then(Value::as_array)
                                            .into_iter()
                                            .flatten()
                                            .filter(|path| {
                                                path.as_str() != Some(removed_path.as_str())
                                            })
                                            .cloned()
                                            .collect();
                                        this.trigger_event(
                                            &sk_remove,
                                            &nt_remove,
                                            "change",
                                            Value::Array(remaining),
                                            cx,
                                        );
                                    });
                                }),
                        ),
                );
            }
            let count = if rejected_count == 0 {
                format!("{} file(s) selected", selected.len())
            } else {
                format!(
                    "{} file(s) selected · {rejected_count} unsupported file(s) ignored",
                    selected.len()
                )
            };
            let action = prop_str(node, "action")
                .filter(|action| !action.is_empty())
                .unwrap_or_else(|| "upload".into());
            let v_send = view.clone();
            let sk_send = sk.clone();
            let nt_send = ntype.clone();
            let paths: Vec<Value> = selected.iter().cloned().map(Value::String).collect();
            v_stack()
                .gap_2()
                .child(dz)
                .child(files)
                .child(
                    div()
                        .id((id.clone(), "selected-file-count"))
                        .role(Role::Status)
                        .aria_label(count.clone())
                        .debug_selector(|| "drag-drop-files-count".into())
                        .child(Label::new(count)),
                )
                .child(
                    Button::new((id, "send-files"), "Send files to host")
                        .debug_selector(|| "drag-drop-files-send".into())
                        .disabled(disabled || selected.is_empty())
                        .on_click(move |_, _, cx| {
                            emit_event(
                                &v_send,
                                &sk_send,
                                &nt_send,
                                "ely:action",
                                json!({"action": action, "files": paths}),
                                cx,
                            );
                        }),
                )
                .into_any_element()
        }

        "files/FileContextMenu" => {
            let raw_actions = node
                .props
                .get("actions")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let menu = parse_menu_items(raw_actions, disabled, view, &sk, &ntype, &id, window, cx);
            let files = arr_objs(node, "files");
            let mut list = v_stack().gap_1();
            if files.is_empty() {
                list = list.child(FileItem::new(
                    (id.clone(), "f0"),
                    DirEntry::file("document.md", 1024, Timestamp::UNIX_EPOCH),
                ));
            } else {
                for (ix, f) in files.iter().enumerate() {
                    let name = obj_str(f, &["name"]).unwrap_or_else(|| format!("file-{ix}"));
                    let entry = if obj_bool(f, "folder") {
                        DirEntry::folder(name, Timestamp::UNIX_EPOCH)
                    } else {
                        let sz = f.get("bytes").and_then(Value::as_u64).unwrap_or(1024);
                        DirEntry::file(name, sz, Timestamp::UNIX_EPOCH)
                    };
                    list = list.child(FileItem::new(
                        SharedString::from(format!("{eid}-fcm-{ix}")),
                        entry,
                    ));
                }
            }
            ContextMenu::new(id, menu)
                .disabled(disabled)
                .child(list)
                .into_any_element()
        }

        "files/RenameInline" => {
            let current = view_state
                .value(&sk)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_else(|| "untitled.txt".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            InlineEdit::new(id, current)
                .on_commit(move |next, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(next.to_string()), cx);
                })
                .into_any_element()
        }

        "files/StorageUsage" => {
            let total = prop_f64(node, "capacity")
                .filter(|c| c.is_finite() && *c > 0.0)
                .unwrap_or(512_000_000_000.0);
            let mut bar = UsageBar::new(total);
            let parts = arr_objs(node, "parts");
            for (ix, p) in parts.iter().enumerate() {
                let name =
                    obj_str(p, &["name", "label"]).unwrap_or_else(|| format!("Part {}", ix + 1));
                let bytes = obj_f64(p, "bytes")
                    .or_else(|| obj_f64(p, "value"))
                    .filter(|b| b.is_finite() && *b >= 0.0)
                    .unwrap_or(0.0);
                bar = bar.part(name, bytes);
            }
            bar.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
