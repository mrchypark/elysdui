use super::*;

// ============================================================================
// debug
// ============================================================================

pub(super) fn render_breakpoint_list(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let disabled = prop_disabled(node);
    let points: Vec<Breakpoint> = node
        .props
        .get("breakpoints")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, item)| Breakpoint {
                    path: json_str(item, "file")
                        .or_else(|| json_str(item, "path"))
                        .unwrap_or_else(|| format!("src/file_{ix}.rs"))
                        .into(),
                    line: item
                        .get("line")
                        .and_then(Value::as_u64)
                        .unwrap_or((ix + 1) as u64)
                        .max(1) as usize,
                    enabled: item.get("enabled").and_then(Value::as_bool).unwrap_or(true),
                    condition: json_str(item, "condition")
                        .filter(|s| !s.is_empty())
                        .map(Into::into),
                    hits: item.get("hits").and_then(Value::as_u64).unwrap_or(0) as usize,
                })
                .collect()
        })
        .unwrap_or_default();

    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    let v1 = view.clone();
    let v2 = view.clone();
    let v3 = view.clone();
    let (nid1, nid2, nid3) = (nid.clone(), nid.clone(), nid);
    let (nt1, nt2, nt3) = (ntype.clone(), ntype.clone(), ntype);

    BreakpointList::new(gpui::ElementId::from(eid.clone()), points)
        .disabled(disabled)
        .on_toggle(move |ix, enabled, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "toggle": ix, "enabled": enabled }),
                cx,
            );
        })
        .on_open(move |ix, _, cx| {
            emit_event(&v2, &nid2, &nt2, "ely:action", json!({ "open": ix }), cx);
        })
        .on_remove(move |ix, _, cx| {
            emit_event(&v3, &nid3, &nt3, "ely:action", json!({ "remove": ix }), cx);
        })
        .into_any_element()
}

pub(super) fn render_debug_toolbar(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let status = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| prop_str(node, "status"))
        .or_else(|| prop_str(node, "state"))
        .unwrap_or_default();
    let state = if status.eq_ignore_ascii_case("running") {
        DebugState::Running
    } else {
        DebugState::Paused
    };
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    DebugToolbar::new(gpui::ElementId::from(eid.clone()), state)
        .disabled(disabled)
        .on_command(move |cmd, _, cx| {
            emit_event(
                &v,
                &nid,
                &ntype,
                "ely:action",
                json!(format!("{cmd:?}")),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_network_inspector(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let mut selected_idx = view_state
        .value(state_key)
        .and_then(Value::as_u64)
        .map(|n| n as usize);
    let requests: Vec<Request> = node
        .props
        .get("requests")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, item)| {
                    if selected_idx.is_none()
                        && item.get("selected").and_then(Value::as_bool) == Some(true)
                    {
                        selected_idx = Some(ix);
                    }
                    let status = item
                        .get("status")
                        .and_then(Value::as_u64)
                        .and_then(|s| u16::try_from(s).ok());
                    let start = item
                        .get("start")
                        .and_then(value_to_f64)
                        .filter(|f| f.is_finite() && *f >= 0.0)
                        .unwrap_or(0.0);
                    let duration = item
                        .get("duration")
                        .and_then(value_to_f64)
                        .filter(|f| f.is_finite() && *f >= 0.0)
                        .unwrap_or(0.0);
                    let headers = item
                        .get("headers")
                        .and_then(Value::as_array)
                        .map(|hs| {
                            hs.iter()
                                .map(|h| {
                                    (
                                        json_str(h, "name")
                                            .or_else(|| json_str(h, "key"))
                                            .unwrap_or_default()
                                            .into(),
                                        json_str(h, "value").unwrap_or_default().into(),
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    Request {
                        method: json_str(item, "method")
                            .unwrap_or_else(|| "GET".into())
                            .into(),
                        url: json_str(item, "url")
                            .or_else(|| json_str(item, "name"))
                            .unwrap_or_else(|| "/".into())
                            .into(),
                        status,
                        kind: json_str(item, "kind")
                            .unwrap_or_else(|| "fetch".into())
                            .into(),
                        size: parse_human_bytes(item.get("size")),
                        start,
                        duration,
                        headers,
                        body: json_str(item, "body").map(Into::into),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let mut inspector = NetworkInspector::new(gpui::ElementId::from(eid.clone()), requests);
    if let Some(query) = prop_str(node, "query") {
        inspector = inspector.query(query);
    }
    if let Some(ix) = selected_idx {
        inspector = inspector.selected(ix);
    }
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    inspector
        .on_select(move |ix, _, cx| {
            emit_event(&v, &sk, &ntype, "change", json!(ix), cx);
        })
        .into_any_element()
}

pub(super) fn render_debug_hex_viewer(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut bytes = Vec::new();
    let mut selected = Vec::new();
    let mut base = None;
    for row in node
        .props
        .get("hexRows")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if base.is_none() {
            base = row
                .get("address")
                .and_then(Value::as_str)
                .and_then(|address| u64::from_str_radix(address.trim_start_matches("0x"), 16).ok());
        }
        for cell in row
            .get("cells")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(hex) = cell.get("hex").and_then(Value::as_str)
                && let Ok(byte) = u8::from_str_radix(hex.trim(), 16)
            {
                let index = bytes.len();
                bytes.push(byte);
                if cell.get("selected").and_then(Value::as_bool) == Some(true) {
                    selected.push(index);
                }
            }
        }
    }
    let max_base = u64::MAX.saturating_sub(bytes.len() as u64);
    let mut viewer = HexViewer::new(gpui::ElementId::from(eid.clone()), bytes)
        .base(base.unwrap_or_default().min(max_base));
    if let Some(start) = selected.first().copied() {
        let count = selected
            .iter()
            .copied()
            .enumerate()
            .take_while(|(offset, index)| *index == start + *offset)
            .count();
        viewer = viewer.selected(start..start + count);
    }
    let disabled = prop_disabled(node);
    if !disabled {
        let v = view.clone();
        let sk = state_key.to_owned();
        let ntype = node.node_type.clone();
        viewer = viewer.on_select(move |offset, _, cx| {
            emit_event(&v, &sk, &ntype, "change", json!(offset), cx);
        });
    }
    sized_box(280., viewer)
}

pub(super) fn render_debug_disassembly(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let mut rows = v_stack().gap_1();
    for (index, instruction) in node
        .props
        .get("instructions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let address = json_str(instruction, "address").unwrap_or_default();
        let bytes = json_str(instruction, "bytes").unwrap_or_default();
        let opcode = json_str(instruction, "opcode").unwrap_or_default();
        let source = json_str(instruction, "source").unwrap_or_default();
        let v = view.clone();
        let sk = state_key.to_owned();
        let ntype = node.node_type.clone();
        let action_address = address.clone();
        rows = rows.child(
            div()
                .debug_selector({
                    let selector = format!("debug-disassembly-row-{index}");
                    move || selector
                })
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(address)
                .child(bytes)
                .child(opcode)
                .child(div().min_w_0().child(source))
                .child(
                    Button::new(
                        SharedString::from(format!("{eid}-breakpoint-{index}")),
                        "Toggle breakpoint",
                    )
                    .debug_selector({
                        let selector = format!("debug-disassembly-breakpoint-{index}");
                        move || selector
                    })
                    .variant(ButtonVariant::Ghost)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        emit_event(
                            &v,
                            &sk,
                            &ntype,
                            "ely:action",
                            json!({ "action": "toggle-breakpoint", "value": action_address }),
                            cx,
                        );
                    }),
                ),
        );
    }
    div()
        .debug_selector(|| "debug-disassembly".into())
        .flex()
        .flex_col()
        .gap_2()
        .child(rows)
        .into_any_element()
}

pub(super) fn render_variables_panel(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    _view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut initial_open: Vec<SharedString> = Vec::new();
    let mut changed: Vec<SharedString> = Vec::new();
    let mut scopes: Vec<(SharedString, Vec<Variable>)> = node
        .props
        .get("scopes")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|sc| {
                    let sname = json_str(sc, "name").unwrap_or_else(|| "Locals".into());
                    if sc.get("open").and_then(Value::as_bool).unwrap_or(true) {
                        initial_open.push(sname.clone().into());
                    }
                    let vars = sc
                        .get("variables")
                        .and_then(Value::as_array)
                        .map(|vs| {
                            vs.iter()
                                .map(|v| parse_var(v, &sname, &mut initial_open, &mut changed))
                                .collect()
                        })
                        .unwrap_or_default();
                    (sname.into(), vars)
                })
                .collect()
        })
        .unwrap_or_default();

    if scopes.is_empty()
        && let Some(vars) = node.props.get("variables").and_then(Value::as_array)
    {
        initial_open.push("Locals".into());
        let parsed = vars
            .iter()
            .map(|v| parse_var(v, "Locals", &mut initial_open, &mut changed))
            .collect();
        scopes.push(("Locals".into(), parsed));
    }

    let open_state =
        window.use_keyed_state(SharedString::from(format!("{eid}-open")), cx, |_, _| {
            initial_open
        });
    let open_keys = open_state.read(cx).clone();
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();

    VariablesPanel::new(gpui::ElementId::from(eid.clone()), scopes)
        .open(open_keys)
        .changed(changed)
        .on_toggle(move |key, is_open, _, cx| {
            open_state.update(cx, |keys, cx| {
                if is_open {
                    if !keys.contains(key) {
                        keys.push(key.clone());
                    }
                } else {
                    keys.retain(|k| k != key);
                }
                cx.notify();
            });
            emit_event(
                &v,
                &sk,
                &ntype,
                "change",
                json!({ "key": key.as_ref(), "open": is_open }),
                cx,
            );
        })
        .into_any_element()
}
