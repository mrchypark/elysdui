use super::*;

pub(super) fn render_schema_tree(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let schemas: Vec<Schema> = devtools_val(node, "schemas")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, s)| {
                    let tables = s
                        .get("tables")
                        .and_then(Value::as_array)
                        .map(|ts| {
                            ts.iter()
                                .enumerate()
                                .map(|(tix, t)| {
                                    let fields = t
                                        .get("fields")
                                        .and_then(Value::as_array)
                                        .map(|fs| {
                                            fs.iter()
                                                .enumerate()
                                                .map(|(fix, f)| parse_db_field(f, fix))
                                                .collect::<Vec<_>>()
                                        })
                                        .unwrap_or_default();
                                    let mut table = DbTable::new(
                                        json_str(t, "name")
                                            .unwrap_or_else(|| format!("table_{tix}")),
                                        fields,
                                    );
                                    if t.get("view").and_then(Value::as_bool) == Some(true) {
                                        table = table.view();
                                    }
                                    table
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    Schema {
                        name: json_str(s, "name")
                            .unwrap_or_else(|| format!("schema_{ix}"))
                            .into(),
                        tables,
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let open: Vec<String> = devtools_val(node, "open")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let selected: Vec<String> = view_state
        .value(state_key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();

    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    sized_box(
        280.,
        SchemaTree::new(gpui::ElementId::from(eid.clone()), schemas)
            .open(open)
            .selected(selected)
            .disabled(disabled)
            .on_select(move |keys, _, cx| {
                let vals: Vec<&str> = keys.iter().map(|k| k.as_ref()).collect();
                emit_event(&v, &sk, &ntype, "change", json!(vals), cx);
            }),
    )
}

pub(super) fn render_table_structure_editor(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let raw_fields = devtools_val(node, "fields")
        .or_else(|| node.props.get("columns"))
        .and_then(Value::as_array);
    let fields: Vec<Field> = raw_fields
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, f)| parse_db_field(f, ix))
                .collect()
        })
        .unwrap_or_default();
    let sources: Vec<Value> = raw_fields.cloned().unwrap_or_default();
    let indexes: Vec<Index> = devtools_val(node, "indexes")
        .and_then(Value::as_array)
        .map(|indexes| {
            indexes
                .iter()
                .enumerate()
                .map(|(ix, index)| parse_db_index(index, ix))
                .collect()
        })
        .unwrap_or_default();
    let state = node.props.get("devtools").cloned().unwrap_or_else(|| {
        json!({
            "fields": sources.clone(),
            "indexes": devtools_val(node, "indexes").cloned().unwrap_or_else(|| json!([])),
        })
    });
    let draft = window.use_keyed_state(
        (gpui::ElementId::from(eid.clone()), "table-structure-draft"),
        cx,
        |_, _| TableStructureDraft {
            fields,
            sources,
            indexes,
            state,
        },
    );
    let current = draft.read(cx);
    let fields = current.fields.clone();
    let index_fields: Vec<SharedString> = fields.iter().map(|field| field.name.clone()).collect();
    let indexes = current.indexes.clone();
    drop(current);
    let disabled = prop_disabled(node);
    let (field_view, create_view, drop_view) = (view.clone(), view.clone(), view.clone());
    let (field_key, create_key, drop_key) = (
        state_key.to_owned(),
        state_key.to_owned(),
        state_key.to_owned(),
    );
    let (field_type, create_type, drop_type) = (
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
    );
    let field_draft = draft.clone();
    let create_draft = draft.clone();
    let drop_draft = draft.clone();
    div()
        .w_full()
        .min_w_0()
        .child(
            TableStructureEditor::new(
                gpui::ElementId::from(eid.clone()),
                fields,
                move |updated, _, cx| {
                    let (fields, state) = field_draft.update(cx, |draft, cx| {
                        let sources =
                            table_structure_sources(&draft.fields, &draft.sources, &updated);
                        draft.fields = updated;
                        draft.sources = sources;
                        cx.notify();
                        table_structure_state_fields(draft)
                    });
                    emit_event(
                        &field_view,
                        &field_key,
                        &field_type,
                        "ely:action",
                        json!({
                            "action": "edit-table-structure",
                            "fields": fields,
                        }),
                        cx,
                    );
                    emit_event(
                        &field_view,
                        &field_key,
                        &field_type,
                        "ely:change",
                        json!({
                            "name": "devtools",
                            "value": state,
                        }),
                        cx,
                    );
                },
            )
            .disabled(disabled),
        )
        .child(
            IndexManager::new(
                (gpui::ElementId::from(eid.clone()), "indexes"),
                indexes,
                index_fields,
                move |index, _, cx| {
                    create_draft.update(cx, |draft, cx| {
                        draft.indexes.push(index.clone());
                        table_structure_state_indexes(draft);
                        cx.notify();
                    });
                    emit_event(
                        &create_view,
                        &create_key,
                        &create_type,
                        "ely:action",
                        json!({
                            "action": "create-index",
                            "index": table_structure_index_payload(index),
                        }),
                        cx,
                    );
                },
                move |name, _, cx| {
                    drop_draft.update(cx, |draft, cx| {
                        draft.indexes.retain(|index| index.name != *name);
                        table_structure_state_indexes(draft);
                        cx.notify();
                    });
                    emit_event(
                        &drop_view,
                        &drop_key,
                        &drop_type,
                        "ely:action",
                        json!({
                            "action": "drop-index",
                            "name": name.as_ref(),
                        }),
                        cx,
                    );
                },
            )
            .disabled(disabled),
        )
        .into_any_element()
}

pub(super) fn render_websocket_console(
    node: &ScreenNode,
    eid: &SharedString,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let url = devtools_str(node, "url")
        .or_else(|| prop_str(node, "endpoint"))
        .unwrap_or_else(|| "wss://localhost/socket".into());
    let state = match devtools_str(node, "state")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "open" | "connected" => SocketState::Open,
        "opening" | "connecting" => SocketState::Opening,
        _ => SocketState::Closed,
    };
    let now = parse_ts(devtools_str(node, "now").as_deref());
    let messages: Vec<SocketMessage> = devtools_val(node, "messages")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|m| {
                    let direction = match json_str(m, "direction")
                        .unwrap_or_default()
                        .to_ascii_lowercase()
                        .as_str()
                    {
                        "sent" | "out" => Direction::Sent,
                        "received" | "in" => Direction::Received,
                        _ => Direction::Note,
                    };
                    SocketMessage {
                        direction,
                        text: json_str(m, "text").unwrap_or_default().into(),
                        at: parse_ts(json_str(m, "at").as_deref()),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let draft = keyed_text_input(eid, "ws-draft", "Send message...", "", false, window, cx);
    let v1 = view.clone();
    let v2 = view.clone();
    let (nid1, nid2) = (node.id.clone(), node.id.clone());
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());

    let mut console = WebSocketConsole::new(
        gpui::ElementId::from(eid.clone()),
        url,
        state,
        messages,
        &draft,
        now,
        move |msg, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "send": msg.as_ref() }),
                cx,
            );
        },
    )
    .on_toggle(move |_, cx| {
        emit_event(&v2, &nid2, &nt2, "ely:action", json!("toggle"), cx);
    });
    console = console.disabled(disabled);
    console.into_any_element()
}
