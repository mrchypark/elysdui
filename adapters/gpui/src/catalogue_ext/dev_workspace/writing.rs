use super::*;

pub(super) fn render_markdown_editor(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node) || prop_bool(node, "readonly");
    let initial = prop_str(node, "value")
        .or_else(|| best_body(node))
        .unwrap_or_default();
    let field_name = prop_str(node, "name").unwrap_or_else(|| "markdown".into());
    let field = document_text_input(
        eid,
        "md-input",
        "Write markdown...",
        &initial,
        true,
        state_key,
        &node.node_type,
        &field_name,
        view,
        window,
        cx,
    );
    let mode_raw = prop_str(node, "markdownMode").unwrap_or_else(|| "split".into());
    let mode_state =
        window.use_keyed_state(SharedString::from(format!("{eid}-md-mode")), cx, |_, _| {
            match mode_raw.to_ascii_lowercase().as_str() {
                "visual" => MarkdownMode::Visual,
                "source" => MarkdownMode::Source,
                _ => MarkdownMode::Split,
            }
        });
    let mode = *mode_state.read(cx);
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    let editor = MarkdownEditor::new(gpui::ElementId::from(eid.clone()), &field, mode)
        .disabled(disabled)
        .on_mode(move |next, _, cx| {
            mode_state.update(cx, |m, cx| {
                *m = next;
                cx.notify();
            });
            let value = match next {
                MarkdownMode::Visual => "visual",
                MarkdownMode::Source => "source",
                MarkdownMode::Split => "split",
            };
            emit_event(
                &v,
                &sk,
                &ntype,
                "ely:change",
                json!({"name": "markdownMode", "value": value}),
                cx,
            );
        })
        .into_any_element();
    document_save_footer(
        editor,
        node,
        eid,
        state_key,
        &field,
        disabled,
        "save-markdown",
        "Save markdown with host",
        "markdown",
        "markdown-editor-save",
        "markdown-editor-validation",
        window,
        cx,
        view,
    )
}

pub(super) fn render_markdown_renderer(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let src = prop_str(node, "value")
        .or_else(|| best_body(node))
        .unwrap_or_default();
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    MarkdownRenderer::new(gpui::ElementId::from(eid.clone()), src)
        .on_link(move |url, _, cx| {
            emit_event(&v, &nid, &ntype, "ely:action", json!(url), cx);
        })
        .into_any_element()
}

pub(super) fn render_page_cover(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let src = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| prop_str(node, "imageURL"))
        .or_else(|| prop_str(node, "src"))
        .unwrap_or_default();
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    PageCover::new(gpui::ElementId::from(eid.clone()), src.clone())
        .choices([src], move |picked, _, cx| {
            emit_event(
                &v,
                &sk,
                &ntype,
                "change",
                json!(picked.map(|s| s.to_string())),
                cx,
            );
        })
        .disabled(prop_disabled(node))
        .into_any_element()
}

pub(super) fn render_print_preview(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let pages = Rc::new(extract_doc_pages(node));
    let page_content: Rc<Vec<_>> = Rc::new(
        node.props
            .get("pages")
            .and_then(Value::as_array)
            .map(|pages| {
                pages
                    .iter()
                    .map(|page| {
                        let title = json_str(page, "title").unwrap_or_default();
                        let content = json_str(page, "content").unwrap_or_default();
                        Some((title, content))
                    })
                    .collect()
            })
            .filter(|pages: &Vec<_>| !pages.is_empty())
            .unwrap_or_else(|| {
                let title = prop_str(node, "title").unwrap_or_default();
                let content = prop_str(node, "content").unwrap_or_default();
                vec![Some((title, content))]
            }),
    );
    let paper = match prop_str(node, "paper")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "a4" => Paper::A4,
        "legal" => Paper::Legal,
        _ => Paper::Letter,
    };
    let landscape = prop_str(node, "orientation")
        .map(|s| s.eq_ignore_ascii_case("landscape"))
        .unwrap_or_else(|| prop_bool(node, "landscape"));
    let copies = node
        .props
        .get("copies")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .clamp(1, 99) as u32;
    let settings_state = window.use_keyed_state(
        SharedString::from(format!("{eid}-print-settings")),
        cx,
        |_, _| PrintSettings {
            paper,
            landscape,
            margins: Margins::Normal,
            copies,
        },
    );
    let settings = *settings_state.read(cx);
    let (v1, v2, v3) = (view.clone(), view.clone(), view.clone());
    let sk = state_key.to_owned();
    let (nid2, nid3) = (node.id.clone(), node.id.clone());
    let (nt1, nt2, nt3) = (
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
    );
    let s_state = settings_state.clone();
    sized_box(
        600.,
        PrintPreview::new(
            gpui::ElementId::from(eid.clone()),
            pages,
            settings,
            move |next, _, cx| {
                s_state.update(cx, |s, cx| {
                    *s = next;
                    cx.notify();
                });
                emit_event(
                    &v1,
                    &sk,
                    &nt1,
                    "change",
                    json!({ "copies": next.copies }),
                    cx,
                );
            },
            move |final_s, _, cx| {
                emit_event(
                    &v2,
                    &nid2,
                    &nt2,
                    "ely:action",
                    json!({ "print": final_s.copies }),
                    cx,
                );
            },
            move |_, cx| {
                emit_event(&v3, &nid3, &nt3, "ely:action", json!("cancel"), cx);
            },
        )
        .disabled(prop_disabled(node))
        .page_content(move |ix, page| {
            if !page.source.is_empty() {
                return None;
            }
            let (title, content) = page_content.get(ix)?.as_ref()?;
            Some(
                div()
                    .debug_selector(move || format!("print-page-content-{ix}"))
                    .size_full()
                    .p_2()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child(title.clone()),
                    )
                    .child(div().text_size(px(10.)).child(content.clone()))
                    .into_any_element(),
            )
        }),
    )
}

pub(super) fn render_rich_text_editor(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let read_only = prop_bool(node, "readonly");
    let initial = best_body(node).unwrap_or_default();
    let field_name = prop_str(node, "name").unwrap_or_else(|| "content".into());
    let field = document_text_input(
        eid,
        "rich-input",
        "Write document...",
        &initial,
        true,
        state_key,
        &node.node_type,
        &field_name,
        view,
        window,
        cx,
    );
    if field.read(cx).is_read_only() != read_only {
        field.update(cx, |field, cx| field.set_read_only(read_only, cx));
    }
    let editor = RichTextEditor::new(gpui::ElementId::from(eid.clone()), &field)
        .disabled(disabled)
        .into_any_element();
    document_save_footer(
        editor,
        node,
        eid,
        state_key,
        &field,
        disabled,
        "save-content",
        "Request host operation",
        "content",
        "rich-text-editor-save",
        "rich-text-editor-validation",
        window,
        cx,
        view,
    )
}

pub(super) fn render_template_picker(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let mut templates: Vec<Template> = node
        .props
        .get("templates")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, t)| Template {
                    name: json_str(t, "name")
                        .unwrap_or_else(|| format!("Template {}", ix + 1))
                        .into(),
                    icon: json_str(t, "icon").unwrap_or_else(|| "📄".into()).into(),
                    category: json_str(t, "category")
                        .unwrap_or_else(|| "General".into())
                        .into(),
                    description: json_str(t, "description").unwrap_or_default().into(),
                    markdown: json_str(t, "content")
                        .or_else(|| json_str(t, "markdown"))
                        .unwrap_or_default()
                        .into(),
                })
                .collect()
        })
        .unwrap_or_default();
    if templates.is_empty() {
        templates.push(Template {
            name: "Blank".into(),
            icon: "📄".into(),
            category: "General".into(),
            description: "Empty document".into(),
            markdown: "# Untitled\n".into(),
        });
    }
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    sized_box(
        300.,
        TemplatePicker::new(gpui::ElementId::from(eid.clone()), templates)
            .disabled(disabled)
            .on_use(move |ix, _, cx| {
                emit_event(&v, &nid, &ntype, "ely:action", json!(ix), cx);
            }),
    )
}

pub(super) fn render_todo_item(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    if let Some(todos) = node.props.get("todos").and_then(Value::as_array)
        && !todos.is_empty()
    {
        let mut list = v_stack().gap_1();
        for (ix, item) in todos.iter().enumerate() {
            let label = json_str(item, "text")
                .or_else(|| json_str(item, "label"))
                .unwrap_or_else(|| format!("Todo {}", ix + 1));
            let tid = json_str(item, "id").unwrap_or_else(|| format!("{state_key}-{ix}"));
            let done = view_state
                .value(&tid)
                .and_then(Value::as_bool)
                .unwrap_or_else(|| {
                    item.get("checked")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                });
            let v = view.clone();
            let ntype = node.node_type.clone();
            list = list.child(
                TodoItem::new(SharedString::from(format!("{eid}-todo-{ix}")), label, done)
                    .disabled(disabled)
                    .on_toggle(move |next, _, cx| {
                        if !disabled {
                            emit_event(&v, &tid, &ntype, "change", json!(next), cx);
                        }
                    }),
            );
        }
        return list.into_any_element();
    }
    let label = non_empty_or(&best_label(node), "To-do item");
    let done = view_state.current_bool(state_key, node);
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    TodoItem::new(gpui::ElementId::from(eid.clone()), label, done)
        .disabled(disabled)
        .on_toggle(move |next, _, cx| {
            if !disabled {
                emit_event(&v, &sk, &ntype, "change", json!(next), cx);
            }
        })
        .into_any_element()
}

pub(super) fn render_trash_bin(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let pages: Vec<Trashed> = node
        .props
        .get("deleted")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, item)| {
                    let path = json_str(item, "path").unwrap_or_else(|| format!("page-{ix}.md"));
                    let title = path.rsplit('/').next().unwrap_or(&path).to_owned();
                    Trashed {
                        key: json_str(item, "id")
                            .unwrap_or_else(|| format!("trash-{ix}"))
                            .into(),
                        icon: "📄".into(),
                        title: title.into(),
                        place: path.into(),
                        deleted: parse_ts(json_str(item, "deletedAt").as_deref()),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let (v1, v2, v3) = (view.clone(), view.clone(), view.clone());
    let (nid1, nid2, nid3) = (node.id.clone(), node.id.clone(), node.id.clone());
    let (nt1, nt2, nt3) = (
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
    );
    TrashBin::new(gpui::ElementId::from(eid.clone()), pages)
        .disabled(disabled)
        .on_restore(move |k, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "restore": k.as_ref() }),
                cx,
            );
        })
        .on_delete(move |k, _, cx| {
            emit_event(
                &v2,
                &nid2,
                &nt2,
                "ely:action",
                json!({ "delete": k.as_ref() }),
                cx,
            );
        })
        .on_empty(move |_, cx| {
            emit_event(&v3, &nid3, &nt3, "ely:action", json!("empty"), cx);
        })
        .into_any_element()
}

pub(super) fn render_version_history(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let mut versions: Vec<Version> = node
        .props
        .get("revisions")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, r)| {
                    let ts_raw = json_str(r, "time")
                        .map(|t| t.replace(' ', "T") + if t.ends_with('Z') { "" } else { ":00Z" });
                    Version {
                        at: parse_ts(ts_raw.as_deref()),
                        author: json_str(r, "author")
                            .unwrap_or_else(|| format!("Author {}", ix + 1))
                            .into(),
                        markdown: json_str(r, "content")
                            .or_else(|| json_str(r, "summary"))
                            .unwrap_or_default()
                            .into(),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    // VersionHistory::new asserts versions are ordered newest-first.
    versions.sort_by(|a, b| b.at.cmp(&a.at));
    let selected = view_state
        .value(state_key)
        .and_then(Value::as_u64)
        .or_else(|| node.props.get("selectedRevision").and_then(Value::as_u64))
        .unwrap_or(0) as usize;
    let selected = selected.min(versions.len().saturating_sub(1));
    let (v1, v2) = (view.clone(), view.clone());
    let sk = state_key.to_owned();
    let nid = node.id.clone();
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());
    sized_box(
        300.,
        VersionHistory::new(gpui::ElementId::from(eid.clone()), versions, selected)
            .disabled(disabled)
            .on_select(move |ix, _, cx| {
                emit_event(&v1, &sk, &nt1, "change", json!(ix), cx);
            })
            .on_restore(move |ix, _, cx| {
                emit_event(&v2, &nid, &nt2, "ely:action", json!({ "restore": ix }), cx);
            }),
    )
}
