use super::*;

pub(super) fn render_shell(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    let disabled = prop_disabled(node);
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();

    let el: AnyElement = match kind {
        "shell/AboutDialog" => {
            let name = non_empty_or(&best_label(node), "Application");
            let version = prop_str(node, "value").unwrap_or_else(|| "0.1.0".into());
            let mut about = AboutDialog::new(name, version);
            if let Some(desc) = best_body(node).filter(|s| !s.is_empty()) {
                about = about.description(desc);
            }
            if let Some(copy) = prop_str(node, "copyright").filter(|s| !s.is_empty()) {
                about = about.copyright(copy);
            }
            about = about.disabled(disabled);
            for item in extract_item_objects(node) {
                if let (Some(l), Some(u)) = (
                    item.get("label").and_then(Value::as_str),
                    item.get("url").and_then(Value::as_str),
                ) {
                    about = about.link(l.to_owned(), u.to_owned());
                }
            }
            let theme = cx.theme();
            div()
                .id(eid.clone())
                .w_full()
                .rounded(theme.radius(Radius::Lg))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.surface)
                .child(about)
                .into_any_element()
        }
        "shell/ActivityBar" => {
            let items = extract_item_objects(node);
            let def_sel = prop_str(node, "selected");
            let sel_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "activity"),
                cx,
                |_, _| def_sel,
            );
            let mut bar = ActivityBar::new(eid.clone());
            for (ix, item) in items.into_iter().enumerate() {
                let id = item
                    .get("value")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| format!("act-{ix}"));
                let label = item
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or(&id)
                    .to_owned();
                let icon = parse_icon(item.get("icon").and_then(Value::as_str), IconName::Folder);
                let mut ai = ActivityItem::new(id, icon, label);
                if let Some(b) = item.get("badge").and_then(Value::as_u64) {
                    ai = ai.badge(b as u32);
                }
                bar = bar.item(ai);
            }
            for (ix, item) in parse_json_array(node, "footerItems")
                .into_iter()
                .enumerate()
            {
                let id = item
                    .get("value")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| format!("foot-{ix}"));
                let label = item
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or(&id)
                    .to_owned();
                let icon = parse_icon(item.get("icon").and_then(Value::as_str), IconName::Settings);
                bar = bar.footer(ActivityItem::new(id, icon, label));
            }
            if let Some(sel) = sel_state.read(cx).clone() {
                bar = bar.selected(sel);
            }
            if !disabled {
                let st = sel_state.clone();
                let v = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                bar = bar.on_select(move |id, _, cx| {
                    st.update(cx, |s, cx| {
                        *s = Some(id.to_string());
                        cx.notify();
                    });
                    emit_event(&v, &sk1, &nt1, "change", json!(id.as_ref()), cx);
                });
            }
            div().h(px(280.)).flex().child(bar).into_any_element()
        }
        "shell/TabBar" => {
            let items = extract_item_objects(node);
            let selected = view_state
                .value(&sk)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "selected"))
                .or_else(|| {
                    items.iter().find_map(|item| {
                        (item.get("selected").and_then(Value::as_bool) == Some(true))
                            .then(|| {
                                item.get("value")
                                    .or_else(|| item.get("id"))
                                    .or_else(|| item.get("label"))
                                    .and_then(Value::as_str)
                                    .map(ToOwned::to_owned)
                            })
                            .flatten()
                    })
                });
            let mut tabs = TabBar::new(gpui::ElementId::from(eid.clone()));
            for (ix, item) in items.iter().enumerate() {
                let label = item
                    .get("label")
                    .or_else(|| item.get("title"))
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| format!("Tab {}", ix + 1));
                let value = item
                    .get("value")
                    .or_else(|| item.get("id"))
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| label.clone());
                let mut tab = WindowTab::new(value, label);
                if let Some(icon) = item.get("icon").and_then(Value::as_str) {
                    tab = tab.icon(parse_icon(Some(icon), IconName::File));
                }
                tabs = tabs.tab(tab);
            }
            if let Some(selected) = selected {
                tabs = tabs.selected(selected);
            }
            tabs = tabs.disabled(disabled);
            if !disabled {
                let v_select = view.clone();
                let sk_select = sk.clone();
                let nt_select = ntype.clone();
                let v_close = view.clone();
                let id_close = nid.clone();
                let nt_close = ntype.clone();
                tabs = tabs
                    .on_select(move |value, _, cx| {
                        emit_event(
                            &v_select,
                            &sk_select,
                            &nt_select,
                            "change",
                            json!(value.to_string()),
                            cx,
                        );
                    })
                    .on_close(move |value, _, cx| {
                        emit_event(
                            &v_close,
                            &id_close,
                            &nt_close,
                            "ely:action",
                            json!({"close": value.as_ref()}),
                            cx,
                        );
                    });
            }
            tabs.into_any_element()
        }
        "shell/ColumnShell" => {
            let cols = parse_json_array(node, "columns");
            let mut shell = ColumnShell::new(eid.clone()).platform(cx.theme().platform);
            if cols.is_empty() {
                shell = shell.column(
                    ShellColumn::new(SharedString::from(format!("{eid}-col-0")))
                        .title(non_empty_or(&best_title(node), "Main"))
                        .child(div().p_3().child(Caption::new("Column content"))),
                );
            } else {
                for (ix, col) in cols.into_iter().enumerate() {
                    let mut sc = ShellColumn::new(SharedString::from(format!("{eid}-col-{ix}")));
                    if let Some(w) = col.get("width").and_then(value_to_f64)
                        && w > 0.0
                    {
                        sc = sc.width(px(w as f32));
                    }
                    if let Some(t) = col.get("title").and_then(Value::as_str) {
                        sc = sc.title(t.to_owned());
                    }
                    if let Some(items) = col.get("items").and_then(Value::as_array) {
                        let mut body = v_stack().gap_1().p_2();
                        for it in items {
                            if let Some(lbl) = it.get("label").and_then(Value::as_str) {
                                body = body.child(Label::new(lbl.to_owned()));
                            }
                        }
                        sc = sc.child(body);
                    }
                    shell = shell.column(sc);
                }
            }
            div()
                .w_full()
                .h(px(220.))
                .border_1()
                .border_color(cx.theme().colors.border)
                .rounded(cx.theme().radius(Radius::Lg))
                .overflow_hidden()
                .child(shell)
                .into_any_element()
        }
        "shell/CrashReporter" => {
            let title = non_empty_or(&best_label(node), "Application");
            let summary = best_body(node).unwrap_or_else(|| "An unexpected error occurred.".into());
            let report = prop_str(node, "value").unwrap_or_else(|| "Thread 0 crashed".into());
            let send_label = prop_str(node, "actionLabel")
                .filter(|label| !label.is_empty())
                .unwrap_or_else(|| "Send report".into());
            let copy_action = prop_str(node, "copyAction")
                .filter(|action| !action.is_empty())
                .unwrap_or_else(|| "copy-report".into());
            let send_action = prop_str(node, "action")
                .filter(|action| !action.is_empty())
                .unwrap_or_else(|| "send-report".into());
            let dismiss_action = prop_str(node, "dismissAction")
                .filter(|action| !action.is_empty())
                .unwrap_or_else(|| "dismiss-report".into());
            let mut cr = CrashReporter::new(title.clone(), summary, report.clone())
                .title(title)
                .details(prop_bool(node, "details"))
                .send_label(send_label)
                .disabled(disabled);
            if !disabled {
                let v0 = view.clone();
                let id0 = nid.clone();
                let nt0 = ntype.clone();
                let copy_report = report.clone();
                cr = cr.on_copy(move |_, cx| {
                    emit_event(
                        &v0,
                        &id0,
                        &nt0,
                        "ely:action",
                        json!({"action": copy_action, "text": copy_report}),
                        cx,
                    );
                });
                let v1 = view.clone();
                let id1 = nid.clone();
                let nt1 = ntype.clone();
                let send_report = report.clone();
                cr = cr.on_send(move |_, cx| {
                    emit_event(
                        &v1,
                        &id1,
                        &nt1,
                        "ely:action",
                        json!({"action": send_action, "text": send_report}),
                        cx,
                    );
                });
                let v2 = view.clone();
                let id2 = nid.clone();
                let nt2 = ntype.clone();
                cr = cr.on_dismiss(move |_, cx| {
                    emit_event(&v2, &id2, &nt2, "ely:action", json!(dismiss_action), cx);
                });
            }
            div()
                .id(eid.clone())
                .w_full()
                .flex()
                .flex_col()
                .border_1()
                .border_color(cx.theme().colors.border)
                .rounded(cx.theme().radius(Radius::Lg))
                .pt_4()
                .child(cr)
                .into_any_element()
        }
        "shell/MiniWindow" => {
            let title = non_empty_or(&best_title(node), "Mini Window");
            let mut row = h_stack().flex_wrap().gap_2();
            for (ix, item) in extract_item_objects(node).into_iter().enumerate() {
                let lbl = item
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("Open mini window")
                    .to_owned();
                let act = item
                    .get("action")
                    .and_then(Value::as_str)
                    .unwrap_or("open")
                    .to_owned();
                let v = view.clone();
                let id = nid.clone();
                let nt = ntype.clone();
                row = row.child(
                    Button::new(SharedString::from(format!("{eid}-mw-{ix}")), lbl)
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Sm)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            emit_event(&v, &id, &nt, "ely:action", json!(act), cx);
                        }),
                );
            }
            Card::new()
                .header(CardHeader::new(title).description("Floating mini window launcher"))
                .child(row)
                .into_any_element()
        }
        "shell/OfflineIndicator" => {
            let init_conn = match prop_str(node, "state").as_deref() {
                Some("offline") => Connectivity::Offline,
                Some("reconnecting") => Connectivity::Reconnecting,
                _ => Connectivity::Online,
            };
            let conn_state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "conn"), cx, |_, _| {
                    init_conn
                });
            let cur = *conn_state.read(cx);
            let ind = OfflineIndicator::new(gpui::ElementId::from(eid.clone()), cur);
            if prop_bool(node, "showChoices") {
                let choices = vec![
                    Choice::new("online", "Online"),
                    Choice::new("reconnecting", "Reconnecting"),
                    Choice::new("offline", "Offline"),
                ];
                let sel = match cur {
                    Connectivity::Online => "online",
                    Connectivity::Reconnecting => "reconnecting",
                    Connectivity::Offline => "offline",
                };
                let st = conn_state.clone();
                let v = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                v_stack()
                    .gap_2()
                    .child({
                        let mut seg = SegmentedControl::new(
                            SharedString::from(format!("{eid}-conn-seg")),
                            sel,
                        );
                        for ch in choices {
                            seg = seg.segment(ch.value, ch.label, None);
                        }
                        seg.disabled(disabled).on_change(move |val, _, cx| {
                            if disabled {
                                return;
                            }
                            let next = match val.as_ref() {
                                "offline" => Connectivity::Offline,
                                "reconnecting" => Connectivity::Reconnecting,
                                _ => Connectivity::Online,
                            };
                            st.update(cx, |c, cx| {
                                *c = next;
                                cx.notify();
                            });
                            emit_event(&v, &sk1, &nt1, "change", json!(val.as_ref()), cx);
                        })
                    })
                    .child(ind)
                    .into_any_element()
            } else {
                ind.into_any_element()
            }
        }
        "shell/QuickLauncher" => {
            let title = non_empty_or(&best_title(node), "Quick Launcher");
            let desc = prop_str(node, "sourceNote")
                .unwrap_or_else(|| "Opens a floating quick launcher window.".into());
            let v = view.clone();
            let id = nid.clone();
            let nt = ntype.clone();
            Card::new()
                .header(CardHeader::new(title).description(desc))
                .child(
                    Button::new(
                        SharedString::from(format!("{eid}-ql")),
                        "Open Quick Launcher",
                    )
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .icon(IconName::Search)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        emit_event(&v, &id, &nt, "ely:action", json!("launch"), cx);
                    }),
                )
                .into_any_element()
        }
        "shell/SplashScreen" => {
            let name = non_empty_or(&best_label(node), "App");
            let mut splash = SplashScreen::new(name);
            if let Some(tag) = prop_str(node, "tagline").filter(|s| !s.is_empty()) {
                splash = splash.tagline(tag);
            }
            if let Some(status) = prop_str(node, "status").filter(|s| !s.is_empty()) {
                splash = splash.status(status);
            }
            let prog = prop_f64(node, "progress").map(norm_share);
            splash = splash.progress(prog);
            div()
                .w_full()
                .h(px(240.))
                .rounded(cx.theme().radius(Radius::Lg))
                .border_1()
                .border_color(cx.theme().colors.border)
                .bg(cx.theme().colors.bg)
                .child(splash)
                .into_any_element()
        }
        "shell/Toolbar" => {
            let mut tb = Toolbar::new();
            let groups = parse_json_array(node, "groups");
            if groups.is_empty() {
                let mut grp = ToolbarGroup::new();
                for (ix, item) in extract_item_objects(node).into_iter().enumerate() {
                    let icon = parse_icon(
                        item.get("icon").and_then(Value::as_str),
                        IconName::SquarePen,
                    );
                    let tip = item
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or("Action")
                        .to_owned();
                    let act = item
                        .get("action")
                        .and_then(Value::as_str)
                        .unwrap_or(&tip)
                        .to_owned();
                    let v = view.clone();
                    let id = nid.clone();
                    let nt = ntype.clone();
                    grp = grp.child(
                        IconButton::new(SharedString::from(format!("{eid}-tb-{ix}")), icon)
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Sm)
                            .tooltip(tip)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                emit_event(&v, &id, &nt, "ely:action", json!(act), cx);
                            }),
                    );
                }
                tb = tb.child(grp);
            } else {
                for (gix, g) in groups.into_iter().enumerate() {
                    if gix > 0 {
                        tb = tb.child(ToolbarSeparator);
                    }
                    let mut grp = ToolbarGroup::new();
                    if let Some(arr) = g.as_array() {
                        for (ix, item) in arr.iter().enumerate() {
                            let icon = parse_icon(
                                item.get("icon").and_then(Value::as_str),
                                IconName::SquarePen,
                            );
                            let tip = item
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or("Action")
                                .to_owned();
                            let act = item
                                .get("action")
                                .and_then(Value::as_str)
                                .unwrap_or(&tip)
                                .to_owned();
                            let v = view.clone();
                            let id = nid.clone();
                            let nt = ntype.clone();
                            grp = grp.child(
                                IconButton::new(
                                    SharedString::from(format!("{eid}-tg-{gix}-{ix}")),
                                    icon,
                                )
                                .variant(ButtonVariant::Ghost)
                                .size(ControlSize::Sm)
                                .tooltip(tip)
                                .disabled(disabled)
                                .on_click(move |_, _, cx| {
                                    emit_event(&v, &id, &nt, "ely:action", json!(act), cx);
                                }),
                            );
                        }
                    }
                    tb = tb.child(grp);
                }
            }
            tb.into_any_element()
        }
        "shell/TrayIcon" => {
            let last_state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "tray"), cx, |_, _| {
                    prop_str(node, "lastPick").unwrap_or_else(|| "nothing yet".into())
                });
            let mut list = v_stack().gap_1();
            for (ix, item) in extract_item_objects(node).into_iter().enumerate() {
                if item.get("separator").and_then(Value::as_bool) == Some(true) {
                    continue;
                }
                let lbl = item
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("Action")
                    .to_owned();
                let val = item
                    .get("value")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| ix.to_string());
                let st = last_state.clone();
                let v = view.clone();
                let id = nid.clone();
                let nt = ntype.clone();
                let lbl_copy = lbl.clone();
                list = list.child(
                    Button::new(SharedString::from(format!("{eid}-tray-{ix}")), lbl)
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            st.update(cx, |s, cx| {
                                *s = lbl_copy.clone();
                                cx.notify();
                            });
                            emit_event(&v, &id, &nt, "ely:action", json!(val), cx);
                        }),
                );
            }
            Card::new()
                .header(
                    CardHeader::new(non_empty_or(&best_title(node), "Tray menu"))
                        .description(format!("Last pick: {}", last_state.read(cx))),
                )
                .child(list)
                .into_any_element()
        }
        "shell/UpdateBanner" => {
            let parse_state = |obj: Option<&serde_json::Map<String, Value>>| -> UpdateState {
                let s = obj
                    .and_then(|m| m.get("state"))
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "state"))
                    .unwrap_or_else(|| "available".into());
                match s.as_str() {
                    "downloading" => {
                        let p = obj
                            .and_then(|m| m.get("progress"))
                            .and_then(value_to_f64)
                            .or_else(|| prop_f64(node, "progress"))
                            .unwrap_or(50.0);
                        UpdateState::Downloading(norm_share(p))
                    }
                    "ready" => UpdateState::Ready,
                    _ => UpdateState::Available,
                }
            };
            let banners = parse_json_array(node, "banners");
            if banners.is_empty() {
                let ver = prop_str(node, "version").unwrap_or_else(|| "0.2.0".into());
                let mut ub =
                    UpdateBanner::new(gpui::ElementId::from(eid.clone()), ver, parse_state(None));
                if !disabled {
                    let v1 = view.clone();
                    let id1 = nid.clone();
                    let nt1 = ntype.clone();
                    ub = ub.on_download(move |_, cx| {
                        emit_event(&v1, &id1, &nt1, "ely:action", json!("download"), cx);
                    });
                    let v2 = view.clone();
                    let id2 = nid.clone();
                    let nt2 = ntype.clone();
                    ub = ub.on_restart(move |_, cx| {
                        emit_event(&v2, &id2, &nt2, "ely:action", json!("restart"), cx);
                    });
                    let v3 = view.clone();
                    let id3 = nid.clone();
                    let nt3 = ntype.clone();
                    ub = ub.on_later(move |_, cx| {
                        emit_event(&v3, &id3, &nt3, "ely:action", json!("later"), cx);
                    });
                }
                ub.into_any_element()
            } else {
                let mut col = v_stack().gap_2();
                for (ix, b) in banners.iter().enumerate() {
                    let ver = b
                        .get("version")
                        .and_then(Value::as_str)
                        .unwrap_or("0.2.0")
                        .to_owned();
                    let mut ub = UpdateBanner::new(
                        SharedString::from(format!("{eid}-ub-{ix}")),
                        ver,
                        parse_state(b.as_object()),
                    );
                    if !disabled {
                        let v1 = view.clone();
                        let id1 = nid.clone();
                        let nt1 = ntype.clone();
                        ub = ub.on_download(move |_, cx| {
                            emit_event(&v1, &id1, &nt1, "ely:action", json!("download"), cx);
                        });
                        let v2 = view.clone();
                        let id2 = nid.clone();
                        let nt2 = ntype.clone();
                        ub = ub.on_restart(move |_, cx| {
                            emit_event(&v2, &id2, &nt2, "ely:action", json!("restart"), cx);
                        });
                        let v3 = view.clone();
                        let id3 = nid.clone();
                        let nt3 = ntype.clone();
                        ub = ub.on_later(move |_, cx| {
                            emit_event(&v3, &id3, &nt3, "ely:action", json!("later"), cx);
                        });
                    }
                    col = col.child(ub);
                }
                col.into_any_element()
            }
        }
        "shell/UpdateDialog" => {
            let name = non_empty_or(&best_label(node), "App");
            let cur = prop_str(node, "currentVersion").unwrap_or_else(|| "0.1.0".into());
            let ver = prop_str(node, "version").unwrap_or_else(|| "0.2.0".into());
            let st = match prop_str(node, "state").as_deref() {
                Some("downloading") => {
                    UpdateState::Downloading(norm_share(prop_f64(node, "progress").unwrap_or(50.0)))
                }
                Some("ready") => UpdateState::Ready,
                _ => UpdateState::Available,
            };
            let mut ud = UpdateDialog::new(name, cur, ver, st);
            for item in extract_item_objects(node) {
                if let Some(line) = item.get("label").and_then(Value::as_str) {
                    ud = ud.note(line.to_owned());
                }
            }
            if !disabled {
                let v1 = view.clone();
                let id1 = nid.clone();
                let nt1 = ntype.clone();
                ud = ud.on_download(move |_, cx| {
                    emit_event(&v1, &id1, &nt1, "ely:action", json!("download"), cx);
                });
                let v2 = view.clone();
                let id2 = nid.clone();
                let nt2 = ntype.clone();
                ud = ud.on_restart(move |_, cx| {
                    emit_event(&v2, &id2, &nt2, "ely:action", json!("restart"), cx);
                });
                let v3 = view.clone();
                let id3 = nid.clone();
                let nt3 = ntype.clone();
                ud = ud.on_later(move |_, cx| {
                    emit_event(&v3, &id3, &nt3, "ely:action", json!("later"), cx);
                });
            }
            div()
                .id(eid.clone())
                .w_full()
                .h(px(300.))
                .flex()
                .flex_col()
                .rounded(cx.theme().radius(Radius::Lg))
                .border_1()
                .border_color(cx.theme().colors.border)
                .pt_4()
                .child(ud)
                .into_any_element()
        }
        "shell/WindowControls" => {
            let disabled = prop_disabled(node);
            let can_minimize = node
                .props
                .get("canMinimize")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let can_maximize = node
                .props
                .get("canMaximize")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let platform = match prop_str(node, "platform").as_deref() {
                Some("windows") => Platform::Windows,
                Some("linux") => Platform::Linux,
                _ => Platform::Mac,
            };
            let v = view.clone();
            let id = nid.clone();
            let nt = ntype.clone();
            WindowControls::new(eid.clone())
                .platform(platform)
                .disabled(disabled)
                .can_minimize(can_minimize)
                .can_maximize(can_maximize)
                .on_close(move |_, cx| {
                    emit_event(&v, &id, &nt, "ely:action", json!("close"), cx);
                })
                .into_any_element()
        }
        "shell/WindowSwitcher" => {
            let open_state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "open"), cx, |_, _| {
                    false
                });
            let is_open = *open_state.read(cx);
            let st_open = open_state.clone();
            let action_label =
                prop_str(node, "actionLabel").unwrap_or_else(|| "Switch windows".into());
            let mut host = v_stack().gap_2().child(
                Button::new(SharedString::from(format!("{eid}-open")), action_label)
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("window-switcher-open-{id}")
                    })
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        st_open.update(cx, |o, cx| {
                            *o = true;
                            cx.notify();
                        });
                    }),
            );
            if is_open {
                let st_close = open_state.clone();
                let v = view.clone();
                let id = nid.clone();
                let nt = ntype.clone();
                let declared_items =
                    node.props
                        .get("items")
                        .and_then(Value::as_array)
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(|item| {
                                    let value = item.get("value").and_then(Value::as_str)?;
                                    let label =
                                        item.get("label").and_then(Value::as_str).unwrap_or(value);
                                    let mut choice = WindowSwitcherItem::new(value, label);
                                    if let Some(content) =
                                        item.get("content").and_then(Value::as_str)
                                    {
                                        choice = choice.description(content);
                                    }
                                    if let Some(action) = item.get("action").and_then(Value::as_str)
                                    {
                                        choice = choice.action(action);
                                    }
                                    Some(choice)
                                })
                                .collect::<Vec<_>>()
                        });
                let select_view = view.clone();
                let select_id = nid.clone();
                let select_type = ntype.clone();
                let mut switcher =
                    WindowSwitcher::new(gpui::ElementId::from(eid.clone()), move |_, cx| {
                        st_close.update(cx, |o, cx| {
                            *o = false;
                            cx.notify();
                        });
                        emit_event(&v, &id, &nt, "ely:action", json!("close"), cx);
                    })
                    .hide_header(prop_bool(node, "hideHeader"))
                    .rtl(prop_bool(node, "rtl"));
                if let Some(title) = prop_str(node, "title").or_else(|| prop_str(node, "label")) {
                    switcher = switcher.title(title);
                }
                if let Some(description) = prop_str(node, "description") {
                    switcher = switcher.description(description);
                }
                if let Some(items) = declared_items {
                    switcher = switcher.items(items).on_select(move |item, _, cx| {
                        emit_event(
                            &select_view,
                            &select_id,
                            &select_type,
                            "ely:action",
                            json!(item.value.as_ref()),
                            cx,
                        );
                    });
                }
                host = host.child(switcher);
            }
            host.into_any_element()
        }
        "shell/ZoomControl" => {
            let init_pct = (prop_f64(node, "percent")
                .unwrap_or(100.0)
                .clamp(50.0, 200.0)) as u32;
            let pct_state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "zoom"), cx, |_, _| {
                    init_pct
                });
            let pct = view_state
                .value(state_key)
                .and_then(value_to_f64)
                .map(|v| v.clamp(50.0, 200.0) as u32)
                .unwrap_or(*pct_state.read(cx));
            let st = pct_state.clone();
            let v = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            ZoomControl::new(eid.clone())
                .owned(pct, move |step, _, cx| {
                    let next = st.update(cx, |cur, cx| {
                        *cur = match step {
                            ZoomStep::Out => (*cur).saturating_sub(10).max(50),
                            ZoomStep::In => (*cur + 10).min(200),
                            ZoomStep::Reset => 100,
                        };
                        cx.notify();
                        *cur
                    });
                    emit_event(&v, &sk1, &nt1, "change", json!(next), cx);
                })
                .disabled(disabled)
                .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
