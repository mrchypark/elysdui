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
        "agent/AgentStepList"
            | "agent/ArtifactPanel"
            | "agent/BrowserPreview"
            | "agent/FileChangeCard"
            | "agent/MCPServerList"
            | "CheckpointList"
            | "agent/CheckpointList"
            | "agent/MemoryPanel"
            | "agent/SandboxStatus"
            | "agent/ToolApprovalDialog"
            | "agent/ToolCallCard"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();

    let el: AnyElement = match kind {
        // ---- agent ----
        "agent/AgentStepList" => {
            let steps: Vec<AgentStep> = extract_item_objects(node)
                .into_iter()
                .map(|item| AgentStep {
                    title: obj_str(&item, &["label", "title"])
                        .unwrap_or_else(|| "Step".into())
                        .into(),
                    state: parse_step_state(obj_str(&item, &["status", "state"]).as_deref()),
                    detail: obj_str(&item, &["content", "description", "text"]).map(Into::into),
                    took: item
                        .get("tookMs")
                        .and_then(value_to_f64)
                        .filter(|v| v.is_finite() && *v >= 0.0)
                        .map(|ms| Duration::from_millis(ms as u64)),
                })
                .collect();
            AgentStepList::new(eid, steps).into_any_element()
        }
        "agent/ArtifactPanel" => {
            let title = non_empty_or(&best_title(node), "Artifact");
            let mut panel = ArtifactPanel::new(
                gpui::ElementId::from(eid.clone()),
                title,
                IconName::FileText,
            );
            let preview = best_body(node);
            let source = prop_str(node, "source");
            if let Some(p) = &preview {
                panel = panel.preview(Paragraph::new(p.clone()));
            }
            if let Some(s) = &source {
                panel = panel.source(
                    CodeBlock::new((gpui::ElementId::from(eid.clone()), "src"), s.clone())
                        .disabled(prop_disabled(node)),
                );
            }
            if preview.is_none() && source.is_none() {
                panel = panel.preview(Paragraph::new("Artifact"));
            }
            panel = panel.disabled(prop_disabled(node));
            let opts = arr_objs(node, "options");
            if opts.len() > 1 {
                let current = opts
                    .iter()
                    .position(|o| obj_bool(o, "selected"))
                    .unwrap_or(0)
                    .min(opts.len() - 1);
                let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
                panel = panel.version(current, opts.len(), move |ix, _, cx| {
                    emit_event(&v, &sk, &nt, "change", json!(ix), cx);
                });
            }
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            panel
                .on_copy(move |_, cx| {
                    emit_event(&v1, &nid1, &nt1, "ely:action", json!("copy"), cx);
                })
                .on_download(move |_, cx| {
                    emit_event(&v2, &nid2, &nt2, "ely:action", json!("download"), cx);
                })
                .into_any_element()
        }
        "agent/BrowserPreview" => {
            let url = prop_str(node, "url").unwrap_or_else(|| "https://example.com".into());
            let frame_objs = arr_objs(node, "frames");
            let mut shown = 0usize;
            let mut frames: Vec<String> = frame_objs
                .iter()
                .enumerate()
                .filter_map(|(ix, f)| {
                    if obj_bool(f, "active") {
                        shown = ix;
                    }
                    obj_str(f, &["src", "url", "value"])
                })
                .collect();
            if frames.is_empty() {
                frames.extend(prop_str(node, "src"));
            }
            let fallback = best_body(node)
                .or_else(|| prop_str(node, "alt"))
                .or_else(|| prop_str(node, "title"));
            let shown = view_state
                .value(&state_key)
                .and_then(Value::as_u64)
                .and_then(|value| usize::try_from(value).ok())
                .unwrap_or(shown);
            let shown = shown.min(frames.len().saturating_sub(1));
            let mut bp =
                BrowserPreview::new(eid, url, frames, shown).loading(prop_bool(node, "loading"));
            if let Some(fallback) = fallback {
                bp = bp.fallback(Paragraph::new(fallback));
            }
            if !prop_disabled(node) && !prop_bool(node, "readonly") {
                let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
                bp = bp.on_show(move |ix, _, cx| {
                    emit_event(&v, &sk, &nt, "change", json!(ix), cx);
                });
            }
            if let Some(r) = prop_f64(node, "ratio").filter(|v| v.is_finite() && *v > 0.0) {
                bp = bp.ratio(r as f32);
            }
            bp.into_any_element()
        }
        "agent/FileChangeCard" => {
            let path = prop_str(node, "path").unwrap_or_else(|| "src/lib.rs".into());
            let (old, new) = if let Some(diff) = prop_str(node, "diff") {
                let mut o = Vec::new();
                let mut n = Vec::new();
                for line in diff.lines() {
                    if let Some(rest) = line.strip_prefix('-') {
                        o.push(rest.trim_start().to_owned());
                    } else if let Some(rest) = line.strip_prefix('+') {
                        n.push(rest.trim_start().to_owned());
                    } else {
                        o.push(line.to_owned());
                        n.push(line.to_owned());
                    }
                }
                (o.join("\n"), n.join("\n"))
            } else {
                (
                    prop_str(node, "old").unwrap_or_default(),
                    prop_str(node, "new").unwrap_or_default(),
                )
            };
            let state = match prop_str(node, "status")
                .map(|s| s.to_ascii_lowercase())
                .as_deref()
            {
                Some("accepted") => ChangeState::Accepted,
                Some("rejected") => ChangeState::Rejected,
                _ => ChangeState::Proposed,
            };
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            FileChangeCard::new(
                eid,
                FileChange {
                    path: path.into(),
                    old: old.into(),
                    new: new.into(),
                    state,
                },
            )
            .disabled(prop_disabled(node))
            .on_decide(move |accepted, _, cx| {
                emit_event(&v, &sk, &nt, "change", json!(accepted), cx);
            })
            .into_any_element()
        }
        "agent/MCPServerList" => {
            if node.node_type == "agent/ToolRegistry Panel" {
                let disabled = prop_disabled(node);
                let tool_items = arr_objs(node, "tools");
                let tool_ids: Vec<String> = tool_items
                    .iter()
                    .enumerate()
                    .map(|(ix, tool)| {
                        obj_str(tool, &["value"]).unwrap_or_else(|| format!("tool-{ix}"))
                    })
                    .collect();
                let tools: Vec<RegisteredTool> = tool_items
                    .iter()
                    .map(|tool| RegisteredTool {
                        name: obj_str(tool, &["label", "title"])
                            .unwrap_or_else(|| "Tool".into())
                            .into(),
                        source: SharedString::default(),
                        description: obj_str(tool, &["content"]).unwrap_or_default().into(),
                        access: match obj_str(tool, &["access"])
                            .unwrap_or_else(|| "allow".into())
                            .to_ascii_lowercase()
                            .as_str()
                        {
                            "ask" => ToolAccess::Ask,
                            "deny" => ToolAccess::Deny,
                            _ => ToolAccess::Allow,
                        },
                    })
                    .collect();
                let placeholder =
                    prop_str(node, "placeholder").unwrap_or_else(|| "Find a tool".into());
                let query = tool_registry_query(
                    &eid,
                    &placeholder,
                    disabled,
                    &state_key,
                    &ntype,
                    view,
                    window,
                    cx,
                );
                let query_text = query.read(cx).query.clone();
                let search = query.read(cx).input.clone();
                let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
                let registry = ToolRegistry::new(eid.clone(), tools)
                    .query(query_text)
                    .flat()
                    .disabled(disabled)
                    .empty_label(prop_str(node, "empty").unwrap_or_else(|| "No tools.".into()))
                    .empty_when_filtered(false)
                    .on_access(move |index, access, _, cx| {
                        let Some(tool_id) = tool_ids.get(index).cloned() else {
                            return;
                        };
                        let access = match access {
                            ToolAccess::Allow => "allow",
                            ToolAccess::Ask => "ask",
                            ToolAccess::Deny => "deny",
                        };
                        emit_event(
                            &v,
                            &sk,
                            &nt,
                            "ely:change",
                            json!({"name":"tool-access","value":tool_id,"access":access}),
                            cx,
                        );
                        emit_event(
                            &v,
                            &sk,
                            &nt,
                            "ely:action",
                            json!({"action":"set-tool-access","toolId":tool_id,"access":access}),
                            cx,
                        );
                    });
                div()
                    .id((gpui::ElementId::from(eid.clone()), "tool-registry"))
                    .debug_selector(|| "tool-registry-panel".into())
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .debug_selector(|| "tool-registry-search".into())
                            .child(Input::new(&search)),
                    )
                    .child(registry)
                    .into_any_element()
            } else {
                let raw = {
                    let s = arr_objs(node, "servers");
                    if s.is_empty() {
                        extract_item_objects(node)
                    } else {
                        s
                    }
                };
                let servers: Vec<McpServer> = raw
                    .into_iter()
                    .enumerate()
                    .map(|(ix, item)| {
                        let state = match obj_str(&item, &["state", "status"])
                            .map(|s| s.to_ascii_lowercase())
                            .as_deref()
                        {
                            Some("connected") => ServerState::Connected,
                            Some("connecting") => ServerState::Connecting,
                            Some("failed" | "error") => ServerState::Failed,
                            _ => ServerState::Off,
                        };
                        McpServer {
                            key: obj_str(&item, &["value", "id", "key"])
                                .unwrap_or_else(|| format!("srv-{ix}"))
                                .into(),
                            name: obj_str(&item, &["label", "name"])
                                .unwrap_or_else(|| "Server".into())
                                .into(),
                            detail: obj_str(&item, &["content", "detail", "url"])
                                .unwrap_or_default()
                                .into(),
                            state,
                            tools: item.get("tools").and_then(Value::as_u64).unwrap_or(0) as usize,
                        }
                    })
                    .collect();
                let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
                McpServerList::new(eid, servers)
                    .disabled(prop_disabled(node))
                    .on_toggle(move |key, on, _, cx| {
                        emit_event(
                            &v,
                            &sk,
                            &nt,
                            "change",
                            json!({ "server": key.as_ref(), "enabled": on }),
                            cx,
                        );
                    })
                    .into_any_element()
            }
        }
        "CheckpointList" | "agent/CheckpointList" | "agent/MemoryPanel"
            if matches!(
                node.node_type.as_str(),
                "CheckpointList" | "agent/CheckpointList"
            ) =>
        {
            let disabled = prop_disabled(node);
            let points = {
                let checkpoints = arr_objs(node, "checkpoints");
                if checkpoints.is_empty() {
                    extract_item_objects(node)
                } else {
                    checkpoints
                }
            };
            let checkpoint_keys: Vec<String> = points
                .iter()
                .enumerate()
                .map(|(ix, point)| {
                    obj_str(point, &["value", "id", "key"])
                        .unwrap_or_else(|| format!("checkpoint-{ix}"))
                })
                .collect();
            let current = points.iter().position(|point| obj_bool(point, "current"));
            let times = points
                .iter()
                .map(|point| obj_str(point, &["time"]).map(Into::into))
                .collect::<Vec<_>>();
            let checkpoints = points
                .into_iter()
                .enumerate()
                .map(|(ix, point)| Checkpoint {
                    key: checkpoint_keys[ix].clone().into(),
                    label: obj_str(&point, &["label", "content", "value"])
                        .unwrap_or_default()
                        .into(),
                    at: parse_timestamp(obj_str(&point, &["at"]).as_deref()),
                    files: point
                        .get("files")
                        .and_then(Value::as_u64)
                        .and_then(|files| usize::try_from(files).ok())
                        .unwrap_or(0),
                });
            let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
            div()
                .w_full()
                .min_w_0()
                .max_w_full()
                .child(
                    CheckpointList::with_current(eid, checkpoints, current)
                        .time_labels(times)
                        .disabled(disabled)
                        .on_rewind(move |ix, _, cx| {
                            emit_event(
                                &v,
                                &nid,
                                &nt,
                                "ely:action",
                                json!({ "rewind": checkpoint_keys[ix] }),
                                cx,
                            );
                        }),
                )
                .into_any_element()
        }
        "agent/MemoryPanel" => {
            let ph = prop_str(node, "placeholder").unwrap_or_else(|| "Remember something".into());
            let disabled = prop_disabled(node);
            let field =
                keyed_text_input(&eid, "mem-input", &ph, &ph, "", false, disabled, window, cx);
            let items = extract_item_objects(node);
            let times = items
                .iter()
                .map(|item| obj_str(item, &["time"]).map(Into::into))
                .collect::<Vec<_>>();
            let memories: Vec<Memory> = items
                .into_iter()
                .enumerate()
                .map(|(ix, item)| Memory {
                    key: obj_str(&item, &["value", "id", "key"])
                        .unwrap_or_else(|| format!("mem-{ix}"))
                        .into(),
                    text: obj_str(&item, &["content", "text", "label"])
                        .unwrap_or_default()
                        .into(),
                    source: obj_str(&item, &["source"]).map(Into::into),
                    at: parse_timestamp(obj_str(&item, &["at"]).as_deref()),
                })
                .collect();
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            div()
                .w_full()
                .min_w_0()
                .child(
                    MemoryPanel::new(eid, &field, memories)
                        .time_labels(times)
                        .disabled(disabled)
                        .on_add(move |text, _, cx| {
                            emit_event(&v1, &nid1, &nt1, "ely:action", json!({ "add": text }), cx);
                        })
                        .on_forget(move |key, _, cx| {
                            emit_event(
                                &v2,
                                &nid2,
                                &nt2,
                                "ely:action",
                                json!({ "forget": key.as_ref() }),
                                cx,
                            );
                        }),
                )
                .into_any_element()
        }
        "agent/SandboxStatus" => {
            let name = non_empty_or(&best_title(node), "Sandbox");
            let state = match prop_str(node, "status")
                .map(|s| s.to_ascii_lowercase())
                .as_deref()
            {
                Some("ready") => SandboxState::Ready,
                Some("busy" | "running") => SandboxState::Busy,
                Some("stopped") => SandboxState::Stopped,
                Some("failed" | "error") => SandboxState::Failed,
                _ => SandboxState::Starting,
            };
            let mut sb = SandboxStatus::new(eid, name, state);
            if let Some(cpu) = prop_f64(node, "cpu").filter(|v| v.is_finite()) {
                sb = sb.cpu((cpu as f32).clamp(0.0, 1.0));
            }
            if let (Some(used), Some(limit)) = (
                prop_f64(node, "memoryUsed").filter(|v| v.is_finite() && *v >= 0.0),
                prop_f64(node, "memoryLimit").filter(|v| v.is_finite() && *v > 0.0),
            ) {
                sb = sb.memory(used as u64, (limit as u64).max(1));
            }
            if let Some(secs) =
                prop_f64(node, "uptimeSeconds").filter(|v| v.is_finite() && *v >= 0.0)
            {
                sb = sb.uptime(Duration::from_secs(secs as u64));
            }
            sb.into_any_element()
        }
        "agent/ToolApprovalDialog" => {
            let tool =
                prop_str(node, "tool").unwrap_or_else(|| non_empty_or(&best_title(node), "tool"));
            let args = prop_str(node, "payload")
                .or_else(|| prop_str(node, "arguments"))
                .unwrap_or_else(|| "{}".into());
            let open = dialog_open(view_state, &state_key, node);
            let label = non_empty_or(&best_label(node), &format!("Approve {tool}"));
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
                let (v, sk, nid_d, nt) =
                    (view.clone(), state_key.clone(), nid.clone(), ntype.clone());
                let mut dlg = ToolApprovalDialog::new(eid, tool, args, move |approved, _, cx| {
                    close_dialog_and_emit(
                        &v,
                        &sk,
                        &nid_d,
                        &nt,
                        json!({ "approved": approved }),
                        cx,
                    );
                });
                if let Some(detail) = prop_str(node, "detail").or_else(|| best_body(node)) {
                    dlg = dlg.detail(detail);
                }
                stack = stack.child(dlg);
            }
            stack.into_any_element()
        }
        "agent/ToolCallCard" => {
            let name =
                prop_str(node, "tool").unwrap_or_else(|| non_empty_or(&best_title(node), "tool"));
            let status = parse_step_state(prop_str(node, "status").as_deref());
            let mut card = ToolCallCard::new(eid, name, status);
            if let Some(s) = prop_str(node, "summary").filter(|s| !s.trim().is_empty()) {
                card = card.summary(s);
            }
            if let Some(ms) = prop_f64(node, "tookMs").filter(|v| v.is_finite() && *v >= 0.0) {
                card = card.took(Duration::from_millis(ms as u64));
            }
            if let Some(args) = prop_str(node, "arguments").or_else(|| prop_str(node, "payload")) {
                card = card.arguments(args);
            }
            let result = if status == StepState::Failed {
                prop_str(node, "error").or_else(|| prop_str(node, "result"))
            } else {
                prop_str(node, "result")
            };
            if let Some(res) = result {
                card = card.result(res);
            }
            card.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
