use super::*;

pub(super) fn render_api_request_builder(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let open_key = devtools_str(node, "open");
    let req_val = devtools_val(node, "requests")
        .and_then(Value::as_array)
        .and_then(|arr| {
            open_key
                .as_deref()
                .and_then(|ok| {
                    arr.iter()
                        .find(|r| json_str(r, "key").as_deref() == Some(ok))
                })
                .or_else(|| arr.first())
        });

    let request = if let Some(r) = req_val {
        let mut req = ApiRequest::new(
            json_str(r, "key").unwrap_or_else(|| node.id.clone()),
            parse_method(json_str(r, "method").as_deref()),
            json_str(r, "url").unwrap_or_else(|| "/".into()),
        );
        req.params = r
            .get("params")
            .and_then(Value::as_array)
            .map(|ps| {
                ps.iter()
                    .map(|p| {
                        (
                            json_str(p, "key").unwrap_or_default(),
                            json_str(p, "value").unwrap_or_default(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        req.headers = r
            .get("headers")
            .and_then(Value::as_array)
            .map(|hs| {
                hs.iter()
                    .map(|h| {
                        (
                            json_str(h, "key").unwrap_or_default(),
                            json_str(h, "value").unwrap_or_default(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        req.body = json_str(r, "body").unwrap_or_default().into();
        if let Some(auth) = r.get("auth") {
            match json_str(auth, "type")
                .unwrap_or_default()
                .to_ascii_lowercase()
                .as_str()
            {
                "bearer" => {
                    req.auth = Auth::Bearer(json_str(auth, "token").unwrap_or_default().into())
                }
                "basic" => {
                    req.auth = Auth::Basic {
                        user: json_str(auth, "user").unwrap_or_default().into(),
                        password: json_str(auth, "password").unwrap_or_default().into(),
                    }
                }
                _ => {}
            }
        }
        req
    } else {
        ApiRequest::new(
            node.id.clone(),
            parse_method(prop_str(node, "method").as_deref()),
            prop_str(node, "endpoint").unwrap_or_else(|| "/api/resource".into()),
        )
    };

    let active_env = devtools_str(node, "environment");
    let vars: Vec<(SharedString, SharedString)> = devtools_val(node, "environments")
        .and_then(Value::as_array)
        .and_then(|envs| {
            active_env
                .as_deref()
                .and_then(|ek| {
                    envs.iter()
                        .find(|e| json_str(e, "key").as_deref() == Some(ek))
                })
                .or_else(|| envs.first())
        })
        .and_then(|e| e.get("variables"))
        .and_then(Value::as_array)
        .map(|vs| {
            vs.iter()
                .map(|v| {
                    (
                        json_str(v, "key").unwrap_or_default().into(),
                        json_str(v, "value").unwrap_or_default().into(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();

    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    let disabled = prop_disabled(node);
    ApiRequestBuilder::new(gpui::ElementId::from(eid.clone()), request)
        .variables(vars)
        .disabled(disabled)
        .on_send(move |req, _, cx| {
            emit_event(
                &v,
                &nid,
                &ntype,
                "ely:action",
                json!({ "method": req.method.name(), "url": req.address() }),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_connection_manager(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let conns: Vec<Connection> = devtools_val(node, "connections")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, connection)| connection_from_value(connection, format!("conn-{ix}")))
                .collect()
        })
        .unwrap_or_default();

    let selected = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| devtools_str(node, "selected"));
    let disabled = prop_disabled(node);
    let initial_editing = devtools_val(node, "editing")
        .map(|editing| connection_from_value(editing, "new"))
        .or_else(|| conns.first().cloned())
        .unwrap_or_else(|| new_connection(0));
    let state = window.use_keyed_state(
        (
            gpui::ElementId::from(eid.clone()),
            "connection-manager-state",
        ),
        cx,
        |_, _| ConnectionManagerState {
            selected: selected.clone().map(Into::into),
            editing: initial_editing,
            revision: 0,
            serial: 0,
        },
    );
    let current = state.read(cx).clone();
    let test = connection_test_state(node);
    let manager_state = state.clone();
    let edit_state = state.clone();
    let new_state = state.clone();
    let v_select = view.clone();
    let v_open = view.clone();
    let v_remove = view.clone();
    let v_test = view.clone();
    let v_save = view.clone();
    let select_key = state_key.to_owned();
    let open_key = state_key.to_owned();
    let remove_key = state_key.to_owned();
    let test_key = state_key.to_owned();
    let save_key = state_key.to_owned();
    let event_node = node.node_type.clone();
    let open_node = event_node.clone();
    let remove_node = event_node.clone();
    let test_node = event_node.clone();
    let save_node = event_node.clone();
    let connections = conns.clone();
    let form = ConnectionForm::new(
        gpui::ElementId::from(SharedString::from(format!(
            "{eid}-connection-form-{}",
            current.revision
        ))),
        current.editing,
    )
    .disabled(disabled)
    .when_some(test, |form, test| form.test(test))
    .on_test(move |connection, _, cx| {
        emit_event(
            &v_test,
            &test_key,
            &test_node,
            "ely:action",
            json!({ "action": "test-connection", "connection": connection_payload(&connection) }),
            cx,
        );
    })
    .on_save(move |connection, _, cx| {
        emit_event(
            &v_save,
            &save_key,
            &save_node,
            "ely:action",
            json!({ "action": "save-connection", "connection": connection_payload(&connection) }),
            cx,
        );
    });
    let list = ConnectionManager::new(gpui::ElementId::from(eid.clone()), conns)
        .disabled(disabled)
        .selected(current.selected)
        .on_select(move |k, _, cx| {
            manager_state.update(cx, |state, cx| {
                state.selected = Some(k.clone());
                cx.notify();
            });
            emit_event(
                &v_select,
                &select_key,
                &event_node,
                "ely:action",
                json!({ "action": "select-connection", "key": k.as_ref() }),
                cx,
            );
        })
        .on_open(move |k, _, cx| {
            emit_event(
                &v_open,
                &open_key,
                &open_node,
                "ely:action",
                json!({ "action": "open-connection", "key": k.as_ref() }),
                cx,
            );
        })
        .on_edit(move |key, _, cx| {
            if let Some(connection) = connections.iter().find(|connection| connection.key == *key) {
                edit_state.update(cx, |state, cx| {
                    state.editing = connection.clone();
                    state.revision += 1;
                    cx.notify();
                });
            }
        })
        .on_remove(move |key, _, cx| {
            emit_event(
                &v_remove,
                &remove_key,
                &remove_node,
                "ely:action",
                json!({ "action": "remove-connection", "key": key.as_ref() }),
                cx,
            );
        })
        .on_new(move |_, cx| {
            new_state.update(cx, |state, cx| {
                state.revision += 1;
                state.serial += 1;
                state.editing = new_connection(state.serial);
                cx.notify();
            });
        });
    let compact = cx.theme().touch_mode
        && window.viewport_size().width
            < cx.theme()
                .touch_compact_width()
                .max(window.rem_size() * 30.);
    if compact {
        v_stack()
            .gap_3()
            .child(list)
            .child(div().min_w_0().w_full().child(form))
            .into_any_element()
    } else {
        h_stack()
            .items_start()
            .gap_4()
            .child(div().flex_1().min_w_0().child(list))
            .child(div().flex_1().min_w_0().child(form))
            .into_any_element()
    }
}

pub(super) fn render_container_list(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let containers: Vec<Container> = devtools_val(node, "containers")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, c)| {
                    let key = json_str(c, "key")
                        .or_else(|| json_str(c, "id"))
                        .unwrap_or_else(|| format!("ctr-{ix}"));
                    let name = json_str(c, "name").unwrap_or_else(|| key.clone());
                    let image = json_str(c, "image").unwrap_or_else(|| "image:latest".into());
                    let exit_code = c.get("exitCode").and_then(Value::as_i64).unwrap_or(0) as i32;
                    let state_str = json_str(c, "state")
                        .or_else(|| json_str(c, "status"))
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    let state = match state_str.as_str() {
                        "paused" => ContainerState::Paused,
                        "restarting" => ContainerState::Restarting,
                        "exited" | "stopped" => ContainerState::Exited(exit_code),
                        _ => ContainerState::Running,
                    };
                    let ports = match c.get("ports") {
                        Some(Value::Array(ps)) => ps
                            .iter()
                            .filter_map(Value::as_str)
                            .map(|s| s.to_owned().into())
                            .collect(),
                        Some(Value::String(s)) if !s.is_empty() => vec![s.clone().into()],
                        _ => Vec::new(),
                    };
                    let cpu = c
                        .get("cpu")
                        .and_then(value_to_f64)
                        .filter(|f| f.is_finite() && *f >= 0.0)
                        .unwrap_or(0.0) as f32;
                    Container {
                        key: key.into(),
                        name: name.into(),
                        image: image.into(),
                        state,
                        ports,
                        cpu,
                        memory: parse_human_bytes(c.get("memory")),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let v1 = view.clone();
    let v2 = view.clone();
    let (nid1, nid2) = (node.id.clone(), node.id.clone());
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());
    let disabled = prop_disabled(node);
    ContainerList::new(gpui::ElementId::from(eid.clone()), containers)
        .disabled(disabled)
        .on_toggle(move |k, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "toggle": k.as_ref() }),
                cx,
            );
        })
        .on_restart(move |k, _, cx| {
            emit_event(
                &v2,
                &nid2,
                &nt2,
                "ely:action",
                json!({ "restart": k.as_ref() }),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_devtools_document_viewer(
    node: &ScreenNode,
    eid: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let search = keyed_text_input(
        eid,
        "doc-search",
        "Filter keys...",
        "",
        disabled,
        window,
        cx,
    );
    if let Some(json_text) = devtools_str(node, "json") {
        return JsonViewer::new(gpui::ElementId::from(eid.clone()), json_text, &search)
            .disabled(disabled)
            .into_any_element();
    }
    if let Some(yaml_text) = devtools_str(node, "yaml") {
        return YamlViewer::new(gpui::ElementId::from(eid.clone()), yaml_text, &search)
            .disabled(disabled)
            .into_any_element();
    }
    if let Some(xml_text) = devtools_str(node, "xml") {
        return XmlViewer::new(gpui::ElementId::from(eid.clone()), xml_text)
            .disabled(disabled)
            .into_any_element();
    }
    let fallback = prop_str(node, "value").unwrap_or_else(|| "{}".into());
    JsonViewer::new(gpui::ElementId::from(eid.clone()), fallback, &search)
        .disabled(disabled)
        .into_any_element()
}

pub(super) fn render_devtools_json_viewer(
    node: &ScreenNode,
    eid: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let search = keyed_text_input(
        eid,
        "json-search",
        "Filter keys...",
        "",
        disabled,
        window,
        cx,
    );
    let json = devtools_str(node, "json")
        .or_else(|| prop_str(node, "value"))
        .unwrap_or_else(|| "{}".into());
    let mut fields = v_stack().gap_1();
    for (index, field) in node
        .props
        .get("fields")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let name = json_str(field, "name").unwrap_or_default();
        let kind = json_str(field, "type").unwrap_or_default();
        let value = json_str(field, "value").unwrap_or_default();
        fields = fields.child(
            div()
                .debug_selector({
                    let selector = format!("devtools-json-field-{index}");
                    move || selector
                })
                .flex()
                .flex_wrap()
                .gap_2()
                .child(name)
                .child(kind)
                .child(value),
        );
    }
    v_stack()
        .gap_2()
        .child(
            div()
                .debug_selector(|| "devtools-json-viewer".into())
                .child(
                    JsonViewer::new(gpui::ElementId::from(eid.clone()), json, &search)
                        .disabled(disabled),
                ),
        )
        .child(fields)
        .into_any_element()
}

pub(super) fn render_graphql_explorer(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let types: Vec<SchemaType> = devtools_val(node, "types")
        .or_else(|| node.props.get("schemaTypes"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, t)| {
                    let kind = match json_str(t, "kind")
                        .unwrap_or_default()
                        .to_ascii_lowercase()
                        .as_str()
                    {
                        "input" => TypeKind::Input,
                        "enum" => TypeKind::Enum,
                        "scalar" => TypeKind::Scalar,
                        _ => TypeKind::Object,
                    };
                    let fields = t
                        .get("fields")
                        .and_then(Value::as_array)
                        .map(|fs| {
                            fs.iter()
                                .map(|f| {
                                    (
                                        json_str(f, "name").unwrap_or_default().into(),
                                        json_str(f, "type").unwrap_or_default().into(),
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    SchemaType {
                        name: json_str(t, "name")
                            .unwrap_or_else(|| format!("Type{ix}"))
                            .into(),
                        kind,
                        fields,
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let q_text = devtools_str(node, "query").unwrap_or_else(|| "query { __typename }".into());
    let vars_text = devtools_str(node, "variables")
        .or_else(|| prop_str(node, "variablesJSON"))
        .unwrap_or_else(|| "{}".into());
    let query = keyed_code_editor(eid, "gql-query", &q_text, "GraphQL", window, cx);
    let variables = keyed_code_editor(eid, "gql-vars", &vars_text, "JSON", window, cx);
    let search = keyed_text_input(eid, "gql-search", "Filter answer...", "", false, window, cx);

    let v1 = view.clone();
    let v2 = view.clone();
    let nid = node.id.clone();
    let sk = state_key.to_owned();
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());

    let mut explorer = GraphQLExplorer::new(
        gpui::ElementId::from(eid.clone()),
        types,
        &query,
        &variables,
        &search,
        move |q, vars, _, cx| {
            emit_event(
                &v1,
                &nid,
                &nt1,
                "ely:action",
                json!({ "query": q, "variables": vars }),
                cx,
            );
        },
    )
    .on_pick(move |path, _, cx| {
        emit_event(&v2, &sk, &nt2, "change", json!(path.as_ref()), cx);
    });
    explorer = explorer.disabled(disabled);

    if let Some(ans) = devtools_str(node, "answer").or_else(|| prop_str(node, "responseJSON")) {
        explorer = explorer.answer(ans);
    }
    sized_box(340., explorer)
}

pub(super) fn render_redis_key_browser(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let keys: Vec<RedisKey> = devtools_val(node, "keys")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, item)| {
                    let key = json_str(item, "key").unwrap_or_else(|| format!("key:{ix}"));
                    let kind = json_str(item, "type")
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    let raw_val = item.get("value");
                    let value = match kind.as_str() {
                        "hash" => {
                            let pairs = raw_val
                                .and_then(Value::as_array)
                                .map(|ps| {
                                    ps.iter()
                                        .map(|p| {
                                            (
                                                json_str(p, "key").unwrap_or_default().into(),
                                                json_str(p, "value").unwrap_or_default().into(),
                                            )
                                        })
                                        .collect()
                                })
                                .unwrap_or_else(|| {
                                    vec![(
                                        "value".into(),
                                        json_str(item, "preview").unwrap_or_default().into(),
                                    )]
                                });
                            RedisValue::Hash(pairs)
                        }
                        "list" => RedisValue::List(
                            raw_val
                                .and_then(Value::as_array)
                                .map(|xs| {
                                    xs.iter()
                                        .filter_map(Value::as_str)
                                        .map(|s| s.to_owned().into())
                                        .collect()
                                })
                                .unwrap_or_default(),
                        ),
                        "set" => RedisValue::Set(
                            raw_val
                                .and_then(Value::as_array)
                                .map(|xs| {
                                    xs.iter()
                                        .filter_map(Value::as_str)
                                        .map(|s| s.to_owned().into())
                                        .collect()
                                })
                                .unwrap_or_default(),
                        ),
                        "zset" => RedisValue::Sorted(
                            raw_val
                                .and_then(Value::as_array)
                                .map(|xs| {
                                    xs.iter()
                                        .map(|x| {
                                            (
                                                json_str(x, "key").unwrap_or_default().into(),
                                                x.get("value")
                                                    .and_then(value_to_f64)
                                                    .filter(|f| f.is_finite())
                                                    .unwrap_or(0.0),
                                            )
                                        })
                                        .collect()
                                })
                                .unwrap_or_default(),
                        ),
                        _ => RedisValue::Text(
                            json_str(item, "value")
                                .or_else(|| json_str(item, "preview"))
                                .unwrap_or_default()
                                .into(),
                        ),
                    };
                    RedisKey {
                        key: key.into(),
                        value,
                        ttl: item.get("ttl").and_then(Value::as_u64),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let pat = prop_str(node, "query").unwrap_or_default();
    let pattern = keyed_text_input(eid, "redis-pat", "Pattern (*)", &pat, false, window, cx);
    let selected = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| devtools_str(node, "selected"));
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();

    RedisKeyBrowser::new(gpui::ElementId::from(eid.clone()), keys, &pattern)
        .selected(selected)
        .on_select(move |k, _, cx| {
            emit_event(&v, &sk, &ntype, "change", json!(k.as_ref()), cx);
        })
        .into_any_element()
}

pub(super) fn render_regex_tester(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let pattern = devtools_str(node, "pattern").unwrap_or_default();
    let sample = devtools_str(node, "text").unwrap_or_default();
    RegexTester::new(gpui::ElementId::from(eid.clone()), pattern, sample)
        .disabled(prop_disabled(node))
        .into_any_element()
}
