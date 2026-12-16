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
        "motion/LoadingButton"
            | "navigation/JumpTo"
            | "navigation/Sidebar Navigation"
            | "navigation/TabOverflowMenu"
            | "onboarding/Coachmark"
            | "overlays/Tooltip"
            | "primitives/Box"
            | "primitives/Canvas"
            | "primitives/ClickOutside"
            | "primitives/Clipboard"
            | "primitives/For"
            | "primitives/Fragment"
            | "primitives/HoverArea"
            | "primitives/IconSet"
            | "primitives/KeyboardHandler"
            | "primitives/Portal"
            | "primitives/Show"
            | "primitives/Slot"
            | "primitives/Spacer"
            | "primitives/Svg"
            | "primitives/Text"
            | "primitives/VisuallyHidden"
    ) {
        return None;
    }
    let disabled = prop_disabled(node);
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();
    let id = gpui::ElementId::from(eid.clone());

    let el: AnyElement = match kind {
        // ---------------- motion ----------------
        "motion/LoadingButton" => {
            let loading = view_state
                .value(&sk)
                .and_then(Value::as_bool)
                .unwrap_or_else(|| prop_bool(node, "loading"));
            let lbl = prop_str(node, "actionLabel")
                .or_else(|| prop_str(node, "label"))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Save".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            Button::new(id, lbl)
                .variant(button_variant(prop_str(node, "buttonVariant").as_deref()))
                .loading(loading)
                .disabled(disabled)
                .on_click(move |_, _, cx| {
                    emit_event(&v1, &sk1, &nt1, "change", json!(!loading), cx);
                })
                .into_any_element()
        }

        // ---------------- navigation ----------------
        "navigation/JumpTo" => {
            let lines = prop_f64(node, "max").unwrap_or(240.0).max(1.0) as usize;
            let ti = held_input(
                SharedString::from(format!("{eid}-goto-in")),
                &prop_str(node, "value").unwrap_or_else(|| "1".into()),
                &prop_str(node, "placeholder").unwrap_or_else(|| "Line or line:column".into()),
                None,
                disabled,
                view_state,
                &sk,
                &ntype,
                window,
                cx,
                view,
            );
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            GoToLine::new(id, &ti, lines)
                .on_jump(move |line, col, _, cx| {
                    emit_event(
                        &v1,
                        &sk1,
                        &nt1,
                        "change",
                        json!({ "line": line, "column": col }),
                        cx,
                    );
                })
                .into_any_element()
        }

        "navigation/Sidebar Navigation" => {
            let folded = prop_bool(node, "folded");
            let active_key = view_state
                .value(&sk)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let mut sb = Sidebar::new((id, "sb"), folded);
            let mut selected_content = None;
            for (ix, it) in extract_item_objects(node).iter().enumerate() {
                let lbl = obj_str(it, &["label"]).unwrap_or_else(|| format!("Item {}", ix + 1));
                let val = obj_str(it, &["value"]).unwrap_or_else(|| lbl.clone());
                let icon = icon_by_name(obj_str(it, &["icon"]).as_deref(), IconName::Circle);
                let active = active_key.as_deref() == Some(val.as_str())
                    || (active_key.is_none() && obj_bool(it, "selected"));
                if active {
                    selected_content = obj_str(it, &["content"]);
                }
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                let href = obj_str(it, &["href"]);
                sb = sb.child(
                    NavItem::new(SharedString::from(format!("{eid}-ni-{ix}")), icon, lbl)
                        .active(active)
                        .folded(folded)
                        .on_click(move |_, cx| {
                            emit_event(&v1, &sk1, &nt1, "change", json!(val), cx);
                            if let Some(href) = &href {
                                emit_event(&v1, &sk1, &nt1, "ely:action", json!(href), cx);
                            }
                        }),
                );
            }
            for (gix, grp) in arr_objs(node, "groups").iter().enumerate() {
                let gtitle =
                    obj_str(grp, &["label"]).unwrap_or_else(|| format!("Group {}", gix + 1));
                let mut ng =
                    NavGroup::new(SharedString::from(format!("{eid}-ng-{gix}")), gtitle, true)
                        .folded(folded);
                if let Some(sub) = grp.get("items").and_then(Value::as_array) {
                    for (ix, it) in sub.iter().filter_map(Value::as_object).enumerate() {
                        let lbl =
                            obj_str(it, &["label"]).unwrap_or_else(|| format!("Link {}", ix + 1));
                        let val = obj_str(it, &["value"]).unwrap_or_else(|| lbl.clone());
                        let icon =
                            icon_by_name(obj_str(it, &["icon"]).as_deref(), IconName::Folder);
                        let active = active_key.as_deref() == Some(val.as_str())
                            || (active_key.is_none() && obj_bool(it, "selected"));
                        if active {
                            selected_content = obj_str(it, &["content"]);
                        }
                        let v1 = view.clone();
                        let sk1 = sk.clone();
                        let nt1 = ntype.clone();
                        let href = obj_str(it, &["href"]);
                        let mut item = NavItem::new(
                            SharedString::from(format!("{eid}-ngi-{gix}-{ix}")),
                            icon,
                            lbl,
                        )
                        .active(active)
                        .folded(folded)
                        .on_click(move |_, cx| {
                            emit_event(&v1, &sk1, &nt1, "change", json!(val), cx);
                            if let Some(href) = &href {
                                emit_event(&v1, &sk1, &nt1, "ely:action", json!(href), cx);
                            }
                        });
                        if let Some(cnt) = obj_str(it, &["count"]).filter(|s| !s.is_empty()) {
                            item = item.count(cnt);
                        }
                        ng = ng.child(item);
                    }
                }
                sb = sb.child(ng);
            }
            let content = selected_content.unwrap_or_default();
            h_stack()
                .gap_2()
                .h(px(240.))
                .child(sb)
                .when(!content.is_empty(), |stack| {
                    stack.child(Card::new().header(CardHeader::new("Content").description(content)))
                })
                .into_any_element()
        }
        "navigation/TabOverflowMenu" => {
            let tabs = extract_choices(node);
            if tabs.is_empty() {
                div().into_any_element()
            } else {
                let selected = view_state
                    .value(&sk)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "value"));
                let v1 = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                let menu =
                    TabOverflowMenu::new(eid.clone(), tabs).on_select(move |value, _, cx| {
                        emit_event(&v1, &sk1, &nt1, "change", json!(value.as_ref()), cx);
                    });
                match selected {
                    Some(selected) => menu.selected(selected).into_any_element(),
                    None => menu.into_any_element(),
                }
            }
        }

        // ---------------- onboarding ----------------
        "onboarding/Coachmark" => {
            let title = non_empty_or(&best_label(node), "Coachmark");
            let body = best_body(node).unwrap_or_else(|| "Pin views you use often.".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let v2 = view.clone();
            let sk2 = sk.clone();
            let nt2 = ntype.clone();
            let fh = FeatureHighlight::new(
                (id.clone(), "fh"),
                IconName::Sparkles,
                title.clone(),
                body.clone(),
                move |_, cx| {
                    emit_event(&v1, &sk1, &nt1, "ely:action", json!("try"), cx);
                },
                move |_, cx| {
                    emit_event(&v2, &sk2, &nt2, "ely:action", json!("dismiss"), cx);
                },
            )
            .disabled(disabled);
            let v3 = view.clone();
            let sk3 = sk.clone();
            let nt3 = ntype.clone();
            let hs = Hotspot::new((id, "hs"), title, body, move |_, cx| {
                emit_event(&v3, &sk3, &nt3, "ely:action", json!("got-it"), cx);
            })
            .disabled(disabled);
            h_stack()
                .items_start()
                .gap_3()
                .child(div().flex_1().child(fh))
                .child(hs)
                .into_any_element()
        }

        // ---------------- overlays ----------------
        "overlays/Tooltip" => {
            let lbl = non_empty_or(&best_label(node), "Hover target");
            let tip = best_body(node).unwrap_or_else(|| "Tooltip details".into());
            let sc = prop_str(node, "shortcut").unwrap_or_default();
            let trigger = Button::new((id.clone(), "tt-btn"), lbl)
                .variant(button_variant(prop_str(node, "buttonVariant").as_deref()))
                .disabled(disabled);
            TooltipTrigger::new(id, trigger, move |_, _| {
                if sc.is_empty() {
                    Label::new(tip.clone()).into_any_element()
                } else {
                    h_stack()
                        .gap_2()
                        .items_center()
                        .child(Label::new(tip.clone()))
                        .child(KbdCombo::new(&sc))
                        .into_any_element()
                }
            })
            .into_any_element()
        }

        // ---------------- primitives ----------------
        "primitives/Box" => {
            let title = prop_str(node, "text")
                .filter(|s| !s.is_empty())
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_else(|| "Box".into());
            let mut row = h_stack().flex_wrap().gap_2();
            for b in arr_objs(node, "boxes") {
                let tone = obj_str(&b, &["tone"]).unwrap_or_else(|| "surface".into());
                let inner = div().p_3().child(Label::new(tone.clone()));
                row = row.child(if tone == "sunken" {
                    Well::new().child(inner).into_any_element()
                } else {
                    Card::new().child(inner).into_any_element()
                });
            }
            v_stack()
                .gap_2()
                .child(row)
                .child(Caption::new(title))
                .into_any_element()
        }

        "primitives/Canvas" => {
            let accent = cx.theme().colors.accent;
            let border = cx.theme().colors.border;
            let label = prop_str(node, "alt")
                .or_else(|| prop_str(node, "text"))
                .unwrap_or_else(|| "Canvas".into());
            v_stack()
                .gap_1()
                .child(
                    div()
                        .w_full()
                        .h(px(72.))
                        .border_1()
                        .border_color(border)
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    let mut inset = bounds;
                                    inset.origin = inset.origin + point(px(8.), px(8.));
                                    inset.size = size(
                                        (inset.size.width - px(16.)).max(px(4.)),
                                        (inset.size.height - px(16.)).max(px(4.)),
                                    );
                                    window.paint_quad(fill(inset, accent.opacity(0.2)));
                                },
                            )
                            .size_full(),
                        ),
                )
                .child(Caption::new(label))
                .into_any_element()
        }

        "primitives/ClickOutside" => {
            let lbl = non_empty_or(&best_label(node), "Open panel");
            let items = extract_string_list(node, "items");
            Popover::new(id, lbl, move |_, _| {
                let mut col = v_stack().gap_1();
                for it in &items {
                    col = col.child(Label::new(it.clone()));
                }
                col
            })
            .disabled(disabled)
            .into_any_element()
        }

        "primitives/Clipboard" => {
            let val = prop_str(node, "value").unwrap_or_else(|| "Ely".into());
            let lbl = non_empty_or(&best_label(node), "Copy");
            h_stack()
                .items_center()
                .gap_2()
                .child(Label::new(lbl))
                .child(CopyableText::new((id.clone(), "ct"), val.clone()).disabled(disabled))
                .child(
                    div()
                        .debug_selector(|| "clipboard-copy".into())
                        .child(CopyButton::new((id, "cb"), val).disabled(disabled)),
                )
                .into_any_element()
        }

        "primitives/For" => {
            let items = extract_string_list(node, "items");
            let mut col = v_stack().gap_1();
            for (ix, it) in items.into_iter().enumerate() {
                col = col.child(ListItem::new(
                    SharedString::from(format!("{eid}-for-{ix}")),
                    it,
                ));
            }
            col.into_any_element()
        }

        "primitives/Fragment" => {
            let val = prop_str(node, "value").unwrap_or_else(|| "two siblings".into());
            let after = prop_str(node, "after").unwrap_or_default();
            let icon = icon_by_name(prop_str(node, "fragmentIcon").as_deref(), IconName::Layers);
            h_stack()
                .items_center()
                .gap_2()
                .child(Icon::new(icon).size(IconSize::Sm))
                .child(Label::new(val))
                .child(Code::new(after))
                .into_any_element()
        }

        "primitives/HoverArea" => {
            let lbl = non_empty_or(&best_label(node), "Hover target");
            let inside = prop_str(node, "hoverInside").unwrap_or_else(|| "Pointer inside".into());
            HoverCard::new(
                id,
                Well::new().child(div().p_2().child(Label::new(lbl))),
                move |_, _| Label::new(inside.clone()),
            )
            .into_any_element()
        }

        "primitives/IconSet" => {
            let items = extract_string_list(node, "items");
            let mut grid = SimpleGrid::new(id, px(44.), px(6.));
            for name in items {
                let icon = icon_by_name(Some(&name), IconName::Circle);
                grid = grid.child(div().p_1().child(Icon::new(icon).size(IconSize::Md)));
            }
            grid.into_any_element()
        }

        "primitives/KeyboardHandler" => {
            let val = prop_str(node, "value").unwrap_or_else(|| ".on_key_down(...)".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            div()
                .id(id)
                .p_2()
                .on_key_down(move |ev, _, cx| {
                    emit_event(
                        &v1,
                        &sk1,
                        &nt1,
                        "ely:action",
                        json!(ev.keystroke.key.clone()),
                        cx,
                    );
                })
                .child(
                    h_stack()
                        .gap_2()
                        .items_center()
                        .child(KbdCombo::new("Meta+K"))
                        .child(Code::new(val)),
                )
                .into_any_element()
        }

        "primitives/Portal" => {
            let lbl = non_empty_or(&best_label(node), "Open portal");
            let body = best_body(node)
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_else(|| "Portal content".into());
            Popover::new(id, lbl, move |_, _| {
                div().p_2().child(Label::new(body.clone()))
            })
            .disabled(disabled)
            .into_any_element()
        }

        "primitives/Show" => {
            let shown = view_state.current_bool(&sk, node);
            let lbl = non_empty_or(&best_label(node), "Show");
            let body = best_body(node).unwrap_or_else(|| "Visible content".into());
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut col = v_stack().gap_2().child(
                Switch::new((id, "show-sw"), shown)
                    .label(lbl)
                    .disabled(disabled)
                    .on_change(move |next, _, cx| {
                        emit_event(&v1, &sk1, &nt1, "change", json!(next), cx);
                    }),
            );
            if shown {
                col = col.child(Well::new().child(div().p_2().child(Label::new(body))));
            }
            col.into_any_element()
        }

        "primitives/Slot" => {
            let lbl = non_empty_or(&best_label(node), "Slot");
            let icon = icon_by_name(prop_str(node, "slotIcon").as_deref(), IconName::Sparkles);
            let val = prop_str(node, "value").unwrap_or_else(|| "slot".into());
            Card::new()
                .header(CardHeader::new(lbl))
                .child(
                    h_stack()
                        .gap_2()
                        .p_2()
                        .items_center()
                        .child(Icon::new(icon).size(IconSize::Sm))
                        .child(Code::new(val)),
                )
                .into_any_element()
        }

        "primitives/Spacer" => {
            let before = prop_str(node, "before").unwrap_or_default();
            let after = prop_str(node, "after").unwrap_or_default();
            let leading = icon_by_name(prop_str(node, "leadingIcon").as_deref(), IconName::Menu);
            let trailing = icon_by_name(
                prop_str(node, "trailingIcon").as_deref(),
                IconName::Settings,
            );
            h_stack()
                .w_full()
                .items_center()
                .gap_2()
                .child(Icon::new(leading).size(IconSize::Sm))
                .child(Label::new(before))
                .child(div().flex_1())
                .child(Label::new(after))
                .child(Icon::new(trailing).size(IconSize::Sm))
                .into_any_element()
        }

        "primitives/Svg" => {
            let samples = arr_objs(node, "svgSamples");
            let mut row = h_stack().flex_wrap().items_center().gap_3();
            if samples.is_empty() {
                row = row.child(Icon::new(IconName::Compass).size(IconSize::Lg));
            } else {
                for s in samples {
                    let name = obj_str(&s, &["name", "label"]);
                    let icon = icon_by_name(name.as_deref(), IconName::Compass);
                    row = row.child(Icon::new(icon).size(IconSize::Lg));
                }
            }
            row.into_any_element()
        }

        "primitives/Text" => {
            let runs = arr_objs(node, "runs");
            if runs.is_empty() {
                let body = best_body(node)
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_else(|| "Text".into());
                Paragraph::new(body).into_any_element()
            } else {
                let accent = cx.theme().colors.accent;
                let mut row = h_stack().flex_wrap().gap_1();
                for r in runs {
                    let txt = obj_str(&r, &["value", "text"]).unwrap_or_default();
                    if obj_bool(&r, "accent") {
                        row = row.child(div().text_color(accent).child(Label::new(txt)));
                    } else {
                        row = row.child(Label::new(txt));
                    }
                }
                row.into_any_element()
            }
        }

        "primitives/VisuallyHidden" => {
            let lbl = non_empty_or(&best_label(node), "Skip to content");
            let target = window
                .use_keyed_state(
                    SharedString::from(format!("{eid}-skip-target")),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone();
            h_stack()
                .gap_2()
                .items_center()
                .child(SkipLink::new(id, lbl, &target))
                .child(div().track_focus(&target).child(Caption::new("Target")))
                .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
