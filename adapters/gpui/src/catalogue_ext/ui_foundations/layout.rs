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
        "layout/AspectRatio"
            | "layout/Container"
            | "layout/Dock"
            | "layout/Drawer"
            | "layout/FloatingPanel"
            | "layout/Page"
            | "layout/ScrollArea"
            | "layout/ScrollShadow"
            | "layout/ScrollToTop"
            | "layout/Scrollbar"
            | "layout/Sheet"
            | "layout/Sidebar"
            | "layout/StickyHeader"
            | "layout/Viewport"
            | "layout/Workspace"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let disabled = prop_disabled(node);

    let el: AnyElement = match kind {
        "layout/AspectRatio" => {
            let ratio = prop_f64(node, "ratio")
                .or_else(|| {
                    node.props
                        .get("aspects")
                        .and_then(Value::as_array)
                        .and_then(|arr| arr.first())
                        .and_then(|a| a.get("ratio"))
                        .and_then(value_to_f64)
                })
                .filter(|r| r.is_finite() && *r > 0.0)
                .unwrap_or(16.0 / 9.0) as f32;
            let mut frame = AspectRatio::new(ratio);
            if node.children.is_empty() {
                frame = frame.child(Card::new().header(CardHeader::new(non_empty_or(
                    &prop_str(node, "value").unwrap_or_default(),
                    "Aspect Ratio",
                ))));
            } else {
                for ch in render_children_group(node, &eid, view_state, window, cx, view) {
                    frame = frame.child(ch);
                }
            }
            div().w(px(280.)).child(frame).into_any_element()
        }
        "layout/Container" => {
            let size = match prop_str(node, "size").as_deref() {
                Some("sm") => ContainerSize::Sm,
                Some("lg") => ContainerSize::Lg,
                _ => ContainerSize::Md,
            };
            let mut container = Container::new(size);
            if node.children.is_empty() {
                let body = best_body(node)
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_else(|| "Container".into());
                container = container.child(Paragraph::new(body));
            } else {
                for ch in render_children_group(node, &eid, view_state, window, cx, view) {
                    container = container.child(ch);
                }
            }
            container.into_any_element()
        }
        "layout/Dock" => {
            let items = extract_string_items(node);
            let center_text = best_body(node).unwrap_or_else(|| "Center".into());
            let compact = window.viewport_size().width < window.rem_size() * 48.;
            let dock = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "dock"),
                cx,
                |_, cx| {
                    let center = center_text.clone();
                    let mut d = Dock::new(
                        move |_, cx| {
                            div()
                                .size_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(cx.theme().colors.fg_subtle)
                                .child(center.clone())
                                .into_any_element()
                        },
                        |id, _, cx| {
                            div()
                                .debug_selector({
                                    let selector = format!("catalogue-dock-panel-{id}");
                                    move || selector.clone()
                                })
                                .p_2()
                                .text_size(cx.theme().text_size(TextSize::Sm))
                                .text_color(cx.theme().colors.fg_muted)
                                .child(SharedString::from(format!("{id} panel")))
                                .into_any_element()
                        },
                        cx,
                    )
                    .compact(compact);
                    if items.is_empty() {
                        d.add(
                            DockPanel {
                                id: "files".into(),
                                title: "Files".into(),
                                icon: IconName::Folder,
                            },
                            DockSide::Left,
                        );
                        d.add(
                            DockPanel {
                                id: "terminal".into(),
                                title: "Terminal".into(),
                                icon: IconName::Terminal,
                            },
                            DockSide::Bottom,
                        );
                    } else {
                        for (idx, title) in items.iter().enumerate() {
                            let side = match idx % 3 {
                                0 => DockSide::Left,
                                1 => DockSide::Right,
                                _ => DockSide::Bottom,
                            };
                            d.add(
                                DockPanel {
                                    id: SharedString::from(format!("panel-{idx}")),
                                    title: SharedString::from(title.clone()),
                                    icon: IconName::Layers,
                                },
                                side,
                            );
                        }
                    }
                    d
                },
            );
            dock.update(cx, |dock, cx| dock.set_compact(compact, cx));
            div()
                .debug_selector(|| "catalogue-dock".into())
                .w_full()
                .h(px(280.))
                .child(dock)
                .into_any_element()
        }
        "layout/Drawer" => {
            let open = prop_open(view_state, &state_key, node);
            let label = non_empty_or(&best_label(node), "Open drawer");
            let body = best_body(node).unwrap_or_else(|| "Drawer content".into());
            let v_open = view.clone();
            let v_close = view.clone();
            let sk_open = state_key.clone();
            let sk_close = state_key.clone();
            let ntype = node.node_type.clone();
            let ntype2 = node.node_type.clone();
            let mut stack = v_stack().gap_2().child(
                Button::new(SharedString::from(format!("{eid}-open")), label)
                    .variant(ButtonVariant::Secondary)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        emit_event(&v_open, &sk_open, &ntype, "change", json!(true), cx);
                    }),
            );
            if open {
                stack = stack.child(
                    Drawer::new(eid, move |_, cx| {
                        emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                    })
                    .child(Paragraph::new(body)),
                );
            }
            stack.into_any_element()
        }
        "layout/FloatingPanel" => {
            let open = prop_open(view_state, &state_key, node);
            let title = non_empty_or(&best_title(node), "Panel");
            let label = non_empty_or(&best_label(node), "Show panel");
            let body = best_body(node)
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_default();
            let x = prop_f64(node, "x").unwrap_or(120.0).clamp(0.0, 2000.0) as f32;
            let y = prop_f64(node, "y").unwrap_or(120.0).clamp(0.0, 2000.0) as f32;
            let v_tog = view.clone();
            let v_move = view.clone();
            let sk_tog = state_key.clone();
            let nid_move = node.id.clone();
            let ntype = node.node_type.clone();
            let ntype2 = node.node_type.clone();
            let mut stack = v_stack().gap_2().child(
                Button::new(SharedString::from(format!("{eid}-open")), label)
                    .variant(ButtonVariant::Secondary)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        emit_event(&v_tog, &sk_tog, &ntype, "change", json!(!open), cx);
                    }),
            );
            if open {
                stack = stack.child(
                    FloatingPanel::new(eid, title, point(px(x), px(y)))
                        .w(px(240.))
                        .on_move(move |pt, _, cx| {
                            emit_event(
                                &v_move,
                                &nid_move,
                                &ntype2,
                                "ely:action",
                                json!({ "x": f32::from(pt.x), "y": f32::from(pt.y) }),
                                cx,
                            );
                        })
                        .child(Caption::new(body)),
                );
            }
            stack.into_any_element()
        }
        "layout/Page" => {
            let title = non_empty_or(&best_title(node), "Page");
            let mut page = Page::new(title);
            if let Some(sub) = best_body(node) {
                page = page.subtitle(sub);
            }
            if let Some(act_lbl) = prop_str(node, "actionLabel") {
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                let act = prop_str(node, "action").unwrap_or_else(|| act_lbl.clone());
                page = page.action(
                    Button::new(SharedString::from(format!("{eid}-act")), act_lbl)
                        .size(ControlSize::Sm)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            emit_event(&v, &nid, &ntype, "ely:action", json!(act), cx);
                        }),
                );
            }
            if node.children.is_empty() {
                for item in extract_string_items(node) {
                    page = page.child(Card::new().header(CardHeader::new(item)));
                }
            } else {
                for ch in render_children_group(node, &eid, view_state, window, cx, view) {
                    page = page.child(ch);
                }
            }
            page.into_any_element()
        }
        "layout/ScrollArea" => {
            let mut area = ScrollArea::new(eid.clone())
                .vertical()
                .shadows()
                .w_full()
                .h(px(180.));
            if node.children.is_empty() {
                let items = extract_string_items(node);
                if items.is_empty() {
                    area = area.child(Paragraph::new(
                        best_body(node).unwrap_or_else(|| "Scrollable content".into()),
                    ));
                } else {
                    for item in items {
                        area = area.child(div().px_2().py_1().child(Label::new(item)));
                    }
                }
            } else {
                for ch in render_children_group(node, &eid, view_state, window, cx, view) {
                    area = area.child(ch);
                }
            }
            area.into_any_element()
        }
        "layout/ScrollShadow" | "layout/ScrollToTop" | "layout/Scrollbar" => {
            let handle = window
                .use_keyed_state((gpui::ElementId::from(eid.clone()), "sh"), cx, |_, _| {
                    ScrollHandle::new()
                })
                .read(cx)
                .clone();
            let items = extract_string_items(node);
            let mut list = div()
                .id(SharedString::from(format!("{eid}-box")))
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&handle)
                .flex()
                .flex_col();
            if items.is_empty() {
                list = list.child(Paragraph::new(
                    best_body(node).unwrap_or_else(|| "Scroll content".into()),
                ));
            } else {
                for item in items {
                    list = list.child(div().px_2().py_1().child(Label::new(item)));
                }
            }
            let overlay: AnyElement = match kind {
                "layout/ScrollShadow" => ScrollShadow::new(&handle).into_any_element(),
                "layout/ScrollToTop" => {
                    ScrollToTop::new(SharedString::from(format!("{eid}-top")), &handle)
                        .into_any_element()
                }
                _ => Scrollbar::new(
                    SharedString::from(format!("{eid}-sb")),
                    &handle,
                    Axis::Vertical,
                )
                .into_any_element(),
            };
            div()
                .relative()
                .w_full()
                .h(px(180.))
                .child(list)
                .child(overlay)
                .into_any_element()
        }
        "layout/Sheet" => {
            let open = prop_open(view_state, &state_key, node);
            let title = non_empty_or(&best_title(node), "Sheet");
            let label = non_empty_or(&best_label(node), &title);
            let body = best_body(node).unwrap_or_default();
            let v_open = view.clone();
            let v_close = view.clone();
            let sk_open = state_key.clone();
            let sk_close = state_key.clone();
            let ntype = node.node_type.clone();
            let ntype2 = node.node_type.clone();
            let mut stack = v_stack().gap_2().child(
                Button::new(SharedString::from(format!("{eid}-open")), label)
                    .variant(ButtonVariant::Secondary)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        emit_event(&v_open, &sk_open, &ntype, "change", json!(true), cx);
                    }),
            );
            if open {
                stack = stack.child(
                    Sheet::new(eid, Place::Right, title, move |_, cx| {
                        emit_event(&v_close, &sk_close, &ntype2, "change", json!(false), cx);
                    })
                    .child(Paragraph::new(body)),
                );
            }
            stack.into_any_element()
        }
        "layout/Sidebar" => {
            let collapsed = view_state.current_bool(&state_key, node);
            let v_tog = view.clone();
            let sk_tog = state_key.clone();
            let ntype_tog = node.node_type.clone();
            let mut sb = Sidebar::new(gpui::ElementId::from(eid.clone()), collapsed).child(
                Button::new(
                    SharedString::from(format!("{eid}-tog")),
                    if collapsed { ">" } else { "Collapse" },
                )
                .size(ControlSize::Sm)
                .variant(ButtonVariant::Ghost)
                .on_click(move |_, _, cx| {
                    emit_event(&v_tog, &sk_tog, &ntype_tog, "change", json!(!collapsed), cx);
                }),
            );
            let items = node
                .props
                .get("sidebarItems")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for (idx, item) in items.iter().enumerate() {
                let lbl = item
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("Item")
                    .to_owned();
                let icon = icon_by_name(item.get("icon").and_then(Value::as_str), IconName::File);
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                let value = lbl.clone();
                let action = item
                    .get("href")
                    .and_then(Value::as_str)
                    .unwrap_or(&lbl)
                    .to_owned();
                sb = sb.child(
                    Button::new(
                        SharedString::from(format!("{eid}-si-{idx}")),
                        if collapsed { String::new() } else { lbl },
                    )
                    .icon(icon)
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .debug_selector({
                        let selector = format!("catalogue-sidebar-item-{eid}-{idx}");
                        move || selector.clone()
                    })
                    .on_click(move |_, _, cx| {
                        emit_event(&v, &nid, &ntype, "change", json!(value), cx);
                        emit_event(&v, &nid, &ntype, "ely:action", json!(action), cx);
                    }),
                );
            }
            div().h(px(220.)).child(sb).into_any_element()
        }
        "layout/StickyHeader" => {
            let handle = window
                .use_keyed_state((gpui::ElementId::from(eid.clone()), "sh"), cx, |_, _| {
                    ScrollHandle::new()
                })
                .read(cx)
                .clone();
            let groups = node
                .props
                .get("stickyGroups")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut area = ScrollArea::new(SharedString::from(format!("{eid}-sa")))
                .track_scroll(&handle)
                .vertical()
                .w_full()
                .h(px(200.));
            if groups.is_empty() {
                let hdr_text = non_empty_or(&best_title(node), "Section");
                let mut sh = StickyHeader::new(
                    SharedString::from(format!("{eid}-sh")),
                    &handle,
                    move |_, _| {
                        div()
                            .px_2()
                            .py_1()
                            .child(Label::new(hdr_text.clone()))
                            .into_any_element()
                    },
                );
                for item in extract_string_items(node) {
                    sh = sh.child(div().px_2().py_1().child(Caption::new(item)));
                }
                area = area.child(sh);
            } else {
                for (idx, g) in groups.iter().enumerate() {
                    let hdr_text = g
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or("Group")
                        .to_owned();
                    let mut sh = StickyHeader::new(
                        SharedString::from(format!("{eid}-sh-{idx}")),
                        &handle,
                        move |_, _| {
                            div()
                                .px_2()
                                .py_1()
                                .child(Label::new(hdr_text.clone()))
                                .into_any_element()
                        },
                    );
                    if let Some(items) = g.get("items").and_then(Value::as_array) {
                        for item in items.iter().filter_map(Value::as_str) {
                            sh = sh.child(div().px_2().py_1().child(Caption::new(item.to_owned())));
                        }
                    }
                    area = area.child(sh);
                }
            }
            area.into_any_element()
        }
        "layout/Viewport" => {
            let nodes: Vec<(String, f32, f32, f32)> = node
                .props
                .get("nodes")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .enumerate()
                        .map(|(i, n)| {
                            let lbl = n
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or("Node")
                                .to_owned();
                            let x = n
                                .get("x")
                                .and_then(value_to_f64)
                                .unwrap_or((i * 140) as f64)
                                as f32;
                            let y = n.get("y").and_then(value_to_f64).unwrap_or(40.0) as f32;
                            let w = n
                                .get("width")
                                .and_then(value_to_f64)
                                .unwrap_or(120.0)
                                .max(40.0) as f32;
                            (lbl, x, y, w)
                        })
                        .collect()
                })
                .unwrap_or_default();
            let vp = Viewport::new(eid, move |transform, _, cx| {
                let theme = cx.theme();
                let mut canvas = div().size_full();
                for (lbl, x, y, w) in &nodes {
                    let pos = transform.apply(point(px(*x), px(*y)));
                    canvas = canvas.child(
                        div()
                            .absolute()
                            .left(pos.x)
                            .top(pos.y)
                            .w(px(*w) * transform.scale)
                            .p_2()
                            .rounded(theme.radius(Radius::Md))
                            .border_1()
                            .border_color(theme.colors.border)
                            .bg(theme.colors.surface)
                            .child(Label::new(lbl.clone())),
                    );
                }
                canvas.into_any_element()
            })
            .zoom_range(0.1, 8.0);
            div()
                .w_full()
                .h(px(220.))
                .bg(cx.theme().colors.sunken)
                .child(vp)
                .into_any_element()
        }
        "layout/Workspace" => {
            let dock = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "ws-dock"),
                cx,
                |_, cx| {
                    let mut d = Dock::new(
                        |_, _| Label::new("Center").into_any_element(),
                        |id, _, _| Label::new(id.clone()).into_any_element(),
                        cx,
                    );
                    d.add(
                        DockPanel {
                            id: "files".into(),
                            title: "Files".into(),
                            icon: IconName::Folder,
                        },
                        DockSide::Left,
                    );
                    d
                },
            );
            let panes = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "ws-panes"),
                cx,
                |_, _| {
                    PaneGroup::new(|id, _, _| Label::new(format!("Pane {id}")).into_any_element())
                },
            );
            panes.update(cx, |panes, cx| panes.set_disabled(disabled, cx));
            let saved = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "ws-saved"),
                cx,
                |_, _| None::<String>,
            );
            let save_lbl = prop_str(node, "saveLabel").unwrap_or_else(|| "Save layout".into());
            let rest_lbl = prop_str(node, "restoreLabel").unwrap_or_else(|| "Restore".into());
            let has_saved = saved.read(cx).is_some();
            let (d_save, p_save, s_save) = (dock.clone(), panes.clone(), saved.clone());
            let (d_rest, p_rest, s_rest) = (dock, panes.clone(), saved);
            let v_save = view.clone();
            let v_rest = view.clone();
            let nid_save = node.id.clone();
            let nid_rest = node.id.clone();
            let ntype = node.node_type.clone();
            let ntype2 = node.node_type.clone();
            v_stack()
                .gap_2()
                .child(
                    h_stack()
                        .gap_2()
                        .child(
                            Button::new(SharedString::from(format!("{eid}-save")), save_lbl)
                                .size(ControlSize::Sm)
                                .disabled(disabled)
                                .on_click(move |_, _, cx| {
                                    let json = Workspace::capture(d_save.read(cx), p_save.read(cx))
                                        .to_json();
                                    s_save.update(cx, |s, cx| {
                                        *s = Some(json);
                                        cx.notify();
                                    });
                                    emit_event(
                                        &v_save,
                                        &nid_save,
                                        &ntype,
                                        "ely:action",
                                        json!("save"),
                                        cx,
                                    );
                                }),
                        )
                        .child(
                            Button::new(SharedString::from(format!("{eid}-rest")), rest_lbl)
                                .size(ControlSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .disabled(disabled || !has_saved)
                                .on_click(move |_, _, cx| {
                                    if let Some(json) = s_rest.read(cx).clone()
                                        && let Ok(ws) = Workspace::from_json(&json)
                                    {
                                        let _ = ws.apply(&d_rest, &p_rest, cx);
                                    }
                                    emit_event(
                                        &v_rest,
                                        &nid_rest,
                                        &ntype2,
                                        "ely:action",
                                        json!("restore"),
                                        cx,
                                    );
                                }),
                        ),
                )
                .child(div().w_full().h(px(180.)).child(panes))
                .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
