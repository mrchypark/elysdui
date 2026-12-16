use super::*;

pub(super) fn render_archive_viewer(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let name = prop_str(node, "archiveName")
        .unwrap_or_else(|| non_empty_or(&best_title(node), "archive.zip"));
    let mut seen = HashSet::new();
    let entries: Vec<ArchiveEntry> = node
        .props
        .get("archiveEntries")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, e)| {
                    let path = json_str(e, "path").unwrap_or_else(|| format!("file_{ix}"));
                    if !seen.insert(path.clone()) {
                        return None;
                    }
                    Some(ArchiveEntry {
                        path: path.into(),
                        size: e.get("size").and_then(Value::as_u64).unwrap_or(0),
                        packed: e.get("packed").and_then(Value::as_u64).unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    sized_box(
        260.,
        ArchiveViewer::new(gpui::ElementId::from(eid.clone()), name, entries).on_open(
            move |entry, _, cx| {
                emit_event(
                    &v,
                    &nid,
                    &ntype,
                    "ely:action",
                    json!(entry.path.as_ref()),
                    cx,
                );
            },
        ),
    )
}

pub(super) fn render_download_manager(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut seen = HashSet::new();
    let downloads: Vec<Transfer> = node
        .props
        .get("transfers")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, t)| {
                    let tr = parse_transfer(t, ix, true);
                    seen.insert(tr.key.to_string()).then_some(tr)
                })
                .collect()
        })
        .unwrap_or_default();
    let (v1, v2, v3, v4, v5, v6, v7) = (
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
    );
    let (nid1, nid2, nid3, nid4, nid5, nid6, nid7) = (
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
    );
    let (nt1, nt2, nt3, nt4, nt5, nt6, nt7) = (
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
    );
    DownloadManager::new(gpui::ElementId::from(eid.clone()), downloads)
        .on_clear(move |_, cx| {
            emit_event(&v1, &nid1, &nt1, "ely:action", json!("clear"), cx);
        })
        .pause(move |key, _, cx| {
            emit_event(
                &v2,
                &nid2,
                &nt2,
                "ely:action",
                json!({"pause": key.as_ref()}),
                cx,
            )
        })
        .resume(move |key, _, cx| {
            emit_event(
                &v3,
                &nid3,
                &nt3,
                "ely:action",
                json!({"resume": key.as_ref()}),
                cx,
            )
        })
        .retry(move |key, _, cx| {
            emit_event(
                &v4,
                &nid4,
                &nt4,
                "ely:action",
                json!({"retry": key.as_ref()}),
                cx,
            )
        })
        .cancel(move |key, _, cx| {
            emit_event(
                &v5,
                &nid5,
                &nt5,
                "ely:action",
                json!({"cancel": key.as_ref()}),
                cx,
            )
        })
        .open(move |key, _, cx| {
            emit_event(
                &v6,
                &nid6,
                &nt6,
                "ely:action",
                json!({"open": key.as_ref()}),
                cx,
            )
        })
        .show(move |key, _, cx| {
            emit_event(
                &v7,
                &nid7,
                &nt7,
                "ely:action",
                json!({"show": key.as_ref()}),
                cx,
            )
        })
        .disabled(prop_disabled(node))
        .into_any_element()
}

pub(super) fn render_duplicate_finder(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut marked: Vec<SharedString> = Vec::new();
    let groups: Vec<Duplicates> = node
        .props
        .get("duplicateSets")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, g)| {
                    let mut seen = HashSet::new();
                    let paths: Vec<SharedString> = g
                        .get("paths")
                        .and_then(Value::as_array)
                        .map(|ps| {
                            ps.iter()
                                .filter_map(|p| {
                                    let path = p
                                        .as_str()
                                        .map(ToOwned::to_owned)
                                        .or_else(|| json_str(p, "path"))?;
                                    if !seen.insert(path.clone()) {
                                        return None;
                                    }
                                    if p.get("marked").and_then(Value::as_bool) == Some(true) {
                                        marked.push(path.clone().into());
                                    }
                                    Some(path.into())
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if paths.len() < 2 {
                        return None;
                    }
                    Some(Duplicates {
                        name: json_str(g, "name")
                            .unwrap_or_else(|| format!("group_{ix}"))
                            .into(),
                        size: g.get("bytes").and_then(Value::as_u64).unwrap_or(0),
                        paths,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let (v1, v2) = (view.clone(), view.clone());
    let (nid1, nid2) = (node.id.clone(), node.id.clone());
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());
    DuplicateFinder::new(gpui::ElementId::from(eid.clone()), groups)
        .marked(marked)
        .on_mark(move |path, on, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "path": path.as_ref(), "marked": on }),
                cx,
            );
        })
        .on_remove(move |paths, _, cx| {
            let list: Vec<&str> = paths.iter().map(|p| p.as_ref()).collect();
            emit_event(
                &v2,
                &nid2,
                &nt2,
                "ely:action",
                json!({ "remove": list }),
                cx,
            );
        })
        .disabled(prop_disabled(node))
        .into_any_element()
}

pub(super) fn render_files_favorites(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let pages: Vec<Favorite> = node
        .props
        .get("pins")
        .or_else(|| node.props.get("items"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, p)| Favorite {
                    key: json_str(p, "key")
                        .unwrap_or_else(|| format!("fav-{ix}"))
                        .into(),
                    icon: json_str(p, "icon").unwrap_or_else(|| "📁".into()).into(),
                    title: json_str(p, "title")
                        .or_else(|| json_str(p, "label"))
                        .unwrap_or_else(|| format!("Item {}", ix + 1))
                        .into(),
                })
                .collect()
        })
        .unwrap_or_default();
    let (v1, v2) = (view.clone(), view.clone());
    let (nid1, nid2) = (node.id.clone(), node.id.clone());
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());
    Favorites::new(gpui::ElementId::from(eid.clone()), pages)
        .on_open(move |k, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "open": k.as_ref() }),
                cx,
            );
        })
        .on_unpin(move |k, _, cx| {
            emit_event(
                &v2,
                &nid2,
                &nt2,
                "ely:action",
                json!({ "unpin": k.as_ref() }),
                cx,
            );
        })
        .disabled(prop_disabled(node))
        .into_any_element()
}

pub(super) fn render_file_explorer(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut initial_path: Vec<(String, String)> = node
        .props
        .get("breadcrumbs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(index, crumb)| {
            let label = json_str(crumb, "label").unwrap_or_else(|| format!("Folder {index}"));
            let value = json_str(crumb, "value").unwrap_or_else(|| label.clone());
            (label, value)
        })
        .collect();
    let derived_path = initial_path.is_empty();
    if derived_path {
        let raw = prop_str(node, "path")
            .filter(|raw| !raw.is_empty())
            .unwrap_or_else(|| "Home".into());
        let mut offset = 0;
        if let Some(scheme) = raw.find("://") {
            let authority_start = scheme + 3;
            let authority_end = raw[authority_start..]
                .find('/')
                .map_or(raw.len(), |end| authority_start + end);
            if authority_end > authority_start {
                initial_path.push((
                    raw[authority_start..authority_end].to_owned(),
                    raw[..authority_end].to_owned(),
                ));
                offset = authority_end;
            }
        }
        while offset < raw.len() {
            if raw.as_bytes()[offset] == b'/' {
                offset += 1;
                continue;
            }
            let end = raw[offset..]
                .find('/')
                .map_or(raw.len(), |end| offset + end);
            initial_path.push((raw[offset..end].to_owned(), raw[..end].to_owned()));
            offset = end;
        }
        if initial_path.is_empty() {
            initial_path.push((raw.clone(), raw.clone()));
        }
        if let Some((_, value)) = initial_path.last_mut() {
            *value = raw;
        }
    }
    let initial_raw = initial_path.last().expect("nonempty path").1.clone();
    let read_entries = |value: Option<&Value>| -> Vec<DirEntry> {
        value
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(index, entry)| parse_file_explorer_entry(entry, index))
            .collect()
    };
    // A raw route identifies a supplied folder independently of its display name.
    let mut supplied = std::collections::BTreeMap::<String, (String, Vec<DirEntry>)>::new();
    for level in node
        .props
        .get("levels")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(raw) = json_str(level, "path") {
            let name = json_str(level, "name")
                .unwrap_or_else(|| raw.rsplit('/').next().unwrap_or(&raw).to_owned());
            supplied
                .entry(raw)
                .or_insert_with(|| (name, read_entries(level.get("entries"))));
        }
    }
    supplied.entry(initial_raw.clone()).or_insert_with(|| {
        (
            initial_path.last().expect("nonempty path").0.clone(),
            read_entries(
                node.props
                    .get("directoryEntries")
                    .or_else(|| node.props.get("items"))
                    .or_else(|| node.props.get("files")),
            ),
        )
    });
    if derived_path {
        for (label, raw) in &mut initial_path {
            if let Some((name, _)) = supplied.get(raw) {
                *label = name.clone();
            }
        }
    }
    let initial_view = match prop_str(node, "fileView")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "icons" | "grid" => FileView::Icons,
        "columns" => FileView::Columns,
        _ => FileView::List,
    };
    let initial_selected = prop_str(node, "selected")
        .filter(|value| !value.is_empty())
        .map(SharedString::from);
    let ui = window.use_keyed_state(
        SharedString::from(format!("{eid}-explorer-ui")),
        cx,
        |_, _| FileExplorerUiState {
            view: initial_view,
            path: initial_path,
            selected: initial_selected,
            requested_folder: false,
        },
    );
    let held = ui.read(cx).clone();
    let path_names: Vec<SharedString> = held
        .path
        .iter()
        .map(|(name, _)| name.clone().into())
        .collect();
    let levels: Vec<Vec<DirEntry>> = held
        .path
        .iter()
        .enumerate()
        .map(|(depth, (_, raw))| {
            if depth + 1 == held.path.len()
                && held.view != FileView::Columns
                && node.props.contains_key("directoryEntries")
                && raw == &initial_raw
            {
                read_entries(node.props.get("directoryEntries"))
            } else {
                supplied
                    .get(raw)
                    .map(|(_, entries)| entries.clone())
                    .unwrap_or_default()
            }
        })
        .collect();
    // Native paths contain display labels. Resolve each possible callback to the
    // exact supplied raw route before handing it to the host.
    let mut routes = std::collections::BTreeMap::new();
    for (depth, (_, raw)) in held.path.iter().enumerate() {
        routes.insert(path_names[..=depth].to_vec(), (raw.clone(), None, false));
    }
    for (depth, entries) in levels.iter().enumerate() {
        for entry in entries.iter().filter(|entry| entry.is_folder()) {
            let mut labels = path_names[..=depth].to_vec();
            labels.push(entry.name().clone());
            let raw = entry.key().to_string();
            let next = supplied.get(&raw).map(|(name, _)| {
                let mut path = held.path[..=depth].to_vec();
                path.push((name.clone(), raw.clone()));
                path
            });
            routes.entry(labels).or_insert((raw, next, true));
        }
    }
    let mut explorer = FileExplorer::new(
        gpui::ElementId::from(eid.clone()),
        path_names,
        levels,
        held.view,
    )
    .disabled(view_state.control_is_disabled(node, state_key));
    if let Some(selected) = held.selected.clone() {
        explorer = explorer.selected(selected);
    }
    let (selection_owner, open_owner, mode_owner, navigate_owner) =
        (view.clone(), view.clone(), view.clone(), view.clone());
    let (selection_ui, mode_ui, navigate_ui) = (ui.clone(), ui.clone(), ui.clone());
    let (selection_id, open_id, mode_id, navigate_id) = (
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
    );
    let (selection_kind, open_kind, mode_kind, navigate_kind) = (
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
    );
    div()
        .w_full()
        .min_w_0()
        .child(
            explorer
                .on_select(move |key, _, cx| {
                    let _ = selection_owner.update(cx, |view, cx| {
                        if !file_explorer_enabled(view, &selection_id) {
                            return;
                        }
                        selection_ui.update(cx, |state, cx| {
                            state.selected = Some(key.clone());
                            cx.notify();
                        });
                        file_explorer_event(
                            view,
                            &selection_id,
                            &selection_kind,
                            "ely:action",
                            json!({"action":"select-file","path":key.as_ref()}),
                            cx,
                        );
                    });
                })
                .on_open(move |entry, _, cx| {
                    let _ = open_owner.update(cx, |view, cx| {
                        file_explorer_event(
                            view,
                            &open_id,
                            &open_kind,
                            "ely:action",
                            json!({"action":"open-file","path":entry.key().as_ref()}),
                            cx,
                        );
                    });
                })
                .on_view(move |next, _, cx| {
                    let value = match next {
                        FileView::List => "list",
                        FileView::Icons => "icons",
                        FileView::Columns => "columns",
                    };
                    let _ = mode_owner.update(cx, |view, cx| {
                        if !file_explorer_enabled(view, &mode_id) {
                            return;
                        }
                        mode_ui.update(cx, |state, cx| {
                            state.view = next;
                            cx.notify();
                        });
                        file_explorer_event(
                            view,
                            &mode_id,
                            &mode_kind,
                            "ely:action",
                            json!({"action":"set-file-view","view":value}),
                            cx,
                        );
                        file_explorer_event(
                            view,
                            &mode_id,
                            &mode_kind,
                            "ely:change",
                            json!({"name":"fileView","value":value}),
                            cx,
                        );
                    });
                })
                .on_navigate(move |labels, _, cx| {
                    let Some((raw, next, folder)) = routes.get(labels) else {
                        return;
                    };
                    let _ = navigate_owner.update(cx, |view, cx| {
                        if !file_explorer_enabled(view, &navigate_id) {
                            return;
                        }
                        if *folder {
                            if held.view == FileView::Columns {
                                file_explorer_event(
                                    view,
                                    &navigate_id,
                                    &navigate_kind,
                                    "ely:action",
                                    json!({"action":"select-file","path":raw}),
                                    cx,
                                );
                            }
                            navigate_ui.update(cx, |state, cx| {
                                state.requested_folder = next.is_none();
                                if let Some(next) = next {
                                    state.path = next.clone();
                                    state.selected = None;
                                }
                                cx.notify();
                            });
                        }
                        file_explorer_event(
                            view,
                            &navigate_id,
                            &navigate_kind,
                            "ely:action",
                            json!({"action":"navigate-file-path","path":raw}),
                            cx,
                        );
                    });
                }),
        )
        .children(held.requested_folder.then(|| {
            div()
                .debug_selector(|| "file-explorer-status".into())
                .child(ely_gpui_component::typography::Caption::new(
                    "Requested folder from host",
                ))
        }))
        .into_any_element()
}

pub(super) fn render_file_grid(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let mut seen = HashSet::new();
    let entries: Vec<DirEntry> = node
        .props
        .get("files")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, item)| {
                    let entry = parse_dir_entry(item, ix);
                    seen.insert(entry.name().to_string()).then_some(entry)
                })
                .collect()
        })
        .unwrap_or_default();
    let mut grid = FileGrid::new(gpui::ElementId::from(eid.clone()), entries).disabled(disabled);
    if let Some(sel) = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| prop_str(node, "selected"))
        .filter(|s| !s.is_empty())
    {
        grid = grid.selected(sel);
    }
    let (v1, v2) = (view.clone(), view.clone());
    let sk = state_key.to_owned();
    let nid = node.id.clone();
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());
    sized_box(
        280.,
        grid.on_select(move |name, _, cx| {
            emit_event(&v1, &sk, &nt1, "change", json!(name.as_ref()), cx);
        })
        .on_open(move |entry, _, cx| {
            emit_event(
                &v2,
                &nid,
                &nt2,
                "ely:action",
                json!(entry.name().as_ref()),
                cx,
            );
        }),
    )
}

pub(super) fn render_file_icon(node: &ScreenNode) -> AnyElement {
    if let Some(files) = node.props.get("files").and_then(Value::as_array)
        && !files.is_empty()
    {
        let mut row = h_stack().flex_wrap().gap_3();
        for f in files {
            let icon = if f.get("folder").and_then(Value::as_bool) == Some(true) {
                FileIcon::folder(f.get("open").and_then(Value::as_bool) == Some(true))
            } else {
                FileIcon::file(json_str(f, "name").unwrap_or_else(|| "file.txt".into()))
            };
            row = row.child(icon);
        }
        return row.into_any_element();
    }
    if prop_bool(node, "folder") {
        FileIcon::folder(prop_bool(node, "open")).into_any_element()
    } else {
        FileIcon::file(non_empty_or(&best_label(node), "file.txt")).into_any_element()
    }
}

pub(super) fn render_file_item(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    if let Some(files) = node.props.get("files").and_then(Value::as_array)
        && !files.is_empty()
    {
        let mut list = v_stack().gap_1();
        for (ix, f) in files.iter().enumerate() {
            list = list.child(FileItem::new(
                SharedString::from(format!("{eid}-fi-{ix}")),
                parse_dir_entry(f, ix),
            ));
        }
        return list.into_any_element();
    }
    let name = non_empty_or(&best_label(node), "Document.md");
    let entry = if prop_bool(node, "folder") {
        DirEntry::folder(name, Timestamp::UNIX_EPOCH)
    } else {
        DirEntry::file(name, 1024, Timestamp::UNIX_EPOCH)
    };
    FileItem::new(gpui::ElementId::from(eid.clone()), entry).into_any_element()
}

pub(super) fn render_file_operation_progress(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let ops = node.props.get("operations").and_then(Value::as_array);
    let mut list = v_stack().gap_2();
    if let Some(arr) = ops
        && !arr.is_empty()
    {
        for (ix, op_val) in arr.iter().enumerate() {
            let tr = parse_transfer(op_val, ix, false);
            let kind = if json_str(op_val, "operation")
                .unwrap_or_default()
                .eq_ignore_ascii_case("move")
            {
                FileOperation::Move
            } else {
                FileOperation::Copy
            };
            let items = op_val
                .get("count")
                .and_then(Value::as_u64)
                .unwrap_or(1)
                .max(1) as usize;
            let to = json_str(op_val, "to").unwrap_or_else(|| "Destination".into());
            let mut w = FileOperationProgress::new(
                SharedString::from(format!("{eid}-fop-{ix}")),
                kind,
                items,
                to,
                (tr.moved, tr.total),
                tr.state,
            )
            .disabled(disabled);
            if let Some(cur) = json_str(op_val, "current") {
                w = w.current(cur);
            }
            let (v1, v2, v3) = (view.clone(), view.clone(), view.clone());
            let (nid1, nid2, nid3) = (node.id.clone(), node.id.clone(), node.id.clone());
            let (nt1, nt2, nt3) = (
                node.node_type.clone(),
                node.node_type.clone(),
                node.node_type.clone(),
            );
            w = w
                .on_pause(move |_, cx| {
                    emit_event(&v1, &nid1, &nt1, "ely:action", json!({ "pause": ix }), cx);
                })
                .on_resume(move |_, cx| {
                    emit_event(&v2, &nid2, &nt2, "ely:action", json!({ "resume": ix }), cx);
                })
                .on_cancel(move |_, cx| {
                    emit_event(&v3, &nid3, &nt3, "ely:action", json!({ "cancel": ix }), cx);
                });
            list = list.child(w);
        }
        return list.into_any_element();
    }
    FileOperationProgress::new(
        gpui::ElementId::from(eid.clone()),
        FileOperation::Copy,
        1,
        "Destination",
        (0, 100),
        TransferState::Queued,
    )
    .disabled(disabled)
    .into_any_element()
}

pub(super) fn render_file_preview(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let first = node
        .props
        .get("files")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first());
    let entry = first.map(|f| parse_dir_entry(f, 0)).unwrap_or_else(|| {
        DirEntry::file(
            non_empty_or(&best_label(node), "Preview.txt"),
            1024,
            Timestamp::UNIX_EPOCH,
        )
    });
    let mut preview = FilePreview::new(gpui::ElementId::from(eid.clone()), entry);
    if let Some(f) = first {
        if let Some(img_url) = json_str(f, "imageURL").filter(|s| !s.is_empty()) {
            let ratio = f
                .get("ratio")
                .and_then(value_to_f64)
                .filter(|r| r.is_finite() && *r > 0.0)
                .unwrap_or(1.5) as f32;
            preview = preview.picture(image_source(&img_url), ratio);
        } else if let Some(text) = json_str(f, "content") {
            preview = preview.text(text);
        }
    } else if let Some(body) = best_body(node) {
        preview = preview.text(body);
    }
    preview.into_any_element()
}

pub(super) fn render_file_search(
    node: &ScreenNode,
    eid: &SharedString,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let q = prop_str(node, "query").unwrap_or_default();
    let query = keyed_text_input(
        eid,
        "file-search",
        "Search files...",
        &q,
        disabled,
        window,
        cx,
    );
    let mut seen = HashSet::new();
    let found: Vec<FoundFile> = node
        .props
        .get("foundFiles")
        .or_else(|| node.props.get("files"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, f)| {
                    let name = json_str(f, "name").unwrap_or_else(|| format!("file_{ix}"));
                    let folder = json_str(f, "folder").unwrap_or_else(|| ".".into());
                    let place = format!("{folder}/{name}");
                    seen.insert(place).then_some(FoundFile {
                        name: name.into(),
                        folder: folder.into(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    FileSearch::new(gpui::ElementId::from(eid.clone()), &query, found)
        .disabled(disabled)
        .on_open(move |file, _, cx| {
            emit_event(
                &v,
                &nid,
                &ntype,
                "ely:action",
                json!({ "name": file.name.as_ref(), "folder": file.folder.as_ref() }),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_hex_viewer(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let bytes: Vec<u8> = node
        .props
        .get("bytes")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|b| b.as_u64().map(|n| (n & 0xff) as u8))
                .collect()
        })
        .filter(|bs: &Vec<u8>| !bs.is_empty())
        .unwrap_or_else(|| b"ELF\x00hex-viewer-sample".to_vec());
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    sized_box(
        260.,
        HexViewer::new(gpui::ElementId::from(eid.clone()), Rc::new(bytes)).on_select(
            move |offset, _, cx| {
                emit_event(&v, &sk, &ntype, "change", json!(offset), cx);
            },
        ),
    )
}

pub(super) fn render_recent_files(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut seen = HashSet::new();
    let files: Vec<RecentFile> = node
        .props
        .get("files")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, f)| {
                    let name = json_str(f, "name").unwrap_or_else(|| format!("file_{ix}"));
                    let folder = json_str(f, "folder").unwrap_or_else(|| ".".into());
                    let place = format!("{folder}/{name}");
                    seen.insert(place).then_some(RecentFile {
                        name: name.into(),
                        folder: folder.into(),
                        opened: parse_ts(json_str(f, "opened").as_deref()),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    RecentFiles::new(gpui::ElementId::from(eid.clone()), files)
        .on_open(move |file, _, cx| {
            emit_event(
                &v,
                &nid,
                &ntype,
                "ely:action",
                json!(file.name.as_ref()),
                cx,
            );
        })
        .disabled(prop_disabled(node))
        .into_any_element()
}

pub(super) fn render_transfer_queue(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut seen = HashSet::new();
    let transfers: Vec<Transfer> = node
        .props
        .get("transfers")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, t)| {
                    let tr = parse_transfer(t, ix, false);
                    seen.insert(tr.key.to_string()).then_some(tr)
                })
                .collect()
        })
        .unwrap_or_default();
    let (v1, v2, v3, v4) = (view.clone(), view.clone(), view.clone(), view.clone());
    let (nid1, nid2, nid3, nid4) = (
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
    );
    let (nt1, nt2, nt3, nt4) = (
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
    );
    TransferQueue::new(gpui::ElementId::from(eid.clone()), transfers)
        .pause(move |k, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "pause": k.as_ref() }),
                cx,
            );
        })
        .resume(move |k, _, cx| {
            emit_event(
                &v2,
                &nid2,
                &nt2,
                "ely:action",
                json!({ "resume": k.as_ref() }),
                cx,
            );
        })
        .retry(move |k, _, cx| {
            emit_event(
                &v3,
                &nid3,
                &nt3,
                "ely:action",
                json!({ "retry": k.as_ref() }),
                cx,
            );
        })
        .cancel(move |k, _, cx| {
            emit_event(
                &v4,
                &nid4,
                &nt4,
                "ely:action",
                json!({ "cancel": k.as_ref() }),
                cx,
            );
        })
        .disabled(prop_disabled(node))
        .into_any_element()
}
