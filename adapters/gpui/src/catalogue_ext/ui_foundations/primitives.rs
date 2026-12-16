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
        "primitives/FocusRing"
            | "primitives/FocusScope"
            | "primitives/Icon"
            | "primitives/Image"
            | "primitives/IntersectionObserver"
            | "primitives/Measure"
            | "primitives/Overlay"
            | "primitives/Pressable"
            | "primitives/Tooltip Trigger"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let disabled = prop_disabled(node);

    let el: AnyElement = match kind {
        "primitives/FocusRing" => {
            let label = prop_str(node, "value")
                .or_else(|| best_body(node))
                .unwrap_or_else(|| non_empty_or(&best_label(node), "FocusRing"));
            let theme = cx.theme();
            div()
                .id(eid)
                .tab_index(0)
                .px_3()
                .py_1p5()
                .rounded(theme.radius(Radius::Md))
                .border_1()
                .border_color(theme.colors.border)
                .focus_ring(cx)
                .child(label)
                .into_any_element()
        }
        "primitives/FocusScope" => {
            let handle = window
                .use_keyed_state((gpui::ElementId::from(eid.clone()), "fs"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let theme = cx.theme();
            let mut scope = FocusScope::new(&handle)
                .trap()
                .flex()
                .flex_wrap()
                .w_full()
                .min_w_0()
                .gap_2()
                .p_2()
                .rounded(theme.radius(Radius::Md))
                .border_1()
                .border_color(theme.colors.border);
            if node.children.is_empty() {
                let items = extract_string_items(node);
                if items.is_empty() {
                    scope = scope.child(
                        div()
                            .id(SharedString::from(format!("{eid}-stop-0")))
                            .tab_index(0)
                            .px_2()
                            .py_1()
                            .border_1()
                            .border_color(theme.colors.border)
                            .focus_ring(cx)
                            .child(non_empty_or(&best_label(node), "Focus item")),
                    );
                } else {
                    for (idx, item) in items.into_iter().enumerate() {
                        let selector = format!("focus-scope-item-{idx}");
                        let label_selector = format!("focus-scope-label-{idx}");
                        scope = scope.child(
                            div()
                                .id(SharedString::from(format!("{eid}-stop-{idx}")))
                                .debug_selector(move || selector)
                                .min_w_0()
                                .max_w_full()
                                .tab_index(0)
                                .px_2()
                                .py_1()
                                .border_1()
                                .border_color(theme.colors.border)
                                .focus_ring(cx)
                                .aria_label(item.clone())
                                .child(
                                    div()
                                        .debug_selector(move || label_selector)
                                        .w_full()
                                        .min_w_0()
                                        .whitespace_normal()
                                        .child(Paragraph::new(item)),
                                ),
                        );
                    }
                }
            } else {
                for ch in render_children_group(node, &eid, view_state, window, cx, view) {
                    scope = scope.child(ch);
                }
            }
            scope.into_any_element()
        }
        "primitives/Icon" => {
            let samples = node
                .props
                .get("iconSamples")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if samples.is_empty() {
                let name = prop_str(node, "name").or_else(|| prop_str(node, "icon"));
                Icon::new(icon_by_name(name.as_deref(), IconName::Sparkles))
                    .size(IconSize::Md)
                    .into_any_element()
            } else {
                let mut row = h_stack().flex_wrap().gap_2();
                for s in samples {
                    let name = s.get("name").and_then(Value::as_str);
                    let icon_name = icon_by_name(name, IconName::Sparkles);
                    let sz = match s.get("size").and_then(value_to_f64).map(|v| v as u32) {
                        Some(12) => IconSize::Xs,
                        Some(14) => IconSize::Sm,
                        Some(20) => IconSize::Lg,
                        Some(24) => IconSize::Xl,
                        Some(32) => IconSize::Xxl,
                        _ => IconSize::Md,
                    };
                    row = row.child(Icon::new(icon_name).size(sz));
                }
                row.into_any_element()
            }
        }
        "primitives/Image" => {
            let src = prop_str(node, "src").unwrap_or_default();
            let img_el = if src.is_empty() {
                Image::placeholder(eid)
            } else {
                Image::new(eid, image_source(&src))
            };
            img_el
                .w(px(198.))
                .h(px(132.))
                .rounded(cx.theme().radius(Radius::Lg))
                .into_any_element()
        }
        "primitives/IntersectionObserver" => {
            let visible =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "vis"), cx, |_, _| {
                    false
                });
            let is_vis = *visible.read(cx);
            let vis_up = visible;
            let text = best_body(node).unwrap_or_else(|| non_empty_or(&best_label(node), "Marker"));
            IntersectionObserver::new(eid, move |seen, _, cx| {
                vis_up.update(cx, |v, cx| {
                    *v = seen;
                    cx.notify();
                });
            })
            .p_2()
            .border_1()
            .border_color(cx.theme().colors.border)
            .child(Label::new(format!(
                "{text} ({})",
                if is_vis { "visible" } else { "out of view" }
            )))
            .into_any_element()
        }
        "primitives/Measure" => {
            let bounds_state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "meas"), cx, |_, _| {
                    None::<Bounds<Pixels>>
                });
            let measured = *bounds_state.read(cx);
            let st_up = bounds_state;
            let body =
                best_body(node).unwrap_or_else(|| non_empty_or(&best_label(node), "Measured"));
            let note = measured
                .map(|b| {
                    format!(
                        "{:.0} x {:.0}",
                        f32::from(b.size.width),
                        f32::from(b.size.height)
                    )
                })
                .unwrap_or_else(|| "measuring".into());
            Measure::new(eid, move |b, _, cx| {
                st_up.update(cx, |prev, cx| {
                    *prev = Some(b);
                    cx.notify();
                });
            })
            .p_2()
            .border_1()
            .border_color(cx.theme().colors.border)
            .child(
                v_stack()
                    .gap_1()
                    .child(Paragraph::new(body))
                    .child(Caption::new(note)),
            )
            .into_any_element()
        }
        "primitives/Overlay" => {
            let open = prop_open(view_state, &state_key, node);
            let label = non_empty_or(&best_label(node), "Show overlay");
            let title = non_empty_or(&best_title(node), "Overlay");
            let body = best_body(node).unwrap_or_default();
            let v_open = view.clone();
            let sk_open = state_key.clone();
            let ntype = node.node_type.clone();
            let mut stack = v_stack().gap_2().child(
                Button::new(SharedString::from(format!("{eid}-open")), label)
                    .variant(ButtonVariant::Secondary)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        emit_event(&v_open, &sk_open, &ntype, "change", json!(true), cx);
                    }),
            );
            if open {
                let v_dis = view.clone();
                let sk_dis = state_key.clone();
                let ntype2 = node.node_type.clone();
                let v_btn = view.clone();
                let sk_btn = state_key.clone();
                let ntype3 = node.node_type.clone();
                let close_lbl = prop_str(node, "closeLabel").unwrap_or_else(|| "Close".into());
                stack = stack.child(
                    Backdrop::new(eid.clone())
                        .place(Place::Center)
                        .on_dismiss(move |_, cx| {
                            emit_event(&v_dis, &sk_dis, &ntype2, "change", json!(false), cx);
                        })
                        .child(
                            Card::new()
                                .header(CardHeader::new(title).description(body))
                                .footer(
                                    Button::new(
                                        SharedString::from(format!("{eid}-close")),
                                        close_lbl,
                                    )
                                    .size(ControlSize::Sm)
                                    .on_click(
                                        move |_, _, cx| {
                                            emit_event(
                                                &v_btn,
                                                &sk_btn,
                                                &ntype3,
                                                "change",
                                                json!(false),
                                                cx,
                                            );
                                        },
                                    ),
                                ),
                        ),
                );
            }
            stack.into_any_element()
        }
        "primitives/Pressable" => {
            let counts = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "press-cnt"),
                cx,
                |_, _| (0u32, 0u32),
            );
            let (taps, holds) = *counts.read(cx);
            let label = non_empty_or(&best_label(node), "Press");
            let c_press = counts.clone();
            let c_hold = counts;
            let v = view.clone();
            let nid = node.id.clone();
            let ntype = node.node_type.clone();
            let v2 = view.clone();
            let nid2 = node.id.clone();
            let ntype2 = node.node_type.clone();
            Pressable::new(eid, move |pressed, _, cx| {
                let theme = cx.theme();
                div()
                    .px_3()
                    .py_2()
                    .rounded(theme.radius(Radius::Md))
                    .border_1()
                    .border_color(theme.colors.border)
                    .bg(if pressed {
                        theme.colors.active
                    } else {
                        theme.colors.surface
                    })
                    .child(Label::new(format!("{label} (taps {taps} · holds {holds})")))
                    .into_any_element()
            })
            .on_press(move |_, cx| {
                c_press.update(cx, |(t, _), cx| {
                    *t += 1;
                    cx.notify();
                });
                emit_event(&v, &nid, &ntype, "click", json!("press"), cx);
            })
            .on_long_press(move |_, cx| {
                c_hold.update(cx, |(_, h), cx| {
                    *h += 1;
                    cx.notify();
                });
                emit_event(&v2, &nid2, &ntype2, "ely:action", json!("long-press"), cx);
            })
            .into_any_element()
        }
        "primitives/Tooltip Trigger" => {
            let label = non_empty_or(&best_label(node), "Hover me");
            let follow = prop_str(node, "followText");
            let tip = follow
                .clone()
                .or_else(|| best_body(node))
                .or_else(|| prop_str(node, "tooltipNote"))
                .unwrap_or_else(|| "Tooltip".into());
            let mut tt = TooltipTrigger::new(
                gpui::ElementId::from(eid.clone()),
                Button::new(SharedString::from(format!("{eid}-btn")), label)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm),
                move |_, _| Label::new(tip.clone()).into_any_element(),
            );
            if follow.is_some() {
                tt = tt.follow_mouse();
            }
            tt.into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
