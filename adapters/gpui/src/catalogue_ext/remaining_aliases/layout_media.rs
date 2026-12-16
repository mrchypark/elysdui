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
        "layout/Absolute"
            | "layout/Center"
            | "layout/DockZone"
            | "layout/Flex"
            | "layout/Grid"
            | "layout/Group"
            | "layout/Inset"
            | "layout/Layer"
            | "layout/Pane"
            | "layout/ResizeHandle"
            | "layout/Wrap"
            | "mail/InboxZeroState"
            | "maps/MapCluster"
            | "media/3DModelViewer"
            | "media/VideoTimeline"
            | "menus/CheckboxMenuItem"
            | "menus/MegaMenu"
            | "menus/MenuBar Menu"
            | "misc/BarcodeDisplay"
            | "misc/ChangeLog Viewer"
            | "misc/PrintButton"
            | "misc/Terms"
    ) {
        return None;
    }
    let disabled = prop_disabled(node);
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();
    let id = gpui::ElementId::from(eid.clone());

    let el: AnyElement = match kind {
        // ---------------- layout ----------------
        "layout/Absolute" => {
            let before = prop_str(node, "before").unwrap_or_else(|| "Top left".into());
            let val = prop_str(node, "value").unwrap_or_else(|| "Bottom right".into());
            let theme = cx.theme();
            div()
                .relative()
                .w_full()
                .h(px(96.))
                .rounded(theme.radius(Radius::Md))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.surface)
                .child(div().absolute().top_2().left_2().child(Badge::new(before)))
                .child(
                    div()
                        .absolute()
                        .bottom_2()
                        .right_2()
                        .child(Badge::new(val).tone(Tone::Accent)),
                )
                .into_any_element()
        }

        "layout/Center" => {
            let val = prop_str(node, "value").unwrap_or_else(|| "Centered".into());
            div()
                .w_full()
                .min_h(px(80.))
                .flex()
                .items_center()
                .justify_center()
                .p_4()
                .child(Card::new().child(div().p_2().child(Label::new(val))))
                .into_any_element()
        }

        "layout/DockZone" => {
            let note = best_body(node)
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_else(|| "Dock zone".into());
            let helper_selector = format!("catalogue-dock-zone-helper-{eid}");
            let dock_height = cx.theme().pane_min().to_pixels(window.rem_size()) * 1.75;
            let compact = window.viewport_size().width < window.rem_size() * 48.;
            let dock =
                window.use_keyed_state(SharedString::from(format!("{eid}-dock")), cx, |_, cx| {
                    let helper_selector = helper_selector.clone();
                    let mut d = Dock::new(
                        move |_, _| {
                            let helper_selector = helper_selector.clone();
                            div()
                                .debug_selector(move || helper_selector.clone())
                                .p_3()
                                .child(Caption::new(note.clone()))
                                .into_any_element()
                        },
                        |panel_id, _, _| {
                            div()
                                .p_2()
                                .child(Label::new(format!("Panel: {panel_id}")))
                                .into_any_element()
                        },
                        cx,
                    );
                    d.add(
                        DockPanel {
                            id: "left-panel".into(),
                            title: "Explorer".into(),
                            icon: IconName::Folder,
                        },
                        DockSide::Left,
                    );
                    d.add(
                        DockPanel {
                            id: "bottom-panel".into(),
                            title: "Output".into(),
                            icon: IconName::Terminal,
                        },
                        DockSide::Bottom,
                    );
                    d.compact(compact)
                });
            dock.update(cx, |dock, cx| dock.set_compact(compact, cx));
            div()
                .debug_selector({
                    let selector = format!("catalogue-dock-zone-{eid}");
                    move || selector.clone()
                })
                .w_full()
                .h(dock_height)
                .child(dock)
                .into_any_element()
        }

        "layout/Flex" => {
            let items = extract_string_list(node, "items");
            let items = if items.is_empty() {
                vec!["fixed".into(), "flex_1".into(), "fixed".into()]
            } else {
                items
            };
            let mut row = h_stack().w_full().gap_2();
            for item in items {
                let pill = Well::new().child(div().p_2().child(Label::new(item.clone())));
                row = if item.contains("flex_1") {
                    row.child(div().flex_1().child(pill))
                } else {
                    row.child(pill)
                };
            }
            row.into_any_element()
        }

        "layout/Grid" => {
            let g_items = arr_objs(node, "gridItems");
            let mut grid = SimpleGrid::new(id, px(140.), px(8.));
            if g_items.is_empty() {
                let items = extract_string_list(node, "items");
                if items.is_empty() {
                    grid = grid.child(Well::new().child(div().p_2().child(Label::new("Cell"))));
                } else {
                    for it in items {
                        grid = grid.child(Well::new().child(div().p_2().child(Label::new(it))));
                    }
                }
            } else {
                for it in g_items {
                    let lbl = obj_str(&it, &["label"]).unwrap_or_else(|| "Cell".into());
                    grid = grid.child(Well::new().child(div().p_2().child(Label::new(lbl))));
                }
            }
            grid.into_any_element()
        }

        "layout/Group" => {
            let lbl = non_empty_or(&best_label(node), "Group");
            let mut fs = Fieldset::new(lbl);
            let items = extract_string_list(node, "items");
            if items.is_empty() {
                fs = fs.child(Label::new(prop_str(node, "value").unwrap_or_default()));
            } else {
                for it in items {
                    fs = fs.child(Label::new(it));
                }
            }
            fs.into_any_element()
        }

        "layout/Inset" => {
            let samples = arr_objs(node, "insetSamples");
            let mut out = h_stack().flex_wrap().gap_3();
            if samples.is_empty() {
                out = out.child(Container::new(ContainerSize::Sm).child(Well::new().child(
                    div().p_4().child(Label::new(
                        prop_str(node, "value").unwrap_or_else(|| "Inset".into()),
                    )),
                )));
            } else {
                for s in samples {
                    let lbl = obj_str(&s, &["label"]).unwrap_or_else(|| "p_2".into());
                    let val = obj_str(&s, &["value"]).unwrap_or_else(|| "content".into());
                    let pad = obj_f64(&s, "padding").unwrap_or(2.0).clamp(1.0, 8.0) as f32 * 4.0;
                    out = out.child(
                        Well::new()
                            .child(div().p(px(pad)).child(Label::new(format!("{lbl}: {val}")))),
                    );
                }
            }
            out.into_any_element()
        }

        "layout/Layer" => {
            let items = extract_string_list(node, "items");
            let mut z = ZStack::new().w_full().min_h(px(100.));
            if items.is_empty() {
                z = z.child(Well::new().child(div().p_3().child(Label::new(
                    prop_str(node, "value").unwrap_or_else(|| "Layer".into()),
                ))));
            } else {
                for (ix, it) in items.into_iter().enumerate() {
                    let off = (ix as f32) * 8.0;
                    z = z.child(
                        div()
                            .pt(px(off))
                            .pl(px(off))
                            .child(Card::new().child(div().p_2().child(Label::new(it)))),
                    );
                }
            }
            z.into_any_element()
        }

        "layout/Pane" => {
            let mut items = extract_string_list(node, "items");
            while items.len() < 2 {
                items.push(format!("Pane {}", items.len() + 1));
            }
            div()
                .w_full()
                .h(px(120.))
                .child(balanced_panes(items, eid.clone()))
                .into_any_element()
        }

        "layout/ResizeHandle" => {
            let lbl = non_empty_or(&best_label(node), "Resize panes");
            h_stack()
                .w_full()
                .h(px(72.))
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .child(Well::new().child(div().p_2().child(Label::new(lbl)))),
                )
                .child(resize_handle(id, Axis::Horizontal, cx))
                .child(
                    div()
                        .flex_1()
                        .child(Well::new().child(div().p_2().child(Caption::new("Pane 2")))),
                )
                .into_any_element()
        }

        "layout/Wrap" => {
            let items = extract_string_list(node, "items");
            let mut row = h_stack().flex_wrap().gap_2();
            for (ix, it) in items.into_iter().enumerate() {
                row = row.child(Tag::new(SharedString::from(format!("{eid}-tag-{ix}")), it));
            }
            row.into_any_element()
        }

        // ---------------- mail ----------------
        "mail/InboxZeroState" => {
            let title = non_empty_or(&best_title(node), "All caught up");
            let body = best_body(node).unwrap_or_else(|| "Nothing waits in your inbox.".into());
            let action_lbl = prop_str(node, "actionLabel").unwrap_or_else(|| "Open archive".into());
            let action_val = prop_str(node, "action").unwrap_or_else(|| "open-mailbox".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            EmptyState::new((id.clone(), "empty"), IconName::Inbox, title)
                .body(body)
                .action(
                    Button::new((id, "act"), action_lbl)
                        .variant(ButtonVariant::Secondary)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            emit_event(&v1, &sk1, &nt1, "ely:action", json!(action_val), cx);
                        }),
                )
                .into_any_element()
        }

        // ---------------- maps ----------------
        "maps/MapCluster" => {
            let disabled = prop_disabled(node);
            let center_obj = node.props.get("center").and_then(Value::as_object);
            let c_lat = center_obj
                .and_then(|c| obj_f64(c, "latitude"))
                .unwrap_or(42.0)
                .clamp(-85.0, 85.0);
            let c_lon = center_obj
                .and_then(|c| obj_f64(c, "longitude"))
                .unwrap_or(5.0)
                .clamp(-180.0, 180.0);
            let zoom = prop_f64(node, "zoom").unwrap_or(4.0).clamp(0.0, 19.0);
            let mut seen_keys = BTreeSet::new();
            let markers: Vec<MapMarker> = arr_objs(node, "points")
                .into_iter()
                .enumerate()
                .filter_map(|(ix, p)| {
                    let lat = obj_f64(&p, "latitude")?.clamp(-85.0, 85.0);
                    let lon = obj_f64(&p, "longitude")?.clamp(-180.0, 180.0);
                    let raw_key =
                        obj_str(&p, &["key", "id"]).unwrap_or_else(|| format!("pin-{ix}"));
                    let key = if seen_keys.insert(raw_key.clone()) {
                        raw_key
                    } else {
                        let dedup = format!("{raw_key}-{ix}");
                        seen_keys.insert(dedup.clone());
                        dedup
                    };
                    let mut m = MapMarker::new(key, LatLon::new(lat, lon));
                    if let Some(lbl) = obj_str(&p, &["label"]) {
                        m = m.label(lbl);
                    }
                    if let Some(hue) = p.get("hue").and_then(Value::as_u64) {
                        m = m.hue(hue as usize);
                    }
                    Some(m)
                })
                .collect();
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut mv = MapView::new(id, MapViewport::new(LatLon::new(c_lat, c_lon), zoom))
                .disabled(disabled)
                .cluster_markers()
                .markers(markers);
            if !disabled {
                mv = mv.on_marker(move |k, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(k.to_string()), cx);
                });
            }
            if let Some(attr) = prop_str(node, "attribution").filter(|s| !s.is_empty()) {
                mv = mv.attribution(attr);
            }
            let h = prop_f64(node, "height")
                .unwrap_or(240.0)
                .clamp(120.0, 420.0) as f32;
            div().w_full().h(px(h)).child(mv).into_any_element()
        }

        // ---------------- media ----------------
        "media/3DModelViewer" => {
            let ratio = prop_f64(node, "aspectRatio")
                .filter(|r| r.is_finite() && *r > 0.0)
                .unwrap_or(1.5)
                .clamp(0.25, 4.0) as f32;
            let dist = prop_f64(node, "distance")
                .filter(|d| d.is_finite())
                .unwrap_or(1.0)
                .clamp(0.4, 4.0) as f32;
            let orbit = Orbit {
                yaw: prop_f64(node, "yaw")
                    .filter(|v| v.is_finite())
                    .unwrap_or(0.5) as f32,
                pitch: prop_f64(node, "pitch")
                    .filter(|v| v.is_finite())
                    .unwrap_or(0.3) as f32,
                distance: dist,
            };
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut mv = ModelViewer::new(id, ratio, orbit).on_orbit(move |next, _, cx| {
                emit_event(
                    &v1,
                    &sk1,
                    &nt1,
                    "change",
                    json!({ "yaw": next.yaw, "pitch": next.pitch, "distance": next.distance }),
                    cx,
                );
            });
            if let Some(url) = prop_str(node, "url").filter(|s| !s.trim().is_empty()) {
                mv = mv.frame(img_source(&url));
            }
            div().w_full().max_w(px(360.)).child(mv).into_any_element()
        }

        "media/VideoTimeline" => {
            let dur_secs = prop_f64(node, "duration")
                .filter(|d| d.is_finite() && *d >= 1.0)
                .unwrap_or(90.0);
            let length = Duration::from_secs_f64(dur_secs);
            let pos_secs = prop_f64(node, "position")
                .filter(|p| p.is_finite() && *p >= 0.0)
                .unwrap_or(0.0)
                .min(dur_secs);
            let loaded_secs = prop_f64(node, "loaded")
                .filter(|p| p.is_finite() && *p >= 0.0)
                .unwrap_or(pos_secs)
                .min(dur_secs);
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut scrubber = Scrubber::new(id, length, Duration::from_secs_f64(pos_secs))
                .loaded(Duration::from_secs_f64(loaded_secs))
                .on_seek(move |t, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(t.as_secs_f64()), cx);
                });
            let mut chapters: Vec<(u64, String)> = extract_item_objects(node)
                .into_iter()
                .filter_map(|it| {
                    let t = obj_f64(&it, "time")?.max(0.0);
                    if t >= dur_secs {
                        return None;
                    }
                    let lbl = obj_str(&it, &["label"]).unwrap_or_else(|| "Chapter".into());
                    Some((t as u64, lbl))
                })
                .collect();
            chapters.sort_by_key(|(t, _)| *t);
            let mut last_ms: Option<u64> = None;
            for (t_sec, lbl) in chapters {
                let ms = t_sec.saturating_mul(1000);
                if last_ms.is_none_or(|prev| ms > prev) && Duration::from_millis(ms) < length {
                    scrubber = scrubber.chapter(Duration::from_millis(ms), lbl);
                    last_ms = Some(ms);
                }
            }
            scrubber.into_any_element()
        }

        // ---------------- menus ----------------
        "menus/CheckboxMenuItem" => {
            let raw_items = node
                .props
                .get("items")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let menu = parse_menu_items(raw_items, disabled, view, &sk, &ntype, &id, window, cx);
            DropdownMenu::new(id, non_empty_or(&best_label(node), "View options"), menu)
                .disabled(disabled)
                .variant(button_variant(prop_str(node, "buttonVariant").as_deref()))
                .into_any_element()
        }

        "menus/MegaMenu" => {
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut nav = NavigationMenu::new(id).on_select(move |val, _, cx| {
                emit_event(&v1, &sk1, &nt1, "change", json!(val.to_string()), cx);
            });
            let entries = extract_item_objects(node);
            if entries.is_empty() {
                nav = nav.entry("Product", [Choice::new("overview", "Overview")]);
            } else {
                for (ix, e) in entries.iter().enumerate() {
                    let title = obj_str(&e, &["label", "title"])
                        .unwrap_or_else(|| format!("Section {}", ix + 1));
                    let mut links: Vec<Choice> = e
                        .get("items")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .enumerate()
                                .map(|(jx, sub)| {
                                    let sub_obj = sub.as_object();
                                    let lbl = sub_obj
                                        .and_then(|m| obj_str(m, &["label", "title"]))
                                        .filter(|s| !s.is_empty())
                                        .unwrap_or_else(|| format!("{title} {}", jx + 1));
                                    let val = sub_obj
                                        .and_then(|m| obj_str(m, &["value", "href"]))
                                        .filter(|s| !s.is_empty())
                                        .unwrap_or_else(|| format!("item-{ix}-{jx}"));
                                    Choice::new(val, lbl)
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if links.is_empty() {
                        links.push(Choice::new(format!("item-{ix}-0"), title.clone()));
                    }
                    nav = nav.entry(title, links);
                }
            }
            nav.into_any_element()
        }

        "menus/MenuBar Menu" => {
            let top = extract_item_objects(node);
            let mut bar = h_stack().flex_wrap().gap_1();
            if top.is_empty() {
                let menu = parse_menu_items(&[], disabled, view, &sk, &ntype, &id, window, cx);
                bar = bar.child(
                    DropdownMenu::new((id, "m0"), non_empty_or(&best_label(node), "Menu"), menu)
                        .disabled(disabled)
                        .variant(ButtonVariant::Ghost),
                );
            } else {
                for (ix, m) in top.iter().enumerate() {
                    let lbl = obj_str(&m, &["label"]).unwrap_or_else(|| format!("Menu {}", ix + 1));
                    let sub = m
                        .get("items")
                        .and_then(Value::as_array)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]);
                    let menu_id = ElementId::from(format!("{eid}-mb-{ix}"));
                    let menu = parse_menu_items(
                        sub,
                        disabled || obj_bool(&m, "disabled"),
                        view,
                        &sk,
                        &ntype,
                        &menu_id,
                        window,
                        cx,
                    );
                    bar = bar.child(
                        DropdownMenu::new(SharedString::from(format!("{eid}-mb-{ix}")), lbl, menu)
                            .disabled(disabled || obj_bool(&m, "disabled"))
                            .variant(ButtonVariant::Ghost),
                    );
                }
            }
            bar.into_any_element()
        }

        // ---------------- misc ----------------
        "misc/BarcodeDisplay" => {
            let raw = prop_str(node, "value").unwrap_or_default();
            let code: String = raw.chars().filter(|c| (' '..='~').contains(c)).collect();
            let safe = if code.trim().is_empty() {
                "ELY-128".to_owned()
            } else {
                code
            };
            match Barcode::code128(&safe) {
                Ok(b) => b.into_any_element(),
                Err(_) => Code::new(safe).into_any_element(),
            }
        }

        "misc/ChangeLog Viewer" => {
            let mut cl = Changelog::new();
            let items = extract_item_objects(node);
            if items.is_empty() {
                cl = cl.release(
                    Release::new("0.2.0", "2026-10-01")
                        .summary(
                            prop_str(node, "sourceNote").unwrap_or_else(|| "Release notes".into()),
                        )
                        .change(Change::Added, "Catalogue coverage"),
                );
            } else {
                for (ix, it) in items.iter().enumerate() {
                    let ver = obj_str(&it, &["version", "label"])
                        .unwrap_or_else(|| format!("0.{}.0", ix + 1));
                    let date = obj_str(&it, &["date"]).unwrap_or_else(|| "2026-10-01".into());
                    let summary = obj_str(&it, &["content", "description"]).unwrap_or_default();
                    let mut rel = Release::new(ver, date);
                    if !summary.is_empty() {
                        rel = rel.summary(summary);
                    }
                    rel = rel.change(Change::Changed, "Updated");
                    cl = cl.release(rel);
                }
            }
            cl.into_any_element()
        }

        "misc/PrintButton" => {
            let lbl = prop_str(node, "actionLabel")
                .or_else(|| prop_str(node, "label"))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Print".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let btn = Button::new(id, lbl)
                .icon(IconName::Printer)
                .variant(ButtonVariant::Secondary)
                .disabled(disabled || prop_bool(node, "sourceWarning"))
                .on_click(move |_, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "ely:action", json!("print"), cx);
                });
            if let Some(note) = prop_str(node, "sourceNote").filter(|s| !s.is_empty()) {
                v_stack()
                    .gap_1()
                    .child(btn)
                    .child(Caption::new(note))
                    .into_any_element()
            } else {
                btn.into_any_element()
            }
        }

        "misc/Terms" => {
            let msg =
                best_body(node).unwrap_or_else(|| "Review cookie and terms preferences.".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut cb = CookieBanner::new(id, msg, move |picked, _, cx| {
                let vals: Vec<Value> = picked.iter().map(|s| json!(s.to_string())).collect();
                emit_event(&v1, &sk1, &nt1, "change", Value::Array(vals), cx);
            })
            .disabled(disabled);
            let kinds = arr_objs(node, "cookieKinds");
            if kinds.is_empty() {
                cb = cb.kind("Necessary", "Required for core features.");
            } else {
                for (ix, k) in kinds.iter().enumerate() {
                    let name = obj_str(&k, &["label", "value"])
                        .unwrap_or_else(|| format!("Option {}", ix + 1));
                    let detail = obj_str(&k, &["content", "description"])
                        .unwrap_or_else(|| "Optional preference".into());
                    cb = cb.kind(name, detail);
                }
            }
            cb.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
