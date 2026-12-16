use super::*;

// ============================================================================
// documents
// ============================================================================

pub(super) fn render_backlinks(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let links: Vec<Backlink> = node
        .props
        .get("links")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, item)| {
                    let page = json_str(item, "title")
                        .or_else(|| json_str(item, "page"))
                        .unwrap_or_else(|| format!("Page {}", ix + 1));
                    let before = json_str(item, "excerptBefore").unwrap_or_default();
                    let after = json_str(item, "excerptAfter").unwrap_or_default();
                    let context = if !before.is_empty() || !after.is_empty() {
                        format!("{before}{page}{after}")
                    } else {
                        json_str(item, "context").unwrap_or_else(|| page.clone())
                    };
                    let mention = if !before.is_empty() || !after.is_empty() {
                        let start = before.len();
                        let end = start + page.len();
                        if end <= context.len()
                            && context.is_char_boundary(start)
                            && context.is_char_boundary(end)
                        {
                            start..end
                        } else {
                            0..0
                        }
                    } else {
                        0..0
                    };
                    Backlink {
                        icon: json_str(item, "icon").unwrap_or_else(|| "↗".into()).into(),
                        page: page.into(),
                        context: context.into(),
                        mention,
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    Backlinks::new(gpui::ElementId::from(eid.clone()), links)
        .on_open(move |ix, _, cx| {
            emit_event(&v, &nid, &ntype, "ely:action", json!(ix), cx);
        })
        .into_any_element()
}

pub(super) fn render_block_editor(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    const REQUIRED_CONTENT: &str = "Enter content before submitting.";
    let blocks: Vec<BlockData> = node
        .props
        .get("blocks")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().map(block_data).collect())
        .filter(|bs: &Vec<BlockData>| !bs.is_empty())
        .unwrap_or_else(|| {
            let body = best_body(node).unwrap_or_default();
            if body.is_empty() {
                vec![BlockData::new(BlockKind::Paragraph, [""])]
            } else {
                BlockData::from_markdown(&body)
            }
        });

    let disabled = prop_disabled(node) || prop_bool(node, "readonly");
    let required = prop_bool(node, "required");
    let action = prop_str(node, "action").unwrap_or_else(|| {
        if kind == "documents/Block types" {
            "save-blocks".into()
        } else {
            "save-content".into()
        }
    });
    let name = prop_str(node, "name").unwrap_or_else(|| "content".into());
    let validation = window.use_keyed_state(
        SharedString::from(format!("{eid}-block-validation")),
        cx,
        |_, _| None::<String>,
    );
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    let editor = window.use_keyed_state(
        SharedString::from(format!("{eid}-block-editor")),
        cx,
        |window, cx| {
            let entity = cx.new(|cx| {
                BlockEditor::new(blocks, window, cx)
                    .diagrams(|source, cx| crate::diagram::render(source, cx.theme().is_dark()))
                    .disabled(disabled, cx)
            });
            let validation = validation.clone();
            let sub = cx.subscribe(&entity, move |_, editor, event: &BlockEvent, cx| {
                if *event == BlockEvent::Changed {
                    if required
                        && validation.read(cx).is_some()
                        && !BlockData::to_markdown(&editor.read(cx).blocks(cx))
                            .trim()
                            .is_empty()
                    {
                        validation.update(cx, |validation, _| *validation = None);
                        editor.update(cx, |editor, cx| editor.set_validation(required, None, cx));
                    }
                    emit_event(
                        &v,
                        &sk,
                        &ntype,
                        "change",
                        Value::Array(
                            editor
                                .read(cx)
                                .blocks(cx)
                                .into_iter()
                                .map(block_value)
                                .collect(),
                        ),
                        cx,
                    );
                }
            });
            HeldBlockEditor { entity, _sub: sub }
        },
    );
    editor.update(cx, |held, cx| {
        held.entity
            .update(cx, |editor, cx| editor.set_disabled(disabled, cx));
    });
    let save_editor = editor.read(cx).entity.clone();
    let save_view = view.clone();
    let save_key = state_key.to_owned();
    let save_type = node.node_type.clone();
    let save_validation = validation.clone();
    let save = Button::new(
        SharedString::from(format!("{eid}-save")),
        prop_str(node, "actionLabel").unwrap_or_else(|| "Save blocks with host".into()),
    )
    .debug_selector(|| "block-editor-save".into())
    .primary()
    .disabled(disabled)
    .on_click(move |_, _, cx| {
        let content = BlockData::to_markdown(&save_editor.read(cx).blocks(cx));
        if required && content.trim().is_empty() {
            save_validation.update(cx, |validation, _| {
                *validation = Some(REQUIRED_CONTENT.into())
            });
            save_editor.update(cx, |editor, cx| {
                editor.set_validation(required, Some(REQUIRED_CONTENT), cx)
            });
            return;
        }
        save_validation.update(cx, |validation, _| *validation = None);
        save_editor.update(cx, |editor, cx| editor.set_validation(required, None, cx));
        let mut fields = serde_json::Map::new();
        fields.insert(name.clone(), Value::String(content));
        let form_data = Value::Object(fields.clone());
        let values = Value::Object(fields);
        emit_event(
            &save_view,
            &save_key,
            &save_type,
            "ely:action",
            json!({"action": action.clone(), "formData": form_data, "values": values}),
            cx,
        );
    });
    let error = validation.read(cx).clone();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .id(gpui::ElementId::from(SharedString::from(format!(
                    "{eid}-block-editor-content"
                ))))
                .debug_selector(|| "block-editor-content".into())
                .aria_description(error.clone().unwrap_or_default())
                .child(sized_box(280., editor.read(cx).entity.clone())),
        )
        .when_some(error, |layout, error| {
            layout.child(
                div()
                    .id(gpui::ElementId::from(SharedString::from(format!(
                        "{eid}-block-editor-validation"
                    ))))
                    .debug_selector(|| "block-editor-validation".into())
                    .role(gpui::Role::Alert)
                    .aria_label(error.clone())
                    .child(error),
            )
        })
        .child(save)
        .into_any_element()
}

pub(super) fn render_text_document_pages(
    eid: &SharedString,
    pages: Vec<CatalogueDocumentPage>,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let selected = window.use_keyed_state(
        SharedString::from(format!("{eid}-document-page")),
        cx,
        |_, _| 0usize,
    );
    let current = (*selected.read(cx)).min(pages.len().saturating_sub(1));
    let page = pages
        .get(current)
        .cloned()
        .unwrap_or(CatalogueDocumentPage {
            title: "Document".into(),
            content: String::new(),
            source: None,
        });
    let navigation_id = gpui::ElementId::from(SharedString::from(format!(
        "{eid}-document-page-navigation"
    )));
    let mut navigation = div()
        .id(navigation_id)
        .flex()
        .gap_1()
        .overflow_x_scroll()
        .p_2();
    for (ix, candidate) in pages.iter().enumerate() {
        let state = selected.clone();
        let title = candidate.title.clone();
        let mut button = Button::new(
            gpui::ElementId::from(SharedString::from(format!("{eid}-document-page-{ix}"))),
            title,
        )
        .debug_selector(move || format!("document-page-select-{ix}"))
        .size(ControlSize::Sm)
        .disabled(disabled);
        if ix == current {
            button = button.primary();
        }
        if !disabled {
            button = button.on_click(move |_, _, cx| {
                state.update(cx, |selected, cx| {
                    *selected = ix;
                    cx.notify();
                });
            });
        }
        navigation = navigation.child(button);
    }
    let stage_id = gpui::ElementId::from(SharedString::from(format!("{eid}-document-page-stage")));
    let accessible_page = format!("{}: {}", page.title, page.content);
    let stage = div()
        .id(stage_id)
        .debug_selector(move || format!("document-page-content-{current}"))
        .role(gpui::Role::Group)
        .aria_label(accessible_page)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .p_3()
        .child(if let Some(source) = page.source {
            img(document_image_source(&source))
                .w_full()
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child(page.title),
                )
                .child(div().whitespace_normal().child(page.content))
                .into_any_element()
        });
    sized_box(
        320.,
        div()
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_hidden()
            .child(navigation)
            .child(stage),
    )
}

pub(super) fn render_documents_viewer(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let title = non_empty_or(
        &prop_str(node, "filename").unwrap_or_else(|| best_title(node)),
        "Document",
    );
    let page_data = catalogue_document_pages(node);
    if page_data.iter().any(|page| page.source.is_none()) {
        return render_text_document_pages(eid, page_data, prop_disabled(node), window, cx);
    }
    let pages = Rc::new(extract_doc_pages(node));
    let zoom = prop_f64(node, "zoom")
        .filter(|z| z.is_finite() && *z > 0.0)
        .unwrap_or(1.0) as f32;
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    div()
        .debug_selector(|| "document-image-viewport".into())
        .child(sized_box(
            320.,
            DocumentViewer::new(gpui::ElementId::from(eid.clone()), title, pages)
                .thumbnails()
                .zoom(zoom, move |next, _, cx| {
                    emit_event(&v, &sk, &ntype, "change", json!(next), cx);
                }),
        ))
        .into_any_element()
}

pub(super) fn render_documents_favorites(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    document_links(
        node,
        eid,
        "favorites",
        "document-favorite",
        "ely:action",
        state_key,
        view,
    )
}

pub(super) fn render_documents_pinned(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    document_links(
        node,
        eid,
        "pinned",
        "document-pinned",
        "change",
        state_key,
        view,
    )
}

pub(super) fn render_epub_reader(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let title = non_empty_or(
        &prop_str(node, "bookTitle").unwrap_or_else(|| best_title(node)),
        "Book",
    );
    let mut chapters: Vec<Chapter> = node
        .props
        .get("chapters")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, c)| Chapter {
                    title: json_str(c, "title")
                        .unwrap_or_else(|| format!("Chapter {}", ix + 1))
                        .into(),
                    markdown: json_str(c, "content")
                        .or_else(|| json_str(c, "markdown"))
                        .unwrap_or_default()
                        .into(),
                })
                .collect()
        })
        .unwrap_or_default();
    if chapters.is_empty() {
        chapters.push(Chapter {
            title: "Chapter 1".into(),
            markdown: best_body(node).unwrap_or_default().into(),
        });
    }
    sized_box(
        300.,
        EpubReader::new(gpui::ElementId::from(eid.clone()), title, chapters),
    )
}

pub(super) fn render_footnote(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let number = node
        .props
        .get("number")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .max(1) as usize;
    let note = prop_str(node, "definition")
        .or_else(|| best_body(node))
        .or_else(|| {
            node.props
                .get("footnotes")
                .and_then(Value::as_array)
                .and_then(|arr| arr.first())
                .and_then(|f| json_str(f, "text"))
        })
        .unwrap_or_else(|| "Footnote".into());
    Footnote::new(gpui::ElementId::from(eid.clone()), number, note).into_any_element()
}
