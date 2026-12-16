use super::*;

pub(super) fn render_generative(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    _view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    let disabled = prop_disabled(node);
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();

    let el: AnyElement = match kind {
        "generative/AudioGenerationPlayer" => {
            let prompt = non_empty_or(&best_label(node), "Generated audio");
            let model = prop_str(node, "artist").unwrap_or_else(|| "Model".into());
            let peaks = parse_peaks(node);
            let length_secs = prop_f64(node, "duration").unwrap_or(30.0).max(1.0);
            let length = Duration::from_secs_f64(length_secs);
            let initial_pos = prop_f64(node, "position").unwrap_or(0.0).max(0.0);
            let initial_play = prop_bool(node, "playing");
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "audio-gen"),
                cx,
                |_, _| {
                    (
                        initial_play,
                        Duration::from_secs_f64(initial_pos).min(length),
                    )
                },
            );
            let (playing, played) = *state.read(cx);
            let mut player = AudioGenerationPlayer::new(
                gpui::ElementId::from(eid.clone()),
                prompt,
                model,
                peaks,
                length,
            )
            .played(played.min(length), playing);
            if let Some(m) = prop_f64(node, "making") {
                player = player.making(norm_share(m));
            }
            if !disabled {
                let st_tog = state.clone();
                let v_tog = view.clone();
                let sk_tog = sk.clone();
                let nt_tog = ntype.clone();
                player = player.on_toggle(move |play, _, cx| {
                    st_tog.update(cx, |s, cx| {
                        s.0 = play;
                        cx.notify();
                    });
                    emit_event(&v_tog, &sk_tog, &nt_tog, "change", json!(play), cx);
                });
                let st_seek = state.clone();
                let v_seek = view.clone();
                let sk_seek = sk.clone();
                let nt_seek = ntype.clone();
                player = player.on_seek(move |share, _, cx| {
                    let pos =
                        Duration::from_secs_f64(length.as_secs_f64() * f64::from(clamp01(share)));
                    st_seek.update(cx, |s, cx| {
                        s.1 = pos;
                        cx.notify();
                    });
                    emit_event(
                        &v_seek,
                        &sk_seek,
                        &nt_seek,
                        "change",
                        json!(pos.as_secs_f64()),
                        cx,
                    );
                });
                let v_regen = view.clone();
                let id_regen = nid.clone();
                let nt_regen = ntype.clone();
                player = player.on_regenerate(move |_, cx| {
                    emit_event(
                        &v_regen,
                        &id_regen,
                        &nt_regen,
                        "ely:action",
                        json!("regenerate"),
                        cx,
                    );
                });
                let v_dl = view.clone();
                let id_dl = nid.clone();
                let nt_dl = ntype.clone();
                player = player.on_download(move |_, cx| {
                    emit_event(&v_dl, &id_dl, &nt_dl, "ely:action", json!("download"), cx);
                });
            }
            player.into_any_element()
        }
        "generative/EmbeddingVisualizer" => {
            let mut seen_groups = HashSet::new();
            let mut groups: Vec<String> = node
                .props
                .get("groups")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .filter(|s| seen_groups.insert(s.clone()))
                        .collect()
                })
                .unwrap_or_default();
            if groups.is_empty() {
                groups = vec!["Group A".into(), "Group B".into()];
            }
            let g_len = groups.len();
            let mut points: Vec<Embedded> = parse_json_array(node, "points")
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    let key = item
                        .get("key")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("pt-{ix}"));
                    let label = item
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or(&key)
                        .to_owned();
                    let group = item
                        .get("group")
                        .and_then(Value::as_u64)
                        .map(|g| (g as usize) % g_len)
                        .unwrap_or(ix % g_len);
                    let coords = item.get("at").and_then(Value::as_array);
                    let axis = |idx: usize| -> f32 {
                        coords
                            .and_then(|c| c.get(idx))
                            .and_then(value_to_f64)
                            .map(|n| (n as f32).clamp(-1.0, 1.0))
                            .filter(|n| n.is_finite())
                            .unwrap_or(0.0)
                    };
                    Embedded {
                        key: key.into(),
                        label: label.into(),
                        group,
                        at: [axis(0), axis(1), axis(2)],
                    }
                })
                .collect();
            if points.is_empty() {
                points = vec![
                    Embedded {
                        key: "p0".into(),
                        label: "Item 1".into(),
                        group: 0,
                        at: [-0.4, 0.3, 0.1],
                    },
                    Embedded {
                        key: "p1".into(),
                        label: "Item 2".into(),
                        group: 1 % g_len,
                        at: [0.4, -0.2, -0.1],
                    },
                ];
            }
            EmbeddingVisualizer::new(gpui::ElementId::from(eid.clone()), points, groups)
                .three_dimensions(prop_bool(node, "threeDimensions"))
                .ratio(parse_ratio(node, 4.0 / 3.0))
                .into_any_element()
        }
        "generative/FineTuneJobCard" => {
            let name = non_empty_or(&best_label(node), "Fine-tune job");
            let base = prop_str(node, "value").unwrap_or_else(|| "Base model".into());
            let data = prop_str(node, "dataset").unwrap_or_else(|| "dataset.jsonl".into());
            let status = prop_str(node, "status").unwrap_or_else(|| "running".into());
            let phase = match status.to_ascii_lowercase().as_str() {
                "queued" => {
                    TunePhase::Queued(prop_f64(node, "ahead").unwrap_or(1.0).max(0.0) as usize)
                }
                "done" | "completed" => TunePhase::Done,
                "failed" => TunePhase::Failed(
                    prop_str(node, "error")
                        .unwrap_or_else(|| "Failed".into())
                        .into(),
                ),
                "canceled" | "cancelled" => TunePhase::Canceled,
                _ => {
                    let epochs = (prop_f64(node, "epochs").unwrap_or(3.0).max(1.0) as usize).max(1);
                    let epoch =
                        (prop_f64(node, "epoch").unwrap_or(1.0).max(1.0) as usize).clamp(1, epochs);
                    let share = norm_share(prop_f64(node, "progress").unwrap_or(50.0));
                    TunePhase::Running(epoch, epochs, share)
                }
            };
            let mut card =
                FineTuneJobCard::new(gpui::ElementId::from(eid.clone()), name, base, data, phase);
            let mut train = parse_f64_series(node, "trainLoss");
            let mut held = parse_f64_series(node, "heldLoss");
            let len = train.len().min(held.len());
            if len > 1 {
                train.truncate(len);
                held.truncate(len);
                card = card.loss(train, held);
            }
            if !disabled {
                let v1 = view.clone();
                let nid1 = nid.clone();
                let nt1 = ntype.clone();
                card = card.on_cancel(move |_, cx| {
                    emit_event(&v1, &nid1, &nt1, "ely:action", json!("cancel"), cx);
                });
                let v2 = view.clone();
                let nid2 = nid.clone();
                let nt2 = ntype.clone();
                card = card.on_open(move |_, cx| {
                    emit_event(&v2, &nid2, &nt2, "ely:action", json!("open"), cx);
                });
            }
            card.into_any_element()
        }
        "generative/GenerationGrid" => {
            let ratio = parse_ratio(node, 1.0);
            let mut results: Vec<Outcome> = Vec::new();
            if let Some(before) = prop_str(node, "beforeURL")
                && let Some(after) = prop_str(node, "afterURL")
            {
                results.push(Outcome::Done(before.into()));
                results.push(Outcome::Done(after.into()));
            }
            for item in extract_item_objects(node) {
                let status = item.get("status").and_then(Value::as_str).unwrap_or("done");
                match status {
                    "pending" => {
                        let p = item.get("progress").and_then(value_to_f64).map(norm_share);
                        results.push(Outcome::Pending(p));
                    }
                    "failed" => {
                        let msg = item
                            .get("content")
                            .or_else(|| item.get("error"))
                            .and_then(Value::as_str)
                            .unwrap_or("Failed");
                        results.push(Outcome::Failed(msg.to_owned().into()));
                    }
                    _ => {
                        let url = item.get("url").and_then(Value::as_str).unwrap_or("");
                        results.push(Outcome::Done(url.to_owned().into()));
                    }
                }
            }
            if results.is_empty() {
                results = vec![Outcome::Pending(Some(0.4)), Outcome::Done("".into())];
            }
            let cols = (prop_f64(node, "columns").unwrap_or(2.0).max(1.0) as u16).max(1);
            let mut grid = GenerationGrid::new(gpui::ElementId::from(eid.clone()), results, ratio)
                .columns(cols);
            if !disabled {
                let v1 = view.clone();
                let nid1 = nid.clone();
                let nt1 = ntype.clone();
                grid = grid.on_open(move |ix, _, cx| {
                    emit_event(&v1, &nid1, &nt1, "click", json!(ix), cx);
                });
                let v2 = view.clone();
                let nid2 = nid.clone();
                let nt2 = ntype.clone();
                grid = grid.on_retry(move |ix, _, cx| {
                    emit_event(&v2, &nid2, &nt2, "ely:action", json!({"retry": ix}), cx);
                });
            }
            grid.into_any_element()
        }
        "generative/GenerationQueue" => {
            let mut jobs: Vec<Job> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    let key = item
                        .get("value")
                        .or_else(|| item.get("id"))
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("job-{ix}"));
                    let prompt = item
                        .get("label")
                        .or_else(|| item.get("prompt"))
                        .and_then(Value::as_str)
                        .unwrap_or("Generation")
                        .to_owned();
                    let status = item
                        .get("status")
                        .and_then(Value::as_str)
                        .unwrap_or("queued");
                    let state = match status {
                        "running" => {
                            let share = norm_share(
                                item.get("progress").and_then(value_to_f64).unwrap_or(50.0),
                            );
                            JobState::Running(share, Some(Duration::from_secs(12)))
                        }
                        "done" => JobState::Done(Duration::from_secs(
                            item.get("duration")
                                .and_then(value_to_f64)
                                .unwrap_or(15.0)
                                .max(1.0) as u64,
                        )),
                        "failed" => JobState::Failed(
                            item.get("content")
                                .or_else(|| item.get("error"))
                                .and_then(Value::as_str)
                                .unwrap_or("Failed")
                                .to_owned()
                                .into(),
                        ),
                        _ => JobState::Queued(
                            item.get("ahead")
                                .and_then(value_to_f64)
                                .unwrap_or(0.0)
                                .max(0.0) as usize,
                        ),
                    };
                    let picture = item
                        .get("url")
                        .and_then(Value::as_str)
                        .filter(|u| !u.is_empty())
                        .map(|u| u.to_owned().into());
                    Job {
                        key: key.into(),
                        prompt: prompt.into(),
                        state,
                        picture,
                    }
                })
                .collect();
            if jobs.is_empty() {
                jobs.push(Job {
                    key: "job-0".into(),
                    prompt: non_empty_or(&best_label(node), "Queued generation").into(),
                    state: JobState::Queued(0),
                    picture: None,
                });
            }
            let mut queue = GenerationQueue::new(gpui::ElementId::from(eid.clone()), jobs);
            if !disabled {
                let v1 = view.clone();
                let id1 = nid.clone();
                let nt1 = ntype.clone();
                queue = queue.on_cancel(move |k, _, cx| {
                    emit_event(
                        &v1,
                        &id1,
                        &nt1,
                        "ely:action",
                        json!({"cancel": k.as_ref()}),
                        cx,
                    );
                });
                let v2 = view.clone();
                let id2 = nid.clone();
                let nt2 = ntype.clone();
                queue = queue.on_retry(move |k, _, cx| {
                    emit_event(
                        &v2,
                        &id2,
                        &nt2,
                        "ely:action",
                        json!({"retry": k.as_ref()}),
                        cx,
                    );
                });
                let v3 = view.clone();
                let id3 = nid.clone();
                let nt3 = ntype.clone();
                queue = queue.on_remove(move |k, _, cx| {
                    emit_event(
                        &v3,
                        &id3,
                        &nt3,
                        "ely:action",
                        json!({"remove": k.as_ref()}),
                        cx,
                    );
                });
            }
            queue.into_any_element()
        }
        "generative/InpaintCanvas" => {
            let url = prop_str(node, "url").unwrap_or_default();
            let ratio = parse_ratio(node, 1.5);
            let initial_strokes: Vec<MaskStroke> = parse_json_array(node, "strokes")
                .into_iter()
                .take(MAX_INPAINT_STROKES)
                .filter_map(|s| {
                    let pts: Vec<(f32, f32)> = s
                        .get("points")
                        .and_then(Value::as_array)?
                        .iter()
                        .take(MAX_INPAINT_POINTS_PER_STROKE)
                        .filter_map(|pt| {
                            let pair = pt.as_array()?;
                            let x = value_to_f64(pair.first()?)? as f32;
                            let y = value_to_f64(pair.get(1)?)? as f32;
                            Some((clamp01(x), clamp01(y)))
                        })
                        .collect();
                    if pts.is_empty() {
                        return None;
                    }
                    let radius = s.get("radius").and_then(value_to_f64).unwrap_or(0.05) as f32;
                    let radius = if radius.is_finite() {
                        radius.clamp(0.01, 0.2)
                    } else {
                        0.05
                    };
                    let erase = s.get("erase").and_then(Value::as_bool).unwrap_or(false);
                    Some(MaskStroke {
                        points: pts,
                        radius,
                        erase,
                    })
                })
                .collect();
            let initial_radius = prop_f64(node, "brushRadius")
                .or_else(|| prop_f64(node, "brushSize"))
                .unwrap_or(0.05) as f32;
            let initial_radius = if initial_radius.is_finite() {
                initial_radius.clamp(0.01, 0.2)
            } else {
                0.05
            };
            let initial_erase = prop_bool(node, "erase");
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "inpaint"),
                cx,
                |_, _| (initial_strokes, initial_radius, initial_erase),
            );
            let (strokes, radius, erase) = state.read(cx).clone();
            let stroke_limit_reached = strokes.len() >= MAX_INPAINT_STROKES;
            let mut canvas =
                InpaintCanvas::new(gpui::ElementId::from(eid.clone()), url, ratio, strokes)
                    .brush(radius.clamp(0.01, 0.2), erase);
            if !disabled && !stroke_limit_reached {
                let st1 = state.clone();
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                canvas = canvas.on_stroke(move |stroke, _, cx| {
                    let stroke = MaskStroke {
                        points: stroke
                            .points
                            .into_iter()
                            .take(MAX_INPAINT_POINTS_PER_STROKE)
                            .collect(),
                        radius: stroke.radius,
                        erase: stroke.erase,
                    };
                    let count = st1.update(cx, |s, cx| {
                        if !stroke.points.is_empty() && s.0.len() < MAX_INPAINT_STROKES {
                            s.0.push(stroke);
                        }
                        cx.notify();
                        s.0.len()
                    });
                    emit_event(&v1, &sk1, &nt1, "change", json!({"strokes": count}), cx);
                });
                let st2 = state.clone();
                let v2 = view.clone();
                let sk2 = sk.clone();
                let nt2 = ntype.clone();
                canvas = canvas.on_brush(move |r, er, _, cx| {
                    st2.update(cx, |s, cx| {
                        s.1 = r.clamp(0.01, 0.2);
                        s.2 = er;
                        cx.notify();
                    });
                    emit_event(
                        &v2,
                        &sk2,
                        &nt2,
                        "change",
                        json!({"radius": r, "erase": er}),
                        cx,
                    );
                });
            }
            if stroke_limit_reached {
                v_stack()
                    .gap_1()
                    .child(canvas)
                    .child(Label::new(format!(
                        "Stroke limit reached ({MAX_INPAINT_STROKES})"
                    )))
                    .into_any_element()
            } else {
                canvas.into_any_element()
            }
        }
        "generative/ModelCard" => {
            let name = non_empty_or(&best_label(node), "Model");
            let maker = prop_str(node, "maker").unwrap_or_default();
            let about = best_body(node).unwrap_or_default();
            let mut card = ModelCard::new(gpui::ElementId::from(eid.clone()), name, maker, about)
                .in_use(prop_bool(node, "inUse"));
            for item in extract_item_objects(node) {
                let k = item.get("label").and_then(Value::as_str).unwrap_or("Spec");
                let v = item.get("content").and_then(Value::as_str).unwrap_or("");
                card = card.fact(k.to_owned(), v.to_owned());
            }
            if let Some(tags) = node.props.get("tags").and_then(Value::as_array) {
                for tag in tags.iter().filter_map(Value::as_str) {
                    card = card.tag(tag.to_owned());
                }
            }
            if !disabled {
                let v = view.clone();
                let nid_u = nid.clone();
                let nt_u = ntype.clone();
                let val = prop_str(node, "value").unwrap_or_else(|| nid.clone());
                card = card.on_use(move |_, cx| {
                    emit_event(&v, &nid_u, &nt_u, "ely:action", json!(val), cx);
                });
            }
            card.into_any_element()
        }
        "generative/ModelDownloadManager" => {
            let mut downloads: Vec<Download> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    let key = item
                        .get("value")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("dl-{ix}"));
                    let name = item
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or(&key)
                        .to_owned();
                    let bytes = item
                        .get("bytes")
                        .and_then(value_to_f64)
                        .unwrap_or(1_000_000_000.0)
                        .max(1.0) as u64;
                    let status = item
                        .get("status")
                        .and_then(Value::as_str)
                        .unwrap_or("queued");
                    let share =
                        norm_share(item.get("progress").and_then(value_to_f64).unwrap_or(0.0));
                    let rate = item
                        .get("rate")
                        .and_then(value_to_f64)
                        .unwrap_or(0.0)
                        .max(0.0) as u64;
                    let state = match status {
                        "fetching" | "downloading" => DownloadState::Fetching(share, rate),
                        "paused" => DownloadState::Paused(share),
                        "done" => DownloadState::Done,
                        "failed" => DownloadState::Failed(
                            item.get("error")
                                .or_else(|| item.get("content"))
                                .and_then(Value::as_str)
                                .unwrap_or("Failed")
                                .to_owned()
                                .into(),
                        ),
                        _ => DownloadState::Queued,
                    };
                    Download {
                        key: key.into(),
                        name: name.into(),
                        bytes,
                        state,
                    }
                })
                .collect();
            if downloads.is_empty() {
                downloads.push(Download {
                    key: "model".into(),
                    name: non_empty_or(&best_label(node), "Model").into(),
                    bytes: 1_000_000_000,
                    state: DownloadState::Queued,
                });
            }
            let mut mgr = ModelDownloadManager::new(gpui::ElementId::from(eid.clone()), downloads);
            if !disabled {
                let wire = |act: &'static str| {
                    let v = view.clone();
                    let id = nid.clone();
                    let nt = ntype.clone();
                    move |k: &SharedString, _: &mut Window, cx: &mut App| {
                        emit_event(&v, &id, &nt, "ely:action", json!({act: k.as_ref()}), cx);
                    }
                };
                mgr = mgr
                    .on_pause(wire("pause"))
                    .on_resume(wire("resume"))
                    .on_cancel(wire("cancel"))
                    .on_retry(wire("retry"))
                    .on_delete(wire("delete"));
            }
            mgr.into_any_element()
        }
        "generative/ModelStatus" => {
            let items = extract_item_objects(node);
            let mut col = v_stack().gap_3();
            if items.is_empty() {
                let name = non_empty_or(&best_label(node), "Model");
                let ms =
                    ModelStatus::new(gpui::ElementId::from(eid.clone()), name, ModelState::Ready);
                col = col.child(ms);
            } else {
                for (ix, item) in items.iter().enumerate() {
                    let name = item
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or("Model")
                        .to_owned();
                    let status = item.get("status").and_then(Value::as_str).unwrap_or("idle");
                    let state = match status {
                        "ready" => ModelState::Ready,
                        "loading" => {
                            let s = norm_share(
                                item.get("progress").and_then(value_to_f64).unwrap_or(50.0),
                            );
                            ModelState::Loading(s)
                        }
                        "failed" => ModelState::Failed(
                            item.get("content")
                                .and_then(Value::as_str)
                                .unwrap_or("Failed")
                                .to_owned()
                                .into(),
                        ),
                        _ => ModelState::Idle,
                    };
                    let mut ms =
                        ModelStatus::new(SharedString::from(format!("{eid}-ms-{ix}")), name, state);
                    if let (Some(used), Some(total)) = (
                        item.get("memoryUsed").and_then(value_to_f64),
                        item.get("memoryTotal").and_then(value_to_f64),
                    ) && total > 0.0
                        && used >= 0.0
                    {
                        ms = ms.memory(used as u64, (total as u64).max(1));
                    }
                    col = col.child(ms);
                }
            }
            if let Some(readings) = node.props.get("readings").and_then(Value::as_array) {
                for (ix, r) in readings.iter().enumerate() {
                    let lbl = r.get("label").and_then(Value::as_str).unwrap_or("Metric");
                    let detail = r.get("content").and_then(Value::as_str).unwrap_or("");
                    let share = norm_share(r.get("progress").and_then(value_to_f64).unwrap_or(0.0));
                    col = col.child(
                        Meter::new(
                            SharedString::from(format!("{eid}-rd-{ix}")),
                            lbl.to_owned(),
                            share,
                        )
                        .detail(detail.to_owned()),
                    );
                }
            }
            col.into_any_element()
        }
        "generative/PromptDiff" => {
            let items = extract_item_objects(node);
            if items.is_empty() {
                let old = prop_str(node, "old").unwrap_or_else(|| "Draft prompt".into());
                let new = prop_str(node, "new")
                    .or_else(|| best_body(node))
                    .unwrap_or_else(|| "Updated prompt".into());
                PromptDiff::new(old, new).into_any_element()
            } else {
                let versions: Vec<PromptVersion> = items
                    .into_iter()
                    .enumerate()
                    .map(|(ix, item)| PromptVersion {
                        key: item
                            .get("value")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .unwrap_or_else(|| format!("v{ix}"))
                            .into(),
                        text: item
                            .get("content")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned()
                            .into(),
                        author: item
                            .get("author")
                            .and_then(Value::as_str)
                            .unwrap_or("Author")
                            .to_owned()
                            .into(),
                        at: Timestamp::now(),
                        note: item
                            .get("note")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned()
                            .into(),
                    })
                    .collect();
                let initial_chosen = prop_f64(node, "chosen").unwrap_or(0.0).max(0.0) as usize;
                let chosen_state = window.use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "chosen"),
                    cx,
                    |_, _| initial_chosen,
                );
                let chosen = (*chosen_state.read(cx)).min(versions.len().saturating_sub(1));
                let mut hist =
                    PromptVersionHistory::new(gpui::ElementId::from(eid.clone()), versions, chosen);
                if !disabled {
                    let st = chosen_state.clone();
                    let v1 = view.clone();
                    let sk1 = sk.clone();
                    let nt1 = ntype.clone();
                    hist = hist.on_choose(move |ix, _, cx| {
                        st.update(cx, |c, cx| {
                            *c = ix;
                            cx.notify();
                        });
                        emit_event(&v1, &sk1, &nt1, "change", json!(ix), cx);
                    });
                    let v2 = view.clone();
                    let id2 = nid.clone();
                    let nt2 = ntype.clone();
                    hist = hist.on_restore(move |ix, _, cx| {
                        emit_event(&v2, &id2, &nt2, "ely:action", json!({"restore": ix}), cx);
                    });
                }
                hist.into_any_element()
            }
        }
        "generative/PromptPlayground" => {
            let initial =
                prop_str(node, "value").unwrap_or_else(|| "Write notes on {topic}.".into());
            let template = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "template"),
                cx,
                |window, cx| {
                    let mut ti = TextInput::new(window, cx).placeholder("Prompt template");
                    ti.set_text(initial, cx);
                    ti
                },
            );
            let mut pg = PromptPlayground::new(gpui::ElementId::from(eid.clone()), &template)
                .running(prop_bool(node, "running"));
            if let Some(out) = prop_str(node, "output")
                && !out.is_empty()
            {
                pg = pg.output(out, 64, Duration::from_millis(420));
            }
            if !disabled {
                let v = view.clone();
                let id = nid.clone();
                let nt = ntype.clone();
                pg = pg.on_run(move |prompt, _, cx| {
                    emit_event(&v, &id, &nt, "ely:action", json!(prompt), cx);
                });
            }
            pg.into_any_element()
        }
        "generative/TTSVoicePicker" => {
            let mut voices: Vec<Voice> = Vec::new();
            let mut default_sel = prop_str(node, "selected");
            for (ix, item) in extract_item_objects(node).into_iter().enumerate() {
                let key = item
                    .get("value")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| format!("voice-{ix}"));
                if default_sel.is_none()
                    && item.get("selected").and_then(Value::as_bool) == Some(true)
                {
                    default_sel = Some(key.clone());
                }
                let tags = item
                    .get("tagItems")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_str)
                            .map(|s| SharedString::from(s.to_owned()))
                            .collect()
                    })
                    .unwrap_or_default();
                voices.push(Voice {
                    key: key.into(),
                    name: item
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or("Voice")
                        .to_owned()
                        .into(),
                    about: item
                        .get("content")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned()
                        .into(),
                    tags,
                });
            }
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "voices"),
                cx,
                |_, _| (default_sel, prop_str(node, "playing")),
            );
            let (sel, playing) = state.read(cx).clone();
            let mut picker = TTSVoicePicker::new(gpui::ElementId::from(eid.clone()), voices);
            if let Some(s) = sel {
                picker = picker.selected(s);
            }
            if let Some(p) = playing {
                picker = picker.playing(p);
            }
            if !disabled {
                let st1 = state.clone();
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                picker = picker.on_select(move |key, _, cx| {
                    st1.update(cx, |s, cx| {
                        s.0 = Some(key.to_string());
                        cx.notify();
                    });
                    emit_event(&v1, &sk1, &nt1, "change", json!(key.as_ref()), cx);
                });
                let st2 = state.clone();
                let v2 = view.clone();
                let id2 = nid.clone();
                let nt2 = ntype.clone();
                picker = picker.on_play(move |key, _, cx| {
                    let next = key.as_ref().map(|k| k.to_string());
                    st2.update(cx, |s, cx| {
                        s.1 = next.clone();
                        cx.notify();
                    });
                    emit_event(&v2, &id2, &nt2, "ely:action", json!({"play": next}), cx);
                });
            }
            picker.into_any_element()
        }
        "generative/VariationPicker" => {
            let options: Vec<(String, String, String)> = node
                .props
                .get("options")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|option| {
                    (
                        option
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                        option
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                        option
                            .get("url")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                    )
                })
                .collect();
            let initial = node
                .props
                .get("options")
                .and_then(Value::as_array)
                .and_then(|options| {
                    options.iter().rposition(|option| {
                        option.get("selected").and_then(Value::as_bool) == Some(true)
                    })
                });
            let chosen_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "chosen"),
                cx,
                |_, _| initial,
            );
            let chosen = (*chosen_state.read(cx)).filter(|index| *index < options.len());
            let pictures = options
                .iter()
                .map(|(_, _, url)| url.clone())
                .collect::<Vec<_>>();
            let labels = options
                .iter()
                .map(|(_, label, _)| label.clone())
                .collect::<Vec<_>>();
            let mut vp = match chosen {
                Some(chosen) => VariationPicker::new(
                    gpui::ElementId::from(eid.clone()),
                    pictures,
                    parse_ratio(node, 1.5),
                    chosen,
                ),
                None => VariationPicker::unselected(
                    gpui::ElementId::from(eid.clone()),
                    pictures,
                    parse_ratio(node, 1.5),
                )
                .hero(prop_str(node, "url").unwrap_or_default()),
            }
            .labels(labels);
            if !disabled {
                let st = chosen_state.clone();
                let values = options
                    .iter()
                    .map(|(value, _, _)| value.clone())
                    .collect::<Vec<_>>();
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                vp = vp.on_choose(move |ix, _, cx| {
                    st.update(cx, |c, cx| {
                        *c = Some(ix);
                        cx.notify();
                    });
                    let value = json!(values[ix]);
                    emit_event(&v1, &sk1, &nt1, "click", value.clone(), cx);
                    emit_event(&v1, &sk1, &nt1, "change", value, cx);
                });
                let subtle_action =
                    prop_str(node, "subtleAction").unwrap_or_else(|| "vary-subtle".to_owned());
                let strong_action =
                    prop_str(node, "strongAction").unwrap_or_else(|| "vary-strong".to_owned());
                let upscale_action =
                    prop_str(node, "upscaleAction").unwrap_or_else(|| "upscale".to_owned());
                let v2 = view.clone();
                let id2 = nid.clone();
                let nt2 = ntype.clone();
                vp = vp.on_vary(move |strong, _, cx| {
                    emit_event(
                        &v2,
                        &id2,
                        &nt2,
                        "ely:action",
                        json!(if strong {
                            &strong_action
                        } else {
                            &subtle_action
                        }),
                        cx,
                    );
                });
                let v3 = view.clone();
                let id3 = nid.clone();
                let nt3 = ntype.clone();
                vp = vp.on_upscale(move |_, cx| {
                    emit_event(&v3, &id3, &nt3, "ely:action", json!(upscale_action), cx);
                });
            }
            vp.into_any_element()
        }
        "generative/VideoGenerationTimeline" => {
            let mut default_sel = prop_str(node, "selected");
            let mut shots: Vec<Shot> = parse_json_array(node, "frames")
                .into_iter()
                .enumerate()
                .map(|(ix, f)| {
                    let key = f
                        .get("value")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("s{ix}"));
                    if default_sel.is_none()
                        && f.get("selected").and_then(Value::as_bool) == Some(true)
                    {
                        default_sel = Some(key.clone());
                    }
                    let secs = f
                        .get("duration")
                        .and_then(value_to_f64)
                        .unwrap_or(4.0)
                        .max(0.5);
                    let status = f.get("status").and_then(Value::as_str).unwrap_or("done");
                    let outcome = match status {
                        "pending" => Outcome::Pending(
                            f.get("progress").and_then(value_to_f64).map(norm_share),
                        ),
                        "failed" => Outcome::Failed(
                            f.get("content")
                                .and_then(Value::as_str)
                                .unwrap_or("Failed")
                                .to_owned()
                                .into(),
                        ),
                        _ => Outcome::Done(
                            f.get("url")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_owned()
                                .into(),
                        ),
                    };
                    Shot {
                        key: key.into(),
                        prompt: f
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Shot")
                            .to_owned()
                            .into(),
                        length: Duration::from_secs_f64(secs),
                        outcome,
                    }
                })
                .collect();
            if shots.is_empty() {
                shots.push(Shot {
                    key: "s0".into(),
                    prompt: "Shot 1".into(),
                    length: Duration::from_secs(4),
                    outcome: Outcome::Pending(Some(0.5)),
                });
            }
            let sel_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "selected"),
                cx,
                |_, _| default_sel,
            );
            let at = Duration::from_secs_f64(prop_f64(node, "position").unwrap_or(0.0).max(0.0));
            let mut tl =
                VideoGenerationTimeline::new(gpui::ElementId::from(eid.clone()), shots, at);
            if let Some(sel) = sel_state.read(cx).clone() {
                tl = tl.selected(sel);
            }
            if !disabled {
                let st = sel_state.clone();
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                tl = tl.on_select(move |key, _, cx| {
                    st.update(cx, |s, cx| {
                        *s = Some(key.to_string());
                        cx.notify();
                    });
                    emit_event(&v1, &sk1, &nt1, "change", json!(key.as_ref()), cx);
                });
                let v2 = view.clone();
                let id2 = nid.clone();
                let nt2 = ntype.clone();
                tl = tl.on_extend(move |_, cx| {
                    emit_event(&v2, &id2, &nt2, "ely:action", json!("extend"), cx);
                });
            }
            tl.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
