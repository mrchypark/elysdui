use super::*;

pub(super) fn render_media(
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
        "media/AudioPlayer" => {
            let title = non_empty_or(&best_title(node), "Audio");
            let artist = prop_str(node, "artist").unwrap_or_else(|| "Artist".into());
            let length =
                Duration::from_secs_f64(prop_f64(node, "duration").unwrap_or(180.0).max(1.0));
            let init_at =
                Duration::from_secs_f64(prop_f64(node, "position").unwrap_or(0.0).max(0.0))
                    .min(length);
            let init_play = prop_bool(node, "playing");
            let init_shuffle = prop_bool(node, "shuffle");
            let init_repeat = match prop_str(node, "repeat").as_deref() {
                Some("all") => Repeat::All,
                Some("one") => Repeat::One,
                _ => Repeat::Off,
            };
            let init_vol = clamp01(prop_f64(node, "volume").unwrap_or(0.7) as f32);
            let init_muted = prop_bool(node, "muted");
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "audio-player"),
                cx,
                |_, _| {
                    (
                        init_at,
                        init_play,
                        init_shuffle,
                        init_repeat,
                        init_vol,
                        init_muted,
                    )
                },
            );
            let (at, playing, shuffle, repeat, vol, muted) = *state.read(cx);
            let mut controls =
                MediaControls::new(SharedString::from(format!("{eid}-ctrl")), playing);
            let mut volume =
                VolumeControl::new(SharedString::from(format!("{eid}-vol")), vol, muted);
            if !disabled {
                let st_p = state.clone();
                let v_p = view.clone();
                let sk_p = sk.clone();
                let nt_p = ntype.clone();
                controls = controls.on_play(move |p, _, cx| {
                    st_p.update(cx, |s, cx| {
                        s.1 = p;
                        cx.notify();
                    });
                    emit_event(&v_p, &sk_p, &nt_p, "change", json!({"playing": p}), cx);
                });
                let v_b = view.clone();
                let id_b = nid.clone();
                let nt_b = ntype.clone();
                controls = controls.on_back(move |_, cx| {
                    emit_event(&v_b, &id_b, &nt_b, "ely:action", json!("back"), cx);
                });
                let v_f = view.clone();
                let id_f = nid.clone();
                let nt_f = ntype.clone();
                controls = controls.on_forward(move |_, cx| {
                    emit_event(&v_f, &id_f, &nt_f, "ely:action", json!("forward"), cx);
                });
                let st_sh = state.clone();
                controls = controls.shuffle(shuffle, move |sh, _, cx| {
                    st_sh.update(cx, |s, cx| {
                        s.2 = sh;
                        cx.notify();
                    });
                });
                let st_rp = state.clone();
                controls = controls.repeat(repeat, move |rp, _, cx| {
                    st_rp.update(cx, |s, cx| {
                        s.3 = rp;
                        cx.notify();
                    });
                });
                let st_v = state.clone();
                volume = volume.on_level(move |lvl, _, cx| {
                    st_v.update(cx, |s, cx| {
                        s.4 = clamp01(lvl as f32);
                        cx.notify();
                    });
                });
                let st_m = state.clone();
                volume = volume.on_mute(move |m, _, cx| {
                    st_m.update(cx, |s, cx| {
                        s.5 = m;
                        cx.notify();
                    });
                });
            }
            let mut player = AudioPlayer::new(
                gpui::ElementId::from(eid.clone()),
                title,
                artist,
                length,
                at.min(length),
            )
            .controls(controls)
            .volume(volume);
            if let Some(cover) = prop_str(node, "coverURL")
                && !cover.is_empty()
            {
                player = player.artwork(img_source(&cover));
            }
            if !disabled {
                let st_s = state.clone();
                let v_s = view.clone();
                let sk_s = sk.clone();
                let nt_s = ntype.clone();
                player = player.on_seek(move |t, _, cx| {
                    st_s.update(cx, |s, cx| {
                        s.0 = t;
                        cx.notify();
                    });
                    emit_event(
                        &v_s,
                        &sk_s,
                        &nt_s,
                        "change",
                        json!({"position": t.as_secs_f64()}),
                        cx,
                    );
                });
            }
            player.into_any_element()
        }
        "media/AudioSpectrum" => AudioSpectrum::new(parse_peaks(node)).into_any_element(),
        "media/AudioWaveform" => {
            let peaks = parse_peaks(node);
            let length =
                Duration::from_secs_f64(prop_f64(node, "duration").unwrap_or(180.0).max(1.0));
            let init_at =
                Duration::from_secs_f64(prop_f64(node, "position").unwrap_or(0.0).max(0.0))
                    .min(length);
            let at_state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "at"), cx, |_, _| {
                    init_at
                });
            let at = (*at_state.read(cx)).min(length);
            let mut wave =
                AudioWaveform::new(gpui::ElementId::from(eid.clone()), peaks, length, at);
            if !disabled {
                let st = at_state.clone();
                let v = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                wave = wave.on_seek(move |t, _, cx| {
                    st.update(cx, |cur, cx| {
                        *cur = t;
                        cx.notify();
                    });
                    emit_event(&v, &sk1, &nt1, "change", json!(t.as_secs_f64()), cx);
                });
            }
            wave.into_any_element()
        }
        "media/CameraPreview" => {
            let mut cam =
                CameraPreview::new(gpui::ElementId::from(eid.clone()), parse_ratio(node, 1.5));
            if let Some(url) = prop_str(node, "url")
                && !url.is_empty()
            {
                cam = cam.frame(img_source(&url));
            }
            if let Some(name) = prop_str(node, "cameraName")
                .or_else(|| prop_str(node, "label"))
                .filter(|s| !s.is_empty())
            {
                cam = cam.name(name);
            }
            cam.into_any_element()
        }
        "media/DeviceSelector" => {
            let items = extract_item_objects(node);
            if items.is_empty() {
                let choices = extract_choices(node);
                let mut seen = HashSet::new();
                let devices: Vec<Device> = choices
                    .into_iter()
                    .filter(|c| seen.insert(c.value.to_string()))
                    .map(|c| Device {
                        key: c.value,
                        name: c.label,
                    })
                    .collect();
                let sel_state = window.use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "dev"),
                    cx,
                    |_, _| prop_str(node, "value"),
                );
                let mut ds = DeviceSelector::new(
                    gpui::ElementId::from(eid.clone()),
                    DeviceKind::Microphone,
                    devices,
                );
                if let Some(k) = sel_state.read(cx).clone() {
                    ds = ds.chosen(k);
                }
                if !disabled {
                    let st = sel_state.clone();
                    let v = view.clone();
                    let sk1 = sk.clone();
                    let nt1 = ntype.clone();
                    ds = ds.on_change(move |k, _, cx| {
                        st.update(cx, |s, cx| {
                            *s = Some(k.to_string());
                            cx.notify();
                        });
                        emit_event(&v, &sk1, &nt1, "change", json!(k.as_ref()), cx);
                    });
                }
                ds.into_any_element()
            } else {
                let mut col = v_stack().gap_3();
                for (ix, item) in items.iter().enumerate() {
                    let kind = match item.get("value").and_then(Value::as_str) {
                        Some("camera") => DeviceKind::Camera,
                        Some("speaker") => DeviceKind::Speaker,
                        _ => DeviceKind::Microphone,
                    };
                    let mut seen = HashSet::new();
                    let mut devices = Vec::new();
                    let mut def_chosen = item
                        .get("chosen")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned);
                    if let Some(opts) = item.get("options").and_then(Value::as_array) {
                        for (oix, opt) in opts.iter().enumerate() {
                            let key = opt
                                .get("value")
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                                .unwrap_or_else(|| format!("dev-{ix}-{oix}"));
                            if !seen.insert(key.clone()) {
                                continue;
                            }
                            if def_chosen.is_none()
                                && opt.get("selected").and_then(Value::as_bool) == Some(true)
                            {
                                def_chosen = Some(key.clone());
                            }
                            let name = opt
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or(&key)
                                .to_owned();
                            devices.push(Device {
                                key: key.into(),
                                name: name.into(),
                            });
                        }
                    }
                    let sub_id = SharedString::from(format!("{eid}-ds-{ix}"));
                    let sel_state = window.use_keyed_state(
                        (gpui::ElementId::from(sub_id.clone()), "chosen"),
                        cx,
                        |_, _| def_chosen,
                    );
                    let mut ds = DeviceSelector::new(sub_id, kind, devices);
                    if let Some(ch) = sel_state.read(cx).clone() {
                        ds = ds.chosen(ch);
                    }
                    if !disabled && item.get("disabled").and_then(Value::as_bool) != Some(true) {
                        let st = sel_state.clone();
                        let v = view.clone();
                        let sk1 = sk.clone();
                        let nt1 = ntype.clone();
                        ds = ds.on_change(move |k, _, cx| {
                            st.update(cx, |s, cx| {
                                *s = Some(k.to_string());
                                cx.notify();
                            });
                            emit_event(&v, &sk1, &nt1, "change", json!(k.as_ref()), cx);
                        });
                    }
                    let lbl = item.get("label").and_then(Value::as_str).unwrap_or("");
                    if lbl.is_empty() {
                        col = col.child(ds);
                    } else {
                        col = col.child(
                            v_stack()
                                .gap_1()
                                .child(Label::new(lbl.to_owned()))
                                .child(ds),
                        );
                    }
                }
                col.into_any_element()
            }
        }
        "media/ImageAnnotator" => {
            let url = prop_str(node, "url").unwrap_or_default();
            let ratio = match (prop_f64(node, "width"), prop_f64(node, "height")) {
                (Some(w), Some(h)) if w > 0.0 && h > 0.0 => (w / h) as f32,
                _ => parse_ratio(node, 1.5),
            };
            let pair = |v: Option<&Value>, def: (f32, f32)| -> (f32, f32) {
                if let Some(arr) = v.and_then(Value::as_array)
                    && let (Some(x), Some(y)) = (
                        arr.first().and_then(value_to_f64),
                        arr.get(1).and_then(value_to_f64),
                    )
                {
                    return (clamp01(x as f32), clamp01(y as f32));
                }
                def
            };
            let init_marks: Vec<Mark> = parse_json_array(node, "marks")
                .into_iter()
                .filter_map(|m| {
                    let tool = m.get("tool").and_then(Value::as_str).unwrap_or("box");
                    let color = (m.get("color").and_then(Value::as_u64).unwrap_or(0) as usize) % 4;
                    match tool {
                        "arrow" => Some(Mark::Arrow {
                            from: pair(m.get("from"), (0.2, 0.2)),
                            to: pair(m.get("to"), (0.6, 0.6)),
                            color,
                        }),
                        "pin" => Some(Mark::Pin {
                            at: pair(m.get("at"), (0.5, 0.5)),
                            color,
                        }),
                        "pen" => {
                            let points = m
                                .get("points")
                                .and_then(Value::as_array)
                                .map(|arr| {
                                    arr.iter()
                                        .map(|p| pair(Some(p), (0.5, 0.5)))
                                        .collect::<Vec<_>>()
                                })
                                .unwrap_or_default();
                            Some(Mark::Pen { points, color })
                        }
                        _ => Some(Mark::Box {
                            from: pair(m.get("from"), (0.1, 0.1)),
                            to: pair(m.get("to"), (0.8, 0.8)),
                            color,
                        }),
                    }
                })
                .collect();
            let marks_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "marks"),
                cx,
                |_, _| init_marks,
            );
            let mut ann = ImageAnnotator::new(
                gpui::ElementId::from(eid.clone()),
                img_source(&url),
                ratio,
                marks_state.read(cx).clone(),
            );
            if !disabled {
                let st = marks_state.clone();
                let v = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                ann = ann.on_change(move |marks, _, cx| {
                    let len = marks.len();
                    st.update(cx, |m, cx| {
                        *m = marks.to_vec();
                        cx.notify();
                    });
                    emit_event(&v, &sk1, &nt1, "change", json!({"marks": len}), cx);
                });
            }
            ann.into_any_element()
        }
        "media/ImageCropper" => {
            let url = prop_str(node, "url").unwrap_or_default();
            let ratio = parse_ratio(node, 1.5);
            let parsed_crop = prop_str(node, "crop")
                .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                .or_else(|| node.props.get("crop").cloned())
                .map(|c| {
                    let x =
                        clamp01(c.get("x").and_then(value_to_f64).unwrap_or(0.0) as f32).min(0.95);
                    let y =
                        clamp01(c.get("y").and_then(value_to_f64).unwrap_or(0.0) as f32).min(0.95);
                    let raw_w = c
                        .get("w")
                        .or_else(|| c.get("width"))
                        .and_then(value_to_f64)
                        .unwrap_or(1.0) as f32;
                    let raw_h = c
                        .get("h")
                        .or_else(|| c.get("height"))
                        .and_then(value_to_f64)
                        .unwrap_or(1.0) as f32;
                    let w = if raw_w.is_finite() {
                        raw_w.clamp(0.05, 1.0 - x)
                    } else {
                        1.0 - x
                    };
                    let h = if raw_h.is_finite() {
                        raw_h.clamp(0.05, 1.0 - y)
                    } else {
                        1.0 - y
                    };
                    Crop { x, y, w, h }
                })
                .unwrap_or(Crop::WHOLE);
            let crop_state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "crop"), cx, |_, _| {
                    parsed_crop
                });
            let aspect = node
                .props
                .get("aspectRatio")
                .and_then(parse_ratio_value)
                .filter(|a| a.is_finite() && *a > 0.0);
            let mut cropper = ImageCropper::new(
                gpui::ElementId::from(eid.clone()),
                img_source(&url),
                ratio,
                *crop_state.read(cx),
            )
            .aspect(aspect);
            if !disabled {
                let st = crop_state.clone();
                let v = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                cropper = cropper.on_change(move |c, _, cx| {
                    st.update(cx, |cur, cx| {
                        *cur = c;
                        cx.notify();
                    });
                    emit_event(
                        &v,
                        &sk1,
                        &nt1,
                        "change",
                        json!({"x": c.x, "y": c.y, "w": c.w, "h": c.h}),
                        cx,
                    );
                });
            }
            cropper.into_any_element()
        }
        "media/ImageThumbnail" => {
            let items = extract_item_objects(node);
            if items.is_empty() {
                let url = prop_str(node, "url").unwrap_or_default();
                let ratio = parse_ratio(node, 1.5);
                let mut thumb = ImageThumbnail::new(
                    gpui::ElementId::from(eid.clone()),
                    img_source(&url),
                    ratio,
                )
                .selected(prop_bool(node, "selected"));
                if let Some(lbl) = prop_str(node, "label").filter(|s| !s.is_empty()) {
                    thumb = thumb.label(lbl);
                }
                if !disabled {
                    let v = view.clone();
                    let id = nid.clone();
                    let nt = ntype.clone();
                    thumb = thumb.on_click(move |_, cx| {
                        emit_event(&v, &id, &nt, "click", json!("open"), cx);
                    });
                }
                thumb.into_any_element()
            } else {
                let sel_state = window.use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "sel"),
                    cx,
                    |_, _| {
                        items.iter().position(|it| {
                            it.get("selected").and_then(Value::as_bool) == Some(true)
                        })
                    },
                );
                let sel = *sel_state.read(cx);
                let mut row = h_stack().flex_wrap().gap_3();
                for (ix, item) in items.iter().enumerate() {
                    let url = item.get("url").and_then(Value::as_str).unwrap_or("");
                    let ratio = item.get("ratio").and_then(parse_ratio_value).unwrap_or(1.5);
                    let mut thumb = ImageThumbnail::new(
                        SharedString::from(format!("{eid}-th-{ix}")),
                        img_source(url),
                        ratio,
                    )
                    .selected(sel == Some(ix));
                    if let Some(lbl) = item
                        .get("content")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                    {
                        thumb = thumb.label(lbl.to_owned());
                    }
                    if !disabled {
                        let st = sel_state.clone();
                        let v = view.clone();
                        let id = nid.clone();
                        let nt = ntype.clone();
                        let val = item
                            .get("value")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .unwrap_or_else(|| ix.to_string());
                        thumb = thumb.on_click(move |_, cx| {
                            st.update(cx, |s, cx| {
                                *s = Some(ix);
                                cx.notify();
                            });
                            emit_event(&v, &id, &nt, "click", json!(val), cx);
                        });
                    }
                    row = row.child(div().w(px(140.)).child(thumb));
                }
                row.into_any_element()
            }
        }
        "media/ImageUpload" => {
            let init_path = prop_str(node, "url")
                .filter(|u| !u.is_empty() && std::path::Path::new(u).exists())
                .map(PathBuf::from);
            let aspect = node
                .props
                .get("aspectRatio")
                .and_then(parse_ratio_value)
                .filter(|a| a.is_finite() && *a > 0.0);
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "upload"),
                cx,
                |_, _| (init_path, None::<Crop>),
            );
            let (picked, crop) = state.read(cx).clone();
            let mut up = ImageUpload::new(gpui::ElementId::from(eid.clone()), picked, crop)
                .aspect(aspect)
                .disabled(disabled);
            let st1 = state.clone();
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            up = up.on_pick(move |path, _, cx| {
                let s = path.to_string_lossy().into_owned();
                st1.update(cx, |st, cx| {
                    st.0 = Some(path);
                    st.1 = None;
                    cx.notify();
                });
                emit_event(&v1, &sk1, &nt1, "change", json!({"path": s}), cx);
            });
            let st2 = state.clone();
            up = up.on_crop(move |c, _, cx| {
                st2.update(cx, |st, cx| {
                    st.1 = Some(c);
                    cx.notify();
                });
            });
            let st3 = state.clone();
            let v3 = view.clone();
            let id3 = nid.clone();
            let nt3 = ntype.clone();
            up = up.on_remove(move |_, cx| {
                st3.update(cx, |st, cx| {
                    *st = (None, None);
                    cx.notify();
                });
                emit_event(&v3, &id3, &nt3, "ely:action", json!("remove"), cx);
            });
            up.into_any_element()
        }
        "media/ImageViewer" => {
            let url = prop_str(node, "url").unwrap_or_default();
            div()
                .w_full()
                .h(px(260.))
                .child(ImageViewer::new(
                    gpui::ElementId::from(eid.clone()),
                    res_source(&url),
                ))
                .into_any_element()
        }
        "media/MediaControls" => {
            let init_play = prop_bool(node, "playing");
            let init_shuffle = prop_bool(node, "shuffle");
            let init_repeat = match prop_str(node, "repeat").as_deref() {
                Some("all") => Repeat::All,
                Some("one") => Repeat::One,
                _ => Repeat::Off,
            };
            let state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "mc"), cx, |_, _| {
                    (init_play, init_shuffle, init_repeat)
                });
            let (playing, shuffle, repeat) = *state.read(cx);
            let mut mc = MediaControls::new(gpui::ElementId::from(eid.clone()), playing);
            if !disabled {
                let st1 = state.clone();
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                mc = mc.on_play(move |p, _, cx| {
                    st1.update(cx, |s, cx| {
                        s.0 = p;
                        cx.notify();
                    });
                    emit_event(&v1, &sk1, &nt1, "change", json!({"playing": p}), cx);
                });
                let v2 = view.clone();
                let id2 = nid.clone();
                let nt2 = ntype.clone();
                mc = mc.on_back(move |_, cx| {
                    emit_event(&v2, &id2, &nt2, "ely:action", json!("back"), cx);
                });
                let v3 = view.clone();
                let id3 = nid.clone();
                let nt3 = ntype.clone();
                mc = mc.on_forward(move |_, cx| {
                    emit_event(&v3, &id3, &nt3, "ely:action", json!("forward"), cx);
                });
                let st2 = state.clone();
                mc = mc.shuffle(shuffle, move |sh, _, cx| {
                    st2.update(cx, |s, cx| {
                        s.1 = sh;
                        cx.notify();
                    });
                });
                let st3 = state.clone();
                mc = mc.repeat(repeat, move |rp, _, cx| {
                    st3.update(cx, |s, cx| {
                        s.2 = rp;
                        cx.notify();
                    });
                });
            }
            mc.into_any_element()
        }
        "media/MicLevelMeter" => {
            let items = extract_item_objects(node);
            if items.is_empty() {
                let lvl = clamp01(
                    prop_f64(node, "progress")
                        .or_else(|| prop_f64(node, "value"))
                        .unwrap_or(0.5) as f32,
                );
                MicLevelMeter::new(lvl).into_any_element()
            } else {
                let mut col = v_stack().gap_2();
                for item in items {
                    let lbl = item.get("label").and_then(Value::as_str).unwrap_or("Input");
                    let lvl =
                        clamp01(item.get("progress").and_then(value_to_f64).unwrap_or(0.5) as f32);
                    col = col.child(
                        v_stack()
                            .gap_1()
                            .child(Caption::new(lbl.to_owned()))
                            .child(MicLevelMeter::new(lvl)),
                    );
                }
                col.into_any_element()
            }
        }
        "media/PlaybackSpeedControl" => {
            let init_speed = snap_speed(prop_f64(node, "speed").unwrap_or(1.0));
            let speed_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "speed"),
                cx,
                |_, _| init_speed,
            );
            let speed = snap_speed(f64::from(*speed_state.read(cx)));
            let mut ctrl = PlaybackSpeedControl::new(gpui::ElementId::from(eid.clone()), speed)
                .disabled(disabled);
            if !disabled {
                let st = speed_state.clone();
                let v = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                ctrl = ctrl.on_change(move |s, _, cx| {
                    st.update(cx, |cur, cx| {
                        *cur = s;
                        cx.notify();
                    });
                    emit_event(&v, &sk1, &nt1, "change", json!(s), cx);
                });
            }
            ctrl.into_any_element()
        }
        "media/Playlist" => {
            let mut seen = HashSet::new();
            let mut def_cur = None;
            let tracks: Vec<Track> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .filter_map(|(ix, item)| {
                    let key = item
                        .get("value")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("track-{ix}"));
                    if !seen.insert(key.clone()) {
                        return None;
                    }
                    if def_cur.is_none()
                        && item.get("selected").and_then(Value::as_bool) == Some(true)
                    {
                        def_cur = Some(key.clone());
                    }
                    let len = item
                        .get("content")
                        .and_then(parse_duration_val)
                        .unwrap_or(Duration::from_secs(180));
                    Some(Track {
                        key: key.into(),
                        title: item
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Track")
                            .to_owned()
                            .into(),
                        artist: item
                            .get("artist")
                            .and_then(Value::as_str)
                            .unwrap_or("Artist")
                            .to_owned()
                            .into(),
                        length: len,
                    })
                })
                .collect();
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "playlist"),
                cx,
                |_, _| (def_cur, prop_bool(node, "playing")),
            );
            let (cur, playing) = state.read(cx).clone();
            let mut pl =
                Playlist::new(gpui::ElementId::from(eid.clone()), tracks).disabled(disabled);
            if let Some(c) = cur {
                pl = pl.current(c, playing);
            }
            let st = state.clone();
            let v = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            pl = pl.on_play(move |k, _, cx| {
                st.update(cx, |s, cx| {
                    s.0 = Some(k.to_string());
                    s.1 = true;
                    cx.notify();
                });
                emit_event(&v, &sk1, &nt1, "change", json!(k.as_ref()), cx);
            });
            pl.into_any_element()
        }
        "media/ScreenRecorderControls" => {
            let init_rec = match prop_str(node, "recording").as_deref() {
                Some("running") => Recording::Running {
                    since: Instant::now(),
                },
                Some("paused") => {
                    let now = Instant::now();
                    Recording::Paused {
                        since: now,
                        at: now,
                    }
                }
                _ => Recording::Idle,
            };
            let init_mic = node
                .props
                .get("microphone")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let init_cam = prop_bool(node, "camera");
            let state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "rec"), cx, |_, _| {
                    (init_rec, init_mic, init_cam)
                });
            let (rec, mic, cam) = *state.read(cx);
            let mut ctrl = ScreenRecorderControls::new(gpui::ElementId::from(eid.clone()), rec);
            if !disabled {
                let st_r = state.clone();
                let v_r = view.clone();
                let id_r = nid.clone();
                let nt_r = ntype.clone();
                ctrl = ctrl.on_record(move |_, cx| {
                    st_r.update(cx, |s, cx| {
                        s.0 = Recording::Running {
                            since: Instant::now(),
                        };
                        cx.notify();
                    });
                    emit_event(&v_r, &id_r, &nt_r, "ely:action", json!("record"), cx);
                });
                let st_p = state.clone();
                let v_p = view.clone();
                let id_p = nid.clone();
                let nt_p = ntype.clone();
                ctrl = ctrl.on_pause(move |_, cx| {
                    st_p.update(cx, |s, cx| {
                        if let Recording::Running { since } = s.0 {
                            s.0 = Recording::Paused {
                                since,
                                at: Instant::now(),
                            };
                            cx.notify();
                        }
                    });
                    emit_event(&v_p, &id_p, &nt_p, "ely:action", json!("pause"), cx);
                });
                let st_res = state.clone();
                let v_res = view.clone();
                let id_res = nid.clone();
                let nt_res = ntype.clone();
                ctrl = ctrl.on_resume(move |_, cx| {
                    st_res.update(cx, |s, cx| {
                        if let Recording::Paused { since, at } = s.0 {
                            let paused_for = Instant::now().saturating_duration_since(at);
                            s.0 = Recording::Running {
                                since: since + paused_for,
                            };
                            cx.notify();
                        }
                    });
                    emit_event(&v_res, &id_res, &nt_res, "ely:action", json!("resume"), cx);
                });
                let st_st = state.clone();
                let v_st = view.clone();
                let id_st = nid.clone();
                let nt_st = ntype.clone();
                ctrl = ctrl.on_stop(move |_, cx| {
                    st_st.update(cx, |s, cx| {
                        s.0 = Recording::Idle;
                        cx.notify();
                    });
                    emit_event(&v_st, &id_st, &nt_st, "ely:action", json!("stop"), cx);
                });
                let st_m = state.clone();
                ctrl = ctrl.mic(mic, move |on, _, cx| {
                    st_m.update(cx, |s, cx| {
                        s.1 = on;
                        cx.notify();
                    });
                });
                let st_c = state.clone();
                ctrl = ctrl.camera(cam, move |on, _, cx| {
                    st_c.update(cx, |s, cx| {
                        s.2 = on;
                        cx.notify();
                    });
                });
            }
            ctrl.into_any_element()
        }
        "media/SubtitleEditor" => {
            let mut seen = HashSet::new();
            let mut cues: Vec<Cue> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .filter_map(|(ix, item)| {
                    let key = item
                        .get("value")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("cue-{ix}"));
                    if !seen.insert(key.clone()) {
                        return None;
                    }
                    let start = item
                        .get("start")
                        .and_then(parse_duration_val)
                        .unwrap_or(Duration::from_secs(ix as u64 * 3));
                    let raw_end = item
                        .get("end")
                        .and_then(parse_duration_val)
                        .unwrap_or(start + Duration::from_secs(2));
                    let end = raw_end.max(start + Duration::from_millis(100));
                    Some(Cue {
                        key: key.into(),
                        start,
                        end,
                        text: item
                            .get("content")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned()
                            .into(),
                    })
                })
                .collect();
            cues.sort_by_key(|c| c.start);
            let init_at = node
                .props
                .get("position")
                .and_then(parse_duration_val)
                .unwrap_or(Duration::ZERO);
            let state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "subs"), cx, |_, _| {
                    (cues, init_at)
                });
            let (cur_cues, cur_at) = state.read(cx).clone();
            let mut ed = SubtitleEditor::new(gpui::ElementId::from(eid.clone()), cur_cues, cur_at);
            if !disabled {
                let st1 = state.clone();
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                ed = ed.on_change(move |next, _, cx| {
                    let len = next.len();
                    st1.update(cx, |s, cx| {
                        s.0 = next.to_vec();
                        cx.notify();
                    });
                    emit_event(&v1, &sk1, &nt1, "change", json!({"cues": len}), cx);
                });
                let st2 = state.clone();
                ed = ed.on_seek(move |t, _, cx| {
                    st2.update(cx, |s, cx| {
                        s.1 = t;
                        cx.notify();
                    });
                });
            }
            ed.into_any_element()
        }
        "media/VideoPlayer" => {
            let ratio = parse_ratio(node, 16.0 / 9.0);
            let length =
                Duration::from_secs_f64(prop_f64(node, "duration").unwrap_or(90.0).max(1.0));
            let init_at =
                Duration::from_secs_f64(prop_f64(node, "position").unwrap_or(0.0).max(0.0))
                    .min(length);
            let loaded = Duration::from_secs_f64(prop_f64(node, "loaded").unwrap_or(0.0).max(0.0))
                .min(length);
            let init_play = prop_bool(node, "playing");
            let init_speed = snap_speed(prop_f64(node, "speed").unwrap_or(1.0));
            let init_caps = prop_bool(node, "captions");
            let caption_text = parse_json_array(node, "captionTrack")
                .into_iter()
                .find_map(|c| {
                    let start = c.get("start").and_then(value_to_f64).unwrap_or(0.0);
                    let end = c.get("end").and_then(value_to_f64).unwrap_or(0.0);
                    let pos = init_at.as_secs_f64();
                    if pos >= start && pos <= end {
                        c.get("text").and_then(Value::as_str).map(ToOwned::to_owned)
                    } else {
                        None
                    }
                });
            let state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "vp"), cx, |_, _| {
                    (init_at, init_play, init_speed, init_caps)
                });
            let (at, playing, speed, caps) = *state.read(cx);
            let frame = prop_str(node, "frameURL")
                .or_else(|| prop_str(node, "url"))
                .filter(|u| !u.is_empty())
                .map(|u| img_source(&u));
            let mut vp = VideoPlayer::new(
                gpui::ElementId::from(eid.clone()),
                frame,
                ratio,
                length,
                at.min(length),
            )
            .loaded(loaded)
            .playing(playing)
            .speed(snap_speed(f64::from(speed)))
            .captions(caps, caption_text.map(Into::into));
            if !disabled {
                let st1 = state.clone();
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                vp = vp.on_play(move |p, _, cx| {
                    st1.update(cx, |s, cx| {
                        s.1 = p;
                        cx.notify();
                    });
                    emit_event(&v1, &sk1, &nt1, "change", json!({"playing": p}), cx);
                });
                let st2 = state.clone();
                vp = vp.on_seek(move |t, _, cx| {
                    st2.update(cx, |s, cx| {
                        s.0 = t;
                        cx.notify();
                    });
                });
                let st3 = state.clone();
                vp = vp.on_speed(move |sp, _, cx| {
                    st3.update(cx, |s, cx| {
                        s.2 = sp;
                        cx.notify();
                    });
                });
                let st4 = state.clone();
                vp = vp.on_captions(move |on, _, cx| {
                    st4.update(cx, |s, cx| {
                        s.3 = on;
                        cx.notify();
                    });
                });
                let v5 = view.clone();
                let id5 = nid.clone();
                let nt5 = ntype.clone();
                vp = vp.on_picture(move |_, cx| {
                    emit_event(
                        &v5,
                        &id5,
                        &nt5,
                        "ely:action",
                        json!("picture-in-picture"),
                        cx,
                    );
                });
                let v6 = view.clone();
                let id6 = nid.clone();
                let nt6 = ntype.clone();
                vp = vp.on_fullscreen(move |_, cx| {
                    emit_event(&v6, &id6, &nt6, "ely:action", json!("fullscreen"), cx);
                });
            }
            vp.into_any_element()
        }
        "media/VideoThumbnailStrip" => {
            let mut frames: Vec<ImageSource> = parse_json_array(node, "frames")
                .into_iter()
                .filter_map(|f| {
                    f.get("url")
                        .and_then(Value::as_str)
                        .or_else(|| f.as_str())
                        .map(img_source)
                })
                .collect();
            if frames.is_empty() {
                frames.push(img_source(""));
            }
            let length =
                Duration::from_secs_f64(prop_f64(node, "duration").unwrap_or(90.0).max(2.0));
            let init_at =
                Duration::from_secs_f64(prop_f64(node, "position").unwrap_or(0.0).max(0.0))
                    .min(length);
            let init_trim = match (prop_f64(node, "trimStart"), prop_f64(node, "trimEnd")) {
                (Some(s), Some(e)) if s >= 0.0 && e <= length.as_secs_f64() && s + 1.0 <= e => {
                    Some((Duration::from_secs_f64(s), Duration::from_secs_f64(e)))
                }
                _ => None,
            };
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "strip"),
                cx,
                |_, _| (init_at, init_trim),
            );
            let (at, trim) = *state.read(cx);
            let mut strip = VideoThumbnailStrip::new(
                gpui::ElementId::from(eid.clone()),
                frames,
                length,
                at.min(length),
            );
            if let Some((s, e)) = trim
                && s + Duration::from_secs(1) <= e
            {
                strip = strip.trim(s, e);
            }
            if !disabled {
                let st1 = state.clone();
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                strip = strip.on_seek(move |t, _, cx| {
                    st1.update(cx, |s, cx| {
                        s.0 = t;
                        cx.notify();
                    });
                    emit_event(
                        &v1,
                        &sk1,
                        &nt1,
                        "change",
                        json!({"position": t.as_secs_f64()}),
                        cx,
                    );
                });
                let st2 = state.clone();
                let v2 = view.clone();
                let sk2 = sk.clone();
                let nt2 = ntype.clone();
                strip = strip.on_trim(move |(a, b), _, cx| {
                    st2.update(cx, |s, cx| {
                        s.1 = Some((a, b));
                        cx.notify();
                    });
                    emit_event(
                        &v2,
                        &sk2,
                        &nt2,
                        "change",
                        json!({"trimStart": a.as_secs_f64(), "trimEnd": b.as_secs_f64()}),
                        cx,
                    );
                });
            }
            strip.into_any_element()
        }
        "media/VolumeControl" => {
            let init_vol = clamp01(prop_f64(node, "volume").unwrap_or(0.7) as f32);
            let init_muted = prop_bool(node, "muted");
            let state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "vol"), cx, |_, _| {
                    (init_vol, init_muted)
                });
            let (vol, muted) = *state.read(cx);
            let mut vc =
                VolumeControl::new(gpui::ElementId::from(eid.clone()), clamp01(vol), muted);
            if !disabled {
                let st1 = state.clone();
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                vc = vc.on_level(move |lvl, _, cx| {
                    st1.update(cx, |s, cx| {
                        s.0 = clamp01(lvl as f32);
                        cx.notify();
                    });
                    emit_event(&v1, &sk1, &nt1, "change", json!(lvl), cx);
                });
                let st2 = state.clone();
                let v2 = view.clone();
                let sk2 = sk.clone();
                let nt2 = ntype.clone();
                vc = vc.on_mute(move |m, _, cx| {
                    st2.update(cx, |s, cx| {
                        s.1 = m;
                        cx.notify();
                    });
                    emit_event(&v2, &sk2, &nt2, "change", json!({"muted": m}), cx);
                });
            }
            vc.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
