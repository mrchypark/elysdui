use super::*;

impl CatalogueView {
    pub(super) fn render_collections(
        &self,
        kind: &str,
        node: &ScreenNode,
        eid: &SharedString,
        state_key: &str,
        prefix: &str,
        window: &mut Window,
        cx: &mut App,
        view: &gpui::WeakEntity<Self>,
    ) -> Option<AnyElement> {
        if !matches!(
            kind,
            "data/Gauge"
                | "data/UsageBar"
                | "basic/stat-card"
                | "basic/kpi-card"
                | "data/Statistic"
                | "data/Carousel"
                | "charts/LineChart"
                | "charts/AreaChart"
                | "charts/BarChart"
                | "charts/ScatterChart"
                | "charts/PieChart"
                | "basic/nav-tree"
                | "basic/sidebar-tree"
                | "lists/Tree"
                | "lists/CheckboxTree"
                | "lists/FileTree"
                | "files/FileTree"
                | "files/FolderTree"
                | "project/KanbanBoard"
                | "layout/SplitPane"
                | "layout/MasterDetail"
                | "basic/app-shell"
                | "layout/AppShell"
                | "basic/app-toolbar"
                | "basic/app-sidebar"
                | "basic/app-inspector"
                | "basic/sidebar-context-header"
                | "basic/detail-subbar"
                | "basic/workbench"
                | "basic/studio-layout"
                | "basic/graph"
                | "basic/node-graph"
                | "basic/page-container"
                | "basic/page-header"
                | "basic/filter-bar"
                | "basic/form-grid"
                | "basic/alert-dialog"
                | "basic/banner"
                | "basic/button-group"
                | "basic/input-group"
                | "basic/segmented-control"
                | "basic/selectable-card"
                | "basic/selectable-card-group"
                | "basic/skeleton"
                | "basic/spinner"
                | "basic/avatar-group"
                | "basic/status-dot"
        ) {
            return None;
        }
        let eid = eid.clone();
        let state_key = state_key.to_owned();

        let el: AnyElement = match kind {
            "data/Gauge" => {
                let gauges = node
                    .props
                    .get("gauges")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                if !gauges.is_empty() {
                    let mut row = h_stack().flex_wrap().gap_3();
                    for (idx, g) in gauges.iter().enumerate() {
                        let lbl = g.get("label").and_then(Value::as_str).unwrap_or("Gauge");
                        let val = g
                            .get("percent")
                            .or_else(|| g.get("value"))
                            .and_then(value_to_f64)
                            .unwrap_or(0.0)
                            .clamp(0.0, 100.0);
                        row = row.child(Gauge::new(
                            SharedString::from(format!("{eid}-g-{idx}")),
                            lbl.to_owned(),
                            val,
                            0.0,
                            100.0,
                        ));
                    }
                    row.into_any_element()
                } else {
                    let min = prop_f64(node, "min").unwrap_or(0.0);
                    let raw_max = prop_f64(node, "max").unwrap_or(100.0);
                    let max = if raw_max > min { raw_max } else { min + 100.0 };
                    let val = prop_f64(node, "value").unwrap_or(min).clamp(min, max);
                    Gauge::new(eid, non_empty_or(&best_label(node), "Gauge"), val, min, max)
                        .into_any_element()
                }
            }
            "data/UsageBar" => {
                let parts = node
                    .props
                    .get("usageParts")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let sum: f64 = parts
                    .iter()
                    .filter_map(|p| p.get("value").and_then(value_to_f64))
                    .map(|v| v.max(0.0))
                    .sum();
                let total = prop_f64(node, "max").unwrap_or(sum).max(sum).max(1.0);
                let mut bar = UsageBar::new(total);
                if parts.is_empty() {
                    bar = bar.part(non_empty_or(&best_label(node), "Used"), total * 0.5);
                } else {
                    for p in &parts {
                        let lbl = p.get("label").and_then(Value::as_str).unwrap_or("Part");
                        let val = p
                            .get("value")
                            .and_then(value_to_f64)
                            .unwrap_or(0.0)
                            .max(0.0);
                        bar = bar.part(lbl.to_owned(), val);
                    }
                }
                bar.into_any_element()
            }
            "basic/stat-card" | "basic/kpi-card" | "data/Statistic" => {
                let stats = node
                    .props
                    .get("statistics")
                    .or_else(|| node.props.get("metrics"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                if stats.is_empty() {
                    let lbl = non_empty_or(&best_label(node), "Metric");
                    if let Some(val) = prop_f64(node, "value") {
                        let mut kpi = KpiCard::new(Statistic::new(eid, lbl, val));
                        if let Some(cap) = prop_str(node, "delta")
                            .or_else(|| prop_str(node, "description"))
                            .or_else(|| prop_str(node, "caption"))
                        {
                            kpi = kpi.caption(cap);
                        }
                        kpi.into_any_element()
                    } else {
                        let val_str = prop_str(node, "value").unwrap_or_else(|| "0".into());
                        let mut card =
                            Card::new().header(CardHeader::new(lbl).description(val_str));
                        if let Some(delta) =
                            prop_str(node, "delta").or_else(|| prop_str(node, "description"))
                        {
                            card = card.child(Caption::new(delta));
                        }
                        card.into_any_element()
                    }
                } else {
                    let mut row = h_stack().flex_wrap().gap_3();
                    for (idx, s) in stats.iter().enumerate() {
                        let lbl = s.get("label").and_then(Value::as_str).unwrap_or("Metric");
                        let val = s.get("value").and_then(value_to_f64).unwrap_or(0.0);
                        let mut kpi = KpiCard::new(Statistic::new(
                            SharedString::from(format!("{eid}-st-{idx}")),
                            lbl.to_owned(),
                            val,
                        ));
                        if let Some(cap) = s.get("caption").and_then(Value::as_str) {
                            kpi = kpi.caption(cap.to_owned());
                        }
                        row = row.child(kpi);
                    }
                    row.into_any_element()
                }
            }
            "data/Carousel" => {
                let mut items = extract_item_objects(node);
                if let Some(selected) = items.iter().position(|item| {
                    item.get("selected")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                }) {
                    items.rotate_left(selected);
                }
                let mut carousel = Carousel::new(eid).w_full().h(rems(15.));
                if items.is_empty() {
                    carousel = carousel.child(Card::new().header(CardHeader::new("Slide 1")));
                } else {
                    for (index, item) in items.iter().enumerate() {
                        let lbl = item
                            .get("label")
                            .or_else(|| item.get("title"))
                            .and_then(Value::as_str)
                            .unwrap_or("Slide");
                        let alt = item
                            .get("imageAlt")
                            .or_else(|| item.get("text"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let image = item.get("imageURL").and_then(Value::as_str).unwrap_or("");
                        carousel = carousel.child(
                            div()
                                .debug_selector({
                                    let selector =
                                        format!("cat-carousel-{}-slide-{index}", node.id);
                                    move || selector.clone()
                                })
                                .relative()
                                .size_full()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .debug_selector(|| {
                                            format!("cat-carousel-{}-image-{index}", node.id)
                                        })
                                        .flex_1()
                                        .min_h_0()
                                        .w_full()
                                        .child(img(image.to_owned()).size_full()),
                                )
                                .child(
                                    div()
                                        .debug_selector(|| {
                                            format!("cat-carousel-{}-caption-{index}", node.id)
                                        })
                                        .flex_none()
                                        .w_full()
                                        .min_w_0()
                                        .p_2()
                                        .bg(cx.theme().colors.surface)
                                        .child(Label::new(if alt.is_empty() {
                                            lbl.to_owned()
                                        } else {
                                            format!("{lbl}: {alt}")
                                        })),
                                ),
                        );
                    }
                }
                carousel.into_any_element()
            }
            "charts/LineChart"
            | "charts/AreaChart"
            | "charts/BarChart"
            | "charts/ScatterChart"
            | "charts/PieChart" => render_ely_chart(kind, node, &eid, cx),
            "basic/nav-tree" | "basic/sidebar-tree" => {
                let groups = node
                    .props
                    .get("groups")
                    .or_else(|| node.props.get("Groups"))
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let items = node
                    .props
                    .get("items")
                    .or_else(|| node.props.get("Items"))
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let has_tree_children = groups.is_empty()
                    && items.iter().any(|item| {
                        item.get("children")
                            .and_then(Value::as_array)
                            .is_some_and(|children| !children.is_empty())
                    });
                if has_tree_children {
                    let nodes = parse_tree_nodes(items);
                    let mut tree = Tree::new(eid, nodes);
                    let v_sel = view.clone();
                    let sk_sel = state_key.clone();
                    let ntype_sel = node.node_type.clone();
                    if let Some(sel) = self.values.get(&state_key).and_then(Value::as_str) {
                        tree = tree.selected([sel.to_owned()]);
                    }
                    tree = tree.on_select(move |keys, _, cx| {
                        let next = keys
                            .first()
                            .map(|s| json!(s.to_string()))
                            .unwrap_or(Value::Null);
                        let _ = v_sel.update(cx, |this, cx| {
                            this.trigger_event(&sk_sel, &ntype_sel, "change", next, cx);
                        });
                    });
                    tree.into_any_element()
                } else {
                    self.render_nav_tree(node, &eid, &state_key, groups, items, window, cx, view)
                }
            }
            "lists/Tree" | "lists/CheckboxTree" | "lists/FileTree" | "files/FileTree"
            | "files/FolderTree" => {
                let nodes = parse_tree_nodes(
                    node.props
                        .get("items")
                        .and_then(Value::as_array)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                );
                let is_check = node.node_type == "lists/CheckboxTree";
                let mut tree = Tree::new(eid, nodes);
                if is_check {
                    let v_chk = view.clone();
                    let sk_chk = state_key.clone();
                    let ntype_chk = node.node_type.clone();
                    let checked: Vec<String> = match self.values.get(&state_key) {
                        Some(Value::Array(arr)) => arr
                            .iter()
                            .filter_map(Value::as_str)
                            .map(ToOwned::to_owned)
                            .collect(),
                        _ => Vec::new(),
                    };
                    tree = tree.checked(checked).on_check(move |keys, _, cx| {
                        let vals: Vec<Value> = keys.iter().map(|s| json!(s.to_string())).collect();
                        let _ = v_chk.update(cx, |this, cx| {
                            this.trigger_event(
                                &sk_chk,
                                &ntype_chk,
                                "change",
                                Value::Array(vals),
                                cx,
                            );
                        });
                    });
                } else {
                    let v_sel = view.clone();
                    let sk_sel = state_key.clone();
                    let ntype_sel = node.node_type.clone();
                    if let Some(sel) = self.values.get(&state_key).and_then(Value::as_str) {
                        tree = tree.selected([sel.to_owned()]);
                    }
                    tree = tree.on_select(move |keys, _, cx| {
                        let next = keys
                            .first()
                            .map(|s| json!(s.to_string()))
                            .unwrap_or(Value::Null);
                        let _ = v_sel.update(cx, |this, cx| {
                            this.trigger_event(&sk_sel, &ntype_sel, "change", next, cx);
                        });
                    });
                }
                tree.into_any_element()
            }
            "project/KanbanBoard" => {
                let lanes = node
                    .props
                    .get("lanes")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let mut board = KanbanBoard::new(eid);
                for (l_idx, lane) in lanes.iter().enumerate() {
                    let l_title = lane
                        .get("title")
                        .or_else(|| lane.get("label"))
                        .and_then(Value::as_str)
                        .unwrap_or("Lane");
                    let mut col = KanbanColumn::new(format!("lane-{l_idx}"), l_title.to_owned());
                    for (c_idx, c) in lane
                        .get("cards")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .enumerate()
                    {
                        let c_key = c
                            .get("value")
                            .or_else(|| c.get("id"))
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .unwrap_or_else(|| format!("card-{l_idx}-{c_idx}"));
                        let c_title = c
                            .get("title")
                            .or_else(|| c.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or("Card");
                        col = col.card(KanbanCard::new(c_key, Label::new(c_title.to_owned())));
                    }
                    board = board.column(col);
                }
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                board
                    .on_open(move |key, _, cx| {
                        let val = key.to_string();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "ely:action", json!(val), cx);
                        });
                    })
                    .into_any_element()
            }
            "layout/SplitPane" => {
                let before = prop_str(node, "before").unwrap_or_else(|| "Before".into());
                let after = prop_str(node, "after").unwrap_or_else(|| "After".into());
                SplitPane::new(eid, Axis::Horizontal, px(120.))
                    .pane(Card::new().header(CardHeader::new(before)))
                    .pane(Card::new().header(CardHeader::new(after)))
                    .into_any_element()
            }
            "layout/MasterDetail" => {
                let choices = extract_choices(node);
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| choices.first().map(|c| c.value.to_string()))
                    .unwrap_or_else(|| "Detail".into());
                let mut master = v_stack().gap_1();
                for (idx, ch) in choices.into_iter().enumerate() {
                    let is_active = selected == ch.value.as_ref();
                    let v = view.clone();
                    let sk = state_key.clone();
                    let ntype = node.node_type.clone();
                    let val = ch.value.to_string();
                    master = master.child(
                        Button::new(SharedString::from(format!("{eid}-md-{idx}")), ch.label)
                            .size(ControlSize::Sm)
                            .variant(if is_active {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                                });
                            }),
                    );
                }
                let detail = Card::new().header(
                    CardHeader::new(selected)
                        .description(prop_str(node, "caption").unwrap_or_default()),
                );
                MasterDetail::new(eid, master, detail, px(640.))
                    .available_width(window.viewport_size().width)
                    .into_any_element()
            }
            "basic/app-shell" | "layout/AppShell" => {
                let title = non_empty_or(&best_title(node), "Workspace");
                let compact = window.viewport_size().width < window.rem_size() * 48.;
                let sidebar_open_key = format!("{state_key}:sidebar-open");
                let sidebar_open = self
                    .values
                    .get(&sidebar_open_key)
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let sidebar_items = node
                    .props
                    .get("sidebarItems")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let inspector = prop_str(node, "inspector").filter(|value| !value.is_empty());
                let mut sb_col = v_stack().gap_1().p_2();
                for (idx, item) in sidebar_items.iter().enumerate() {
                    let lbl = item.get("label").and_then(Value::as_str).unwrap_or("Nav");
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let val = lbl.to_owned();
                    let action = item
                        .get("href")
                        .and_then(Value::as_str)
                        .unwrap_or(lbl)
                        .to_owned();
                    let close_key = sidebar_open_key.clone();
                    sb_col = sb_col.child(
                        Button::new(
                            SharedString::from(format!("{eid}-sb-{idx}")),
                            lbl.to_owned(),
                        )
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .debug_selector({
                            let selector = format!("catalogue-app-shell-nav-{eid}-{idx}");
                            move || selector.clone()
                        })
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&nid, &ntype, "change", json!(val), cx);
                                this.trigger_event(&nid, &ntype, "ely:action", json!(action), cx);
                                if compact {
                                    this.values.insert(close_key.clone(), Value::Bool(false));
                                    cx.notify();
                                }
                            });
                        }),
                    );
                }
                let body = best_body(node).unwrap_or_default();
                let mut main = v_stack()
                    .gap_2()
                    .child(Card::new().header(CardHeader::new(title).description(body)));
                if let Some(inspector) = inspector {
                    main = main.child(
                        div()
                            .debug_selector({
                                let selector = format!("catalogue-app-shell-inspector-{eid}");
                                move || selector.clone()
                            })
                            .child(
                                Card::new()
                                    .header(CardHeader::new("Inspector").description(inspector)),
                            ),
                    );
                }
                if compact {
                    let v = view.clone();
                    let toggle_key = sidebar_open_key.clone();
                    let menu = Button::new(SharedString::from(format!("{eid}-menu")), "Menu")
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Secondary)
                        .debug_selector({
                            let selector = format!("catalogue-app-shell-menu-{eid}");
                            move || selector.clone()
                        })
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                let open = this
                                    .values
                                    .get(&toggle_key)
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false);
                                this.values.insert(toggle_key.clone(), Value::Bool(!open));
                                cx.notify();
                            });
                        });
                    let content = div()
                        .debug_selector({
                            let selector = format!("catalogue-app-shell-{eid}");
                            move || selector.clone()
                        })
                        .relative()
                        .size_full()
                        .min_w_0()
                        .child(
                            div()
                                .debug_selector({
                                    let selector = format!("catalogue-app-shell-main-{eid}");
                                    move || selector.clone()
                                })
                                .size_full()
                                .min_w_0()
                                .pt_10()
                                .child(main),
                        )
                        .child(div().absolute().top_2().left_2().child(menu));
                    let content = if sidebar_open {
                        content.child(
                            div()
                                .id(SharedString::from(format!("{eid}-sidebar-overlay")))
                                .debug_selector({
                                    let selector = format!("catalogue-app-shell-overlay-{eid}");
                                    move || selector.clone()
                                })
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left_0()
                                .w(gpui::relative(0.86))
                                .max_w(window.rem_size() * 20.)
                                .overflow_y_scroll()
                                .bg(cx.theme().colors.surface)
                                .border_r_1()
                                .border_color(cx.theme().colors.border)
                                .child(sb_col),
                        )
                    } else {
                        content
                    };
                    AppShell::new().child(content).into_any_element()
                } else {
                    let sidebar = Sidebar::new(SharedString::from(format!("{eid}-sidebar")), false)
                        .child(sb_col);
                    AppShell::new()
                        .sidebar(sidebar)
                        .child(main)
                        .into_any_element()
                }
            }
            "basic/app-toolbar" => {
                let title = non_empty_or(&best_title(node), "");
                let mut row = h_stack().gap_2().w_full();
                if !title.is_empty() {
                    row = row.child(Label::new(title));
                }
                for child in &node.children {
                    row = row.child(self.render_node(child, &eid, window, cx, view));
                }
                row.into_any_element()
            }
            "basic/app-sidebar" => {
                let mut col = v_stack().gap_2().p_2();
                for child in &node.children {
                    col = col.child(self.render_node(child, &eid, window, cx, view));
                }
                Sidebar::new(eid, false).child(col).into_any_element()
            }
            "basic/app-inspector" => {
                let title = non_empty_or(&best_title(node), "Inspector");
                let mut card = Card::new().header(CardHeader::new(title));
                for child in &node.children {
                    card = card.child(self.render_node(child, &eid, window, cx, view));
                }
                card.into_any_element()
            }
            "basic/sidebar-context-header" => {
                let back_href =
                    prop_str_any(node, &["backHref", "BackHref"]).filter(|s| !s.is_empty());
                let back_label = prop_str_any(node, &["backLabel", "BackLabel"])
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "←".into());
                let switcher_text =
                    prop_str_any(node, &["switcher", "Switcher"]).filter(|s| !s.is_empty());
                let title = prop_str_any(node, &["title", "Title"])
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| best_title(node));

                let mut leading = h_stack().flex_1().min_w_0().items_center().gap_1();
                if let Some(href) = back_href {
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let selector = format!("cat-sidebar-context-header-back-{}", node.id);
                    leading = leading.child(
                        Button::new(SharedString::from(format!("{eid}-back")), back_label)
                            .debug_selector(move || selector.clone())
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Sm)
                            .on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&nid, &ntype, "ely:action", json!(href), cx);
                                });
                            }),
                    );
                }
                if let Some(items) = node.slots.get("switcher") {
                    for child in items {
                        leading = leading.child(self.render_node(child, &eid, window, cx, view));
                    }
                } else if let Some(switcher) = switcher_text {
                    leading = leading.child(Label::new(switcher));
                } else if !title.is_empty() {
                    leading = leading.child(div().min_w_0().truncate().child(Label::new(title)));
                }

                let mut actions = h_stack().flex_none().items_center().gap_1();
                let mut has_actions = false;
                if let Some(items) = node.slots.get("actions") {
                    for child in items {
                        has_actions = true;
                        actions = actions.child(self.render_node(child, &eid, window, cx, view));
                    }
                } else {
                    let rendered = self.render_nav_header_actions(
                        node,
                        &format!("{eid}-action"),
                        node.props
                            .get("actions")
                            .or_else(|| node.props.get("Actions")),
                        view,
                    );
                    if !rendered.is_empty() {
                        has_actions = true;
                        actions = actions.children(rendered);
                    }
                }
                for child in &node.children {
                    has_actions = true;
                    actions = actions.child(self.render_node(child, &eid, window, cx, view));
                }

                let mut row = h_stack()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-sidebar-context-header-{id}")
                    })
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pb_2()
                    .mb_2()
                    .border_b_1()
                    .border_color(cx.theme().colors.border)
                    .child(leading);
                if has_actions {
                    row = row.child(actions);
                }
                row.into_any_element()
            }
            "basic/detail-subbar" => {
                let back_href =
                    prop_str_any(node, &["backHref", "BackHref"]).filter(|s| !s.is_empty());
                let back_label = prop_str_any(node, &["backLabel", "BackLabel"])
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "←".into());
                let switcher_text =
                    prop_str_any(node, &["switcher", "Switcher"]).filter(|s| !s.is_empty());
                let title = prop_str_any(node, &["title", "Title"])
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| best_title(node));
                let meta_text = prop_str_any(node, &["meta", "Meta"]).filter(|s| !s.is_empty());
                let prev_href =
                    prop_str_any(node, &["prevHref", "PrevHref"]).filter(|s| !s.is_empty());
                let next_href =
                    prop_str_any(node, &["nextHref", "NextHref"]).filter(|s| !s.is_empty());
                let prev_label = prop_str_any(node, &["prevLabel", "PrevLabel"])
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "↑".into());
                let next_label = prop_str_any(node, &["nextLabel", "NextLabel"])
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "↓".into());

                let mut leading = h_stack().flex_1().min_w_0().items_center().gap_2();
                if let Some(href) = back_href {
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let selector = format!("cat-detail-subbar-back-{}", node.id);
                    leading = leading.child(
                        Button::new(SharedString::from(format!("{eid}-back")), back_label)
                            .debug_selector(move || selector.clone())
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Sm)
                            .on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&nid, &ntype, "ely:action", json!(href), cx);
                                });
                            }),
                    );
                }
                if let Some(items) = node.slots.get("switcher") {
                    for child in items {
                        leading = leading.child(self.render_node(child, &eid, window, cx, view));
                    }
                } else if let Some(switcher) = switcher_text {
                    leading = leading.child(Label::new(switcher));
                } else if !title.is_empty() {
                    leading = leading.child(div().min_w_0().truncate().child(Label::new(title)));
                }
                if let Some(items) = node.slots.get("meta") {
                    for child in items {
                        leading = leading.child(self.render_node(child, &eid, window, cx, view));
                    }
                } else if let Some(meta) = meta_text {
                    leading = leading.child(Caption::new(meta));
                }

                let mut trailing = h_stack().flex_none().items_center().gap_2();
                let mut has_trailing = false;
                if prev_href.is_some() || next_href.is_some() {
                    has_trailing = true;
                    let prev_sel = format!("cat-detail-subbar-prev-{}", node.id);
                    let mut prev_btn =
                        Button::new(SharedString::from(format!("{eid}-prev")), prev_label)
                            .debug_selector(move || prev_sel.clone())
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .disabled(prev_href.is_none());
                    if let Some(href) = prev_href {
                        let v = view.clone();
                        let nid = node.id.clone();
                        let ntype = node.node_type.clone();
                        prev_btn = prev_btn.on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&nid, &ntype, "ely:action", json!(href), cx);
                            });
                        });
                    }

                    let next_sel = format!("cat-detail-subbar-next-{}", node.id);
                    let mut next_btn =
                        Button::new(SharedString::from(format!("{eid}-next")), next_label)
                            .debug_selector(move || next_sel.clone())
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .disabled(next_href.is_none());
                    if let Some(href) = next_href {
                        let v = view.clone();
                        let nid = node.id.clone();
                        let ntype = node.node_type.clone();
                        next_btn = next_btn.on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&nid, &ntype, "ely:action", json!(href), cx);
                            });
                        });
                    }

                    trailing = trailing.child(ButtonGroup::new().button(prev_btn).button(next_btn));
                }

                if let Some(items) = node.slots.get("actions") {
                    for child in items {
                        has_trailing = true;
                        trailing = trailing.child(self.render_node(child, &eid, window, cx, view));
                    }
                } else {
                    let rendered = self.render_nav_header_actions(
                        node,
                        &format!("{eid}-action"),
                        node.props
                            .get("actions")
                            .or_else(|| node.props.get("Actions")),
                        view,
                    );
                    if !rendered.is_empty() {
                        has_trailing = true;
                        trailing = trailing.children(rendered);
                    }
                }
                for child in &node.children {
                    has_trailing = true;
                    trailing = trailing.child(self.render_node(child, &eid, window, cx, view));
                }

                let mut row = h_stack()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-detail-subbar-{id}")
                    })
                    .w_full()
                    .min_w_0()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .py_2()
                    .mb_3()
                    .border_b_1()
                    .border_color(cx.theme().colors.border)
                    .child(leading);
                if has_trailing {
                    row = row.child(trailing);
                }
                row.into_any_element()
            }
            "basic/workbench" | "basic/studio-layout" => {
                let mut row = h_stack().gap_4().w_full();
                for slot in ["list", "stage", "inspector"] {
                    if let Some(items) = node.slots.get(slot) {
                        let mut col = v_stack().gap_2();
                        for child in items {
                            col = col.child(self.render_node(child, &eid, window, cx, view));
                        }
                        row = row.child(col);
                    }
                }
                for child in &node.children {
                    row = row.child(self.render_node(child, &eid, window, cx, view));
                }
                row.into_any_element()
            }
            "basic/graph" | "basic/node-graph" => {
                let title = non_empty_or(&best_title(node), "Graph");
                let mut body = v_stack().gap_2();
                if let Some(nodes) = node.props.get("nodes").and_then(Value::as_array) {
                    let mut row = h_stack().gap_2();
                    for (idx, item) in nodes.iter().enumerate() {
                        let lbl = item
                            .get("label")
                            .or_else(|| item.get("id"))
                            .and_then(Value::as_str)
                            .unwrap_or("Node");
                        row = row.child(Tag::new(
                            SharedString::from(format!("{eid}-node-{idx}")),
                            lbl.to_owned(),
                        ));
                    }
                    body = body.child(row);
                }
                if let Some(edges) = node.props.get("edges").and_then(Value::as_array) {
                    for edge in edges {
                        let from = edge
                            .get("from")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .or_else(|| {
                                let x1 = edge.get("x1").and_then(Value::as_f64)?;
                                let y1 = edge.get("y1").and_then(Value::as_f64)?;
                                Some(format!("({x1},{y1})"))
                            })
                            .unwrap_or_else(|| "?".into());
                        let to = edge
                            .get("to")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .or_else(|| {
                                let x2 = edge.get("x2").and_then(Value::as_f64)?;
                                let y2 = edge.get("y2").and_then(Value::as_f64)?;
                                Some(format!("({x2},{y2})"))
                            })
                            .unwrap_or_else(|| "?".into());
                        let lbl = edge.get("label").and_then(Value::as_str).unwrap_or("");
                        let text = if lbl.is_empty() {
                            format!("{from} -> {to}")
                        } else {
                            format!("{from} -[{lbl}]-> {to}")
                        };
                        body = body.child(Caption::new(text));
                    }
                }
                Card::new()
                    .header(CardHeader::new(title))
                    .child(body)
                    .into_any_element()
            }
            "basic/page-container" => {
                let width_prop = prop_str(node, "width")
                    .or_else(|| prop_str(node, "size"))
                    .map(|s| s.to_ascii_lowercase());
                let size = match width_prop.as_deref() {
                    Some("narrow" | "sm") => Some(ContainerSize::Sm),
                    Some("standard" | "md") => Some(ContainerSize::Md),
                    Some("wide" | "lg" | "xl") => Some(ContainerSize::Lg),
                    Some("full") => None,
                    _ => Some(ContainerSize::Md),
                };
                let mut col = v_stack().gap_4().w_full();
                for slot in ["body", "content"] {
                    if let Some(items) = node.slots.get(slot) {
                        for child in items {
                            col = col.child(self.render_node(child, &eid, window, cx, view));
                        }
                    }
                }
                for child in &node.children {
                    col = col.child(self.render_node(child, &eid, window, cx, view));
                }
                let inner = match size {
                    Some(sz) => Container::new(sz).child(col).into_any_element(),
                    None => col.into_any_element(),
                };
                div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-page-container-{id}")
                    })
                    .w_full()
                    .child(inner)
                    .into_any_element()
            }
            "basic/page-header" => {
                let mut header = PageHeader::new(best_title(node));
                if let Some(items) = node.slots.get("badge") {
                    for child in items {
                        header = header.badge(self.render_node(child, &eid, window, cx, view));
                    }
                } else if let Some(badge) = prop_str(node, "badge")
                    && !badge.is_empty()
                {
                    header = header.badge(Badge::new(badge));
                }
                if let Some(items) = node.slots.get("meta") {
                    for child in items {
                        header = header.meta(self.render_node(child, &eid, window, cx, view));
                    }
                } else if let Some(meta) = prop_str(node, "meta")
                    .or_else(|| prop_str(node, "subtitle"))
                    .or_else(|| prop_str(node, "description"))
                    && !meta.is_empty()
                {
                    header = header.meta(meta);
                }
                if let Some(items) = node.slots.get("actions") {
                    for child in items {
                        header = header.action(self.render_node(child, &eid, window, cx, view));
                    }
                }
                if let Some(items) = node.slots.get("tabs") {
                    for child in items {
                        header = header.tabs(self.render_node(child, &eid, window, cx, view));
                    }
                }
                let mut wrap = div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-page-header-{id}")
                    })
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(header);
                for child in &node.children {
                    wrap = wrap.child(self.render_node(child, &eid, window, cx, view));
                }
                wrap.into_any_element()
            }
            "basic/filter-bar" => {
                let mut bar = FilterBar::new();
                if let Some(items) = node.slots.get("body") {
                    for child in items {
                        bar = bar.child(self.render_node(child, &eid, window, cx, view));
                    }
                }
                for child in &node.children {
                    bar = bar.child(self.render_node(child, &eid, window, cx, view));
                }
                if let Some(items) = node.slots.get("actions") {
                    for child in items {
                        bar = bar.action(self.render_node(child, &eid, window, cx, view));
                    }
                }
                div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-filter-bar-{id}")
                    })
                    .w_full()
                    .child(bar)
                    .into_any_element()
            }
            "basic/form-grid" => {
                let columns = node
                    .props
                    .get("columns")
                    .and_then(|v| {
                        v.as_u64()
                            .map(|n| n as usize)
                            .or_else(|| v.as_str().and_then(|s| s.parse::<usize>().ok()))
                    })
                    .unwrap_or(1);
                let mut grid = FormGrid::new().columns(columns);
                if let Some(items) = node.slots.get("body") {
                    for child in items {
                        grid = grid.child(self.render_node(child, &eid, window, cx, view));
                    }
                }
                for child in &node.children {
                    grid = grid.child(self.render_node(child, &eid, window, cx, view));
                }
                if let Some(items) = node.slots.get("actions") {
                    for child in items {
                        grid = grid.action(self.render_node(child, &eid, window, cx, view));
                    }
                }
                div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-form-grid-{id}")
                    })
                    .w_full()
                    .child(grid)
                    .into_any_element()
            }
            "basic/alert-dialog" => {
                let disabled = prop_disabled(node);
                let title = non_empty_or(&best_title(node), "Confirm");
                let body = prop_str(node, "description")
                    .or_else(|| best_body(node))
                    .unwrap_or_default();
                let confirm_label = prop_str(node, "confirmLabel")
                    .or_else(|| prop_str(node, "actionLabel"))
                    .unwrap_or_else(|| "Confirm".into());
                let destructive = !matches!(
                    prop_str(node, "confirmVariant")
                        .map(|s| s.to_ascii_lowercase())
                        .as_deref(),
                    Some("primary" | "default" | "secondary" | "outline" | "ghost")
                );
                let open = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_bool)
                    .or_else(|| node.props.get("open").and_then(Value::as_bool));
                let v_ok = view.clone();
                let v_cancel = view.clone();
                let nid_ok = node.id.clone();
                let nid_cancel = node.id.clone();
                let sk_close = state_key.clone();
                let ntype_ok = node.node_type.clone();
                let ntype_cancel = node.node_type.clone();
                if open == Some(true) {
                    let mut dialog = ConfirmDialog::new(eid, title, body, move |_, cx| {
                        let _ = v_cancel.update(cx, |this, cx| {
                            this.trigger_event(
                                &sk_close,
                                &ntype_cancel,
                                "change",
                                json!(false),
                                cx,
                            );
                        });
                    })
                    .confirm(confirm_label)
                    .on_confirm(move |_, cx| {
                        let _ = v_ok.update(cx, |this, cx| {
                            this.trigger_event(
                                &nid_ok,
                                &ntype_ok,
                                "ely:action",
                                json!("confirm"),
                                cx,
                            );
                        });
                    });
                    if destructive {
                        dialog = dialog.destructive();
                    }
                    dialog.into_any_element()
                } else {
                    let mut card = ConfirmationCard::new(eid.clone(), title)
                        .confirm(confirm_label)
                        .disabled(disabled);
                    if !body.is_empty() {
                        card = card.body(body);
                    }
                    if destructive {
                        card = card.destructive();
                    }
                    let mut wrap = v_stack().gap_2().child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-alert-dialog-{id}")
                            })
                            .child(
                                card.on_confirm(move |_, cx| {
                                    let _ = v_ok.update(cx, |this, cx| {
                                        this.trigger_event(
                                            &nid_ok,
                                            &ntype_ok,
                                            "ely:action",
                                            json!("confirm"),
                                            cx,
                                        );
                                    });
                                })
                                .on_cancel(move |_, cx| {
                                    let _ = v_cancel.update(cx, |this, cx| {
                                        this.trigger_event(
                                            &nid_cancel,
                                            &ntype_cancel,
                                            "ely:action",
                                            json!("cancel"),
                                            cx,
                                        );
                                    });
                                }),
                            ),
                    );
                    for slot in ["body", "actions", "footer"] {
                        if let Some(items) = node.slots.get(slot) {
                            for child in items {
                                wrap = wrap.child(self.render_node(child, &eid, window, cx, view));
                            }
                        }
                    }
                    for child in &node.children {
                        wrap = wrap.child(self.render_node(child, &eid, window, cx, view));
                    }
                    wrap.into_any_element()
                }
            }
            "basic/banner" => {
                let dismissible = prop_bool(node, "dismissible");
                if dismissible && self.values.get(&state_key) == Some(&Value::Bool(false)) {
                    return Some(div().into_any_element());
                }
                let tone = prop_str(node, "variant")
                    .or_else(|| prop_str(node, "tone"))
                    .or_else(|| prop_str(node, "severity"))
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let severity = match tone.as_str() {
                    "error" | "destructive" | "danger" => Severity::Danger,
                    "warning" => Severity::Warning,
                    "success" | "approved" => Severity::Success,
                    _ if prop_bool(node, "urgent") => Severity::Warning,
                    _ => Severity::Info,
                };
                let title = best_title(node);
                let body = prop_str(node, "content")
                    .or_else(|| prop_str(node, "description"))
                    .or_else(|| best_body(node))
                    .unwrap_or_default();
                let message = match (title.is_empty(), body.is_empty()) {
                    (false, false) => format!("{title} — {body}"),
                    (false, true) => title,
                    (true, false) => body,
                    (true, true) => "Banner".into(),
                };
                let mut banner = Banner::new(eid.clone(), severity, message);
                if let Some(action_label) = prop_str(node, "actionLabel")
                    && !action_label.is_empty()
                {
                    let v_act = view.clone();
                    let nid_act = node.id.clone();
                    let ntype_act = node.node_type.clone();
                    let act_val = prop_str(node, "action").unwrap_or_else(|| action_label.clone());
                    banner = banner.action(action_label, move |_, cx| {
                        let _ = v_act.update(cx, |this, cx| {
                            this.trigger_event(
                                &nid_act,
                                &ntype_act,
                                "ely:action",
                                json!(act_val),
                                cx,
                            );
                        });
                    });
                }
                if dismissible {
                    let v_dis = view.clone();
                    let sk_dis = state_key.clone();
                    let ntype_dis = node.node_type.clone();
                    banner = banner.on_dismiss(move |_, cx| {
                        let _ = v_dis.update(cx, |this, cx| {
                            this.trigger_event(&sk_dis, &ntype_dis, "change", json!(false), cx);
                        });
                    });
                }
                let mut wrap = v_stack().w_full().gap_2().child(
                    div()
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-banner-{id}")
                        })
                        .w_full()
                        .child(banner),
                );
                for slot in ["body", "actions"] {
                    if let Some(items) = node.slots.get(slot) {
                        let mut row = h_stack().flex_wrap().gap_2();
                        for child in items {
                            row = row.child(self.render_node(child, &eid, window, cx, view));
                        }
                        wrap = wrap.child(row);
                    }
                }
                for child in &node.children {
                    wrap = wrap.child(self.render_node(child, &eid, window, cx, view));
                }
                wrap.into_any_element()
            }
            "basic/button-group" => {
                let disabled = prop_disabled(node);
                let vertical = prop_str(node, "orientation")
                    .is_some_and(|o| o.eq_ignore_ascii_case("vertical"));
                let child_nodes: Vec<&ScreenNode> = node
                    .slots
                    .get("body")
                    .into_iter()
                    .flatten()
                    .chain(node.children.iter())
                    .collect();
                let all_button_children = !child_nodes.is_empty()
                    && child_nodes.iter().all(|c| {
                        matches!(
                            c.node_type.as_str(),
                            "button" | "basic/button" | "buttons/Button"
                        )
                    });
                let has_choices = node
                    .props
                    .get("items")
                    .or_else(|| node.props.get("options"))
                    .and_then(Value::as_array)
                    .is_some_and(|arr| !arr.is_empty());
                let inner: AnyElement = if has_choices && !vertical {
                    let choices = extract_choices(node);
                    choices
                        .into_iter()
                        .enumerate()
                        .fold(ButtonGroup::new(), |group, (idx, ch)| {
                            let v = view.clone();
                            let nid = node.id.clone();
                            let ntype = node.node_type.clone();
                            let val = ch.value.to_string();
                            group.button(
                                Button::new(
                                    SharedString::from(format!("{eid}-bg-{idx}")),
                                    ch.label,
                                )
                                .variant(ButtonVariant::Secondary)
                                .disabled(disabled || ch.disabled)
                                .on_click(move |_, _, cx| {
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(&nid, &ntype, "click", json!(val), cx);
                                    });
                                }),
                            )
                        })
                        .into_any_element()
                } else if all_button_children && !vertical {
                    child_nodes
                        .into_iter()
                        .enumerate()
                        .fold(ButtonGroup::new(), |group, (idx, child)| {
                            let v = view.clone();
                            let cid = child.id.clone();
                            let ctype = child.node_type.clone();
                            let lbl = non_empty_or(&best_label(child), "Button");
                            let val = prop_str(child, "value").unwrap_or_else(|| lbl.clone());
                            let c_disabled = disabled || prop_disabled(child);
                            let variant = match prop_str(child, "variant")
                                .map(|s| s.to_ascii_lowercase())
                                .as_deref()
                            {
                                Some("primary" | "default") => ButtonVariant::Primary,
                                Some("outline") => ButtonVariant::Outline,
                                Some("ghost") => ButtonVariant::Ghost,
                                Some("destructive" | "danger") => ButtonVariant::Danger,
                                _ => ButtonVariant::Secondary,
                            };
                            group.button(
                                Button::new(SharedString::from(format!("{eid}-bg-{idx}")), lbl)
                                    .variant(variant)
                                    .disabled(c_disabled)
                                    .on_click(move |_, _, cx| {
                                        let _ = v.update(cx, |this, cx| {
                                            this.trigger_event(
                                                &cid,
                                                &ctype,
                                                "click",
                                                json!(val),
                                                cx,
                                            );
                                        });
                                    }),
                            )
                        })
                        .into_any_element()
                } else if vertical {
                    let mut col = v_stack().gap_1();
                    for child in child_nodes {
                        col = col.child(self.render_node(child, &eid, window, cx, view));
                    }
                    col.into_any_element()
                } else {
                    let mut row = h_stack().flex_wrap().gap_1();
                    for child in child_nodes {
                        row = row.child(self.render_node(child, &eid, window, cx, view));
                    }
                    row.into_any_element()
                };
                div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-button-group-{id}")
                    })
                    .child(inner)
                    .into_any_element()
            }
            "basic/input-group" => {
                let disabled = prop_disabled(node);
                let body_children: Vec<&ScreenNode> = node
                    .slots
                    .get("body")
                    .into_iter()
                    .flatten()
                    .chain(node.children.iter())
                    .collect();
                let single_input = if body_children.is_empty() {
                    Some(node)
                } else if body_children.len() == 1
                    && matches!(
                        body_children[0].node_type.as_str(),
                        "input" | "basic/input" | "forms/Input"
                    )
                {
                    Some(body_children[0])
                } else {
                    None
                };
                let inner: AnyElement = if let Some(input_node) = single_input {
                    let init = prop_str(input_node, "value").unwrap_or_default();
                    let ph = prop_str(input_node, "placeholder").unwrap_or_default();
                    let input_disabled = disabled || prop_disabled(input_node);
                    let input_sk = if input_node.id == node.id {
                        state_key.clone()
                    } else {
                        input_node.id.clone()
                    };
                    let input_ntype = input_node.node_type.clone();
                    let owner = view.clone();
                    let entity = window.use_keyed_state(
                        SharedString::from(format!("{eid}-input-group-field")),
                        cx,
                        |window, cx| {
                            let ti = cx.new(|cx| {
                                let mut ti = TextInput::new(window, cx).placeholder(ph.clone());
                                if !init.is_empty() {
                                    ti.set_text(init.clone(), cx);
                                }
                                ti.set_disabled(input_disabled, cx);
                                ti
                            });
                            let sub = cx.subscribe(&ti, move |_, ti, event: &InputEvent, cx| {
                                if *event == InputEvent::Changed {
                                    let val = ti.read(cx).text().to_string();
                                    let _ = owner.update(cx, |this, cx| {
                                        this.trigger_event(
                                            &input_sk,
                                            &input_ntype,
                                            "change",
                                            json!(val),
                                            cx,
                                        );
                                    });
                                }
                            });
                            (ti, sub)
                        },
                    );
                    let ti = entity.read(cx).0.clone();
                    let mut group = InputGroup::new(&ti);
                    if let Some(items) = node.slots.get("leading") {
                        for child in items {
                            group = group.before(InputAddon::new(
                                self.render_node(child, &eid, window, cx, view),
                            ));
                        }
                    } else if let Some(prefix) = prop_str(node, "prefix")
                        && !prefix.is_empty()
                    {
                        group = group.before(InputAddon::text(prefix));
                    }
                    if let Some(items) = node.slots.get("trailing") {
                        for child in items {
                            group = group.after(InputAddon::new(
                                self.render_node(child, &eid, window, cx, view),
                            ));
                        }
                    } else if let Some(suffix) = prop_str(node, "suffix")
                        && !suffix.is_empty()
                    {
                        group = group.after(InputAddon::text(suffix));
                    }
                    group.into_any_element()
                } else {
                    let mut row = h_stack().flex_wrap().items_center().gap_2();
                    if let Some(prefix) = prop_str(node, "prefix")
                        && !prefix.is_empty()
                    {
                        row = row.child(Caption::new(prefix));
                    }
                    for slot in ["leading", "body", "trailing"] {
                        if let Some(items) = node.slots.get(slot) {
                            for child in items {
                                row = row.child(self.render_node(child, &eid, window, cx, view));
                            }
                        }
                    }
                    for child in &node.children {
                        row = row.child(self.render_node(child, &eid, window, cx, view));
                    }
                    if let Some(suffix) = prop_str(node, "suffix")
                        && !suffix.is_empty()
                    {
                        row = row.child(Caption::new(suffix));
                    }
                    row.into_any_element()
                };
                div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-input-group-{id}")
                    })
                    .w_full()
                    .child(inner)
                    .into_any_element()
            }
            "basic/segmented-control" => {
                let disabled = prop_disabled(node);
                let readonly = prop_bool(node, "readonly");
                let choices = extract_choices(node);
                if choices.is_empty() {
                    let mut row = h_stack().flex_wrap().gap_1();
                    for child in &node.children {
                        row = row.child(self.render_node(child, &eid, window, cx, view));
                    }
                    row.into_any_element()
                } else {
                    let declared_selected = node
                        .props
                        .get("options")
                        .and_then(Value::as_array)
                        .and_then(|opts| {
                            opts.iter().find_map(|opt| {
                                (opt.get("selected").and_then(Value::as_bool) == Some(true))
                                    .then(|| {
                                        opt.get("value")
                                            .or_else(|| opt.get("label"))
                                            .and_then(Value::as_str)
                                            .map(ToOwned::to_owned)
                                    })
                                    .flatten()
                            })
                        });
                    let selected = self
                        .values
                        .get(&state_key)
                        .and_then(Value::as_str)
                        .filter(|s| choices.iter().any(|c| c.value.as_ref() == *s))
                        .map(ToOwned::to_owned)
                        .or_else(|| prop_str(node, "value"))
                        .or(declared_selected)
                        .unwrap_or_else(|| choices[0].value.to_string());
                    let v = view.clone();
                    let sk = state_key.clone();
                    let ntype = node.node_type.clone();
                    let mut seg =
                        SegmentedControl::new(eid, selected).disabled(disabled || readonly);
                    for ch in choices {
                        seg = seg.segment(ch.value, ch.label, None);
                    }
                    h_stack()
                        .child(
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-seg-{id}")
                                })
                                .child(seg.on_change(move |picked, _, cx| {
                                    let val = picked.to_string();
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                                    });
                                })),
                        )
                        .into_any_element()
                }
            }
            "basic/avatar-group" => {
                let size = match prop_str(node, "size")
                    .map(|s| s.to_ascii_lowercase())
                    .as_deref()
                {
                    Some("xs") => AvatarSize::Xs,
                    Some("sm") => AvatarSize::Sm,
                    Some("lg") => AvatarSize::Lg,
                    Some("xl") => AvatarSize::Xl,
                    _ => AvatarSize::Md,
                };
                let people: Vec<Avatar> = node
                    .props
                    .get("items")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .filter_map(|(idx, item)| {
                        let obj = item.as_object()?;
                        let lbl = obj
                            .get("label")
                            .or_else(|| obj.get("text"))
                            .or_else(|| obj.get("alt"))
                            .or_else(|| obj.get("initials"))
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty())
                            .unwrap_or("Avatar");
                        let mut av = Avatar::new(
                            SharedString::from(format!("{eid}-av-{idx}")),
                            lbl.to_owned(),
                        );
                        if let Some(src) = obj
                            .get("src")
                            .or_else(|| obj.get("imageURL"))
                            .or_else(|| obj.get("image"))
                            .and_then(Value::as_str)
                            && !src.is_empty()
                        {
                            av = av.image(src.to_owned());
                        }
                        if let Some(presence) = obj
                            .get("presence")
                            .or_else(|| obj.get("status"))
                            .and_then(Value::as_str)
                        {
                            let p = match presence.to_ascii_lowercase().as_str() {
                                "online" | "active" => Presence::Online,
                                "away" => Presence::Away,
                                "busy" | "dnd" => Presence::Busy,
                                _ => Presence::Offline,
                            };
                            av = av.presence(p);
                        }
                        Some(av)
                    })
                    .collect();
                let max_prop = node
                    .props
                    .get("max")
                    .and_then(Value::as_u64)
                    .map(|v| v as usize)
                    .unwrap_or(0);
                let max_show = if max_prop > 0 {
                    max_prop
                } else {
                    people.len().max(1)
                };
                let explicit_overflow = node
                    .props
                    .get("overflow")
                    .and_then(Value::as_u64)
                    .map(|v| v as usize)
                    .unwrap_or(0);
                let mut row = h_stack().items_center().gap_2().child(
                    div()
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-avatar-group-{id}")
                        })
                        .child(AvatarGroup::new(people).max(max_show).size(size)),
                );
                if explicit_overflow > 0 {
                    row = row.child(Badge::new(format!("+{explicit_overflow}")));
                }
                if let Some(items) = node.slots.get("body") {
                    for child in items {
                        row = row.child(self.render_node(child, &eid, window, cx, view));
                    }
                }
                for child in &node.children {
                    row = row.child(self.render_node(child, &eid, window, cx, view));
                }
                row.into_any_element()
            }
            "basic/selectable-card" => {
                let disabled = prop_disabled(node);
                let is_checkbox =
                    prop_str(node, "type").is_some_and(|t| t.eq_ignore_ascii_case("checkbox"));
                let title = non_empty_or(
                    &best_label(node),
                    &non_empty_or(&best_title(node), "Option"),
                );
                let value = prop_str(node, "value").unwrap_or_else(|| title.clone());
                let checked = match self.values.get(&state_key) {
                    Some(Value::Bool(b)) => *b,
                    Some(Value::String(s)) => s == &value,
                    _ => prop_bool(node, "checked") || prop_bool(node, "selected"),
                };
                let desc = prop_str(node, "description");
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let card_el: AnyElement = if is_checkbox {
                    let mut card = CheckboxCard::new(eid.clone(), checked, title)
                        .disabled(disabled)
                        .on_change(move |next, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&sk, &ntype, "change", Value::Bool(next), cx);
                            });
                        });
                    if let Some(d) = desc
                        && !d.is_empty()
                    {
                        card = card.description(d);
                    }
                    card.into_any_element()
                } else {
                    let mut card = RadioCard::new(eid.clone(), checked, title)
                        .disabled(disabled)
                        .on_select(move |_, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&sk, &ntype, "change", json!(value), cx);
                            });
                        });
                    if let Some(d) = desc
                        && !d.is_empty()
                    {
                        card = card.description(d);
                    }
                    card.into_any_element()
                };
                div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-sel-card-{id}")
                    })
                    .w_full()
                    .child(card_el)
                    .into_any_element()
            }
            "basic/selectable-card-group" => {
                let disabled = prop_disabled(node);
                let is_checkbox =
                    prop_str(node, "type").is_some_and(|t| t.eq_ignore_ascii_case("checkbox"));
                let columns = node
                    .props
                    .get("columns")
                    .and_then(|v| {
                        v.as_u64()
                            .map(|n| n as u16)
                            .or_else(|| v.as_str().and_then(|s| s.parse::<u16>().ok()))
                    })
                    .unwrap_or(1)
                    .clamp(1, 4);
                let opts = node
                    .props
                    .get("options")
                    .or_else(|| node.props.get("items"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let mut cards: Vec<AnyElement> = Vec::new();
                if is_checkbox {
                    let selected_set: BTreeSet<String> = match self.values.get(&state_key) {
                        Some(Value::Array(arr)) => arr
                            .iter()
                            .filter_map(Value::as_str)
                            .map(ToOwned::to_owned)
                            .collect(),
                        Some(Value::String(s)) if !s.is_empty() => {
                            [s.clone()].into_iter().collect()
                        }
                        _ => opts
                            .iter()
                            .filter_map(|opt| {
                                let picked = opt.get("selected").and_then(Value::as_bool)
                                    == Some(true)
                                    || opt.get("checked").and_then(Value::as_bool) == Some(true);
                                picked.then(|| {
                                    opt.get("value")
                                        .or_else(|| opt.get("label"))
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                })?
                            })
                            .collect(),
                    };
                    for (idx, opt) in opts.iter().enumerate() {
                        let lbl = opt
                            .get("label")
                            .or_else(|| opt.get("value"))
                            .and_then(Value::as_str)
                            .unwrap_or("Option");
                        let val = opt
                            .get("value")
                            .or_else(|| opt.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or(lbl)
                            .to_owned();
                        let opt_disabled =
                            disabled || opt.get("disabled").and_then(Value::as_bool) == Some(true);
                        let is_checked = selected_set.contains(&val);
                        let v = view.clone();
                        let sk = state_key.clone();
                        let ntype = node.node_type.clone();
                        let next_set = selected_set.clone();
                        let val_toggle = val.clone();
                        let mut card = CheckboxCard::new(
                            SharedString::from(format!("{eid}-card-{idx}")),
                            is_checked,
                            lbl.to_owned(),
                        )
                        .disabled(opt_disabled)
                        .on_change(move |checked, _, cx| {
                            let mut updated = next_set.clone();
                            if checked {
                                updated.insert(val_toggle.clone());
                            } else {
                                updated.remove(&val_toggle);
                            }
                            let arr: Vec<Value> =
                                updated.iter().map(|s| json!(s.as_str())).collect();
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&sk, &ntype, "change", Value::Array(arr), cx);
                            });
                        });
                        if let Some(d) = opt.get("description").and_then(Value::as_str)
                            && !d.is_empty()
                        {
                            card = card.description(d.to_owned());
                        }
                        cards.push(
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-sel-group-{id}-{idx}")
                                })
                                .child(card)
                                .into_any_element(),
                        );
                    }
                } else {
                    let selected_val = self
                        .values
                        .get(&state_key)
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .or_else(|| prop_str(node, "value"))
                        .or_else(|| {
                            opts.iter().find_map(|opt| {
                                (opt.get("selected").and_then(Value::as_bool) == Some(true)
                                    || opt.get("checked").and_then(Value::as_bool) == Some(true))
                                .then(|| {
                                    opt.get("value")
                                        .or_else(|| opt.get("label"))
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                })?
                            })
                        });
                    for (idx, opt) in opts.iter().enumerate() {
                        let lbl = opt
                            .get("label")
                            .or_else(|| opt.get("value"))
                            .and_then(Value::as_str)
                            .unwrap_or("Option");
                        let val = opt
                            .get("value")
                            .or_else(|| opt.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or(lbl)
                            .to_owned();
                        let opt_disabled =
                            disabled || opt.get("disabled").and_then(Value::as_bool) == Some(true);
                        let is_selected = selected_val.as_deref() == Some(val.as_str());
                        let v = view.clone();
                        let sk = state_key.clone();
                        let ntype = node.node_type.clone();
                        let mut card = RadioCard::new(
                            SharedString::from(format!("{eid}-card-{idx}")),
                            is_selected,
                            lbl.to_owned(),
                        )
                        .disabled(opt_disabled)
                        .on_select(move |_, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                            });
                        });
                        if let Some(d) = opt.get("description").and_then(Value::as_str)
                            && !d.is_empty()
                        {
                            card = card.description(d.to_owned());
                        }
                        cards.push(
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-sel-group-{id}-{idx}")
                                })
                                .child(card)
                                .into_any_element(),
                        );
                    }
                }
                if let Some(items) = node.slots.get("body") {
                    for child in items {
                        cards.push(self.render_node(child, &eid, window, cx, view));
                    }
                }
                for child in &node.children {
                    cards.push(self.render_node(child, &eid, window, cx, view));
                }
                if columns > 1 {
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(columns)
                        .gap_2()
                        .children(cards)
                        .into_any_element()
                } else {
                    v_stack()
                        .gap_2()
                        .w_full()
                        .children(cards)
                        .into_any_element()
                }
            }
            "basic/skeleton" => {
                let lines = node
                    .props
                    .get("lines")
                    .and_then(Value::as_u64)
                    .map(|v| v as usize)
                    .unwrap_or(0);
                let inner: AnyElement = if lines > 1 {
                    SkeletonText::new(eid, lines).into_any_element()
                } else if matches!(
                    prop_str(node, "variant")
                        .map(|s| s.to_ascii_lowercase())
                        .as_deref(),
                    Some("circle" | "avatar")
                ) {
                    Skeleton::new(eid)
                        .circle()
                        .size(rems(2.5))
                        .into_any_element()
                } else {
                    Skeleton::new(eid).w_full().h(rems(1.25)).into_any_element()
                };
                div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-skeleton-{id}")
                    })
                    .w_full()
                    .child(inner)
                    .into_any_element()
            }
            "basic/spinner" => {
                let size = match prop_str(node, "size")
                    .map(|s| s.to_ascii_lowercase())
                    .as_deref()
                {
                    Some("xs") => IconSize::Xs,
                    Some("sm") => IconSize::Sm,
                    Some("lg") => IconSize::Lg,
                    Some("xl") => IconSize::Xl,
                    _ => IconSize::Md,
                };
                let style = match prop_str(node, "style")
                    .map(|s| s.to_ascii_lowercase())
                    .as_deref()
                {
                    Some("dots") => SpinnerStyle::Dots,
                    Some("bars") => SpinnerStyle::Bars,
                    Some("pulse") => SpinnerStyle::Pulse,
                    Some("orbit") => SpinnerStyle::Orbit,
                    Some("wave") => SpinnerStyle::Wave,
                    _ => SpinnerStyle::Ring,
                };
                let mut row = h_stack()
                    .items_center()
                    .gap_2()
                    .child(Spinner::new(eid).size(size).style(style));
                let lbl = best_label(node);
                if !lbl.is_empty() {
                    row = row.child(Label::new(lbl));
                }
                div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-spinner-{id}")
                    })
                    .child(row)
                    .into_any_element()
            }
            "basic/status-dot" => {
                let status = prop_str(node, "status")
                    .unwrap_or_else(|| "offline".into())
                    .to_ascii_lowercase();
                let tone = match status.as_str() {
                    "online" | "active" | "ready" | "success" => Tone::Success,
                    "away" | "warning" | "pending" | "degraded" => Tone::Warning,
                    "busy" | "error" | "danger" | "down" => Tone::Danger,
                    "info" | "syncing" => Tone::Info,
                    _ => Tone::Neutral,
                };
                let mut dot = StatusDot::new(eid)
                    .tone(tone)
                    .pulse(prop_bool(node, "pulse"));
                let lbl = best_label(node);
                if !lbl.is_empty() {
                    dot = dot.label(lbl);
                }
                div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-status-dot-{id}")
                    })
                    .child(dot)
                    .into_any_element()
            }
            _ => return None,
        };
        Some(el)
    }

    #[allow(clippy::too_many_arguments)]
    fn render_nav_tree(
        &self,
        node: &ScreenNode,
        eid: &SharedString,
        state_key: &str,
        groups: &[Value],
        items: &[Value],
        window: &mut Window,
        cx: &mut App,
        view: &gpui::WeakEntity<Self>,
    ) -> AnyElement {
        let active_key = self
            .values
            .get(state_key)
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        let mut root = v_stack()
            .debug_selector({
                let id = node.id.clone();
                move || format!("cat-nav-tree-{id}")
            })
            .w_full()
            .min_w_0()
            .gap_1();

        for (group_ix, group) in groups.iter().enumerate() {
            let Some(group_obj) = group.as_object() else {
                continue;
            };
            let caption = nav_prop_str(group_obj, &["caption", "Caption"]);
            let label = nav_prop_str(group_obj, &["label", "Label", "value", "Value"])
                .unwrap_or_else(|| format!("Group {}", group_ix + 1));
            let count = nav_prop_str(group_obj, &["count", "Count"]).filter(|s| !s.is_empty());
            let actions = self.render_nav_header_actions(
                node,
                &format!("{eid}-group-{group_ix}-action"),
                group_obj
                    .get("actions")
                    .or_else(|| group_obj.get("Actions")),
                view,
            );
            let subgroups = group_obj
                .get("subgroups")
                .or_else(|| group_obj.get("Subgroups"))
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let group_items = group_obj
                .get("items")
                .or_else(|| group_obj.get("Items"))
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);

            if let Some(caption) = caption.filter(|c| !c.is_empty()) {
                let mut section = v_stack().w_full().min_w_0().gap_0p5();
                let mut head = h_stack()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .justify_between()
                    .gap_1()
                    .px_2()
                    .child(Caption::new(caption));
                if !actions.is_empty() {
                    head = head.child(
                        div()
                            .debug_selector(|| "nav-group-actions".into())
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap_0p5()
                            .children(actions),
                    );
                }
                section = section.child(head);
                for (sub_ix, sub) in subgroups.iter().enumerate() {
                    if let Some(sub_el) = self.render_nav_tree_subgroup(
                        node,
                        eid,
                        state_key,
                        active_key.as_deref(),
                        group_ix,
                        sub_ix,
                        sub,
                        window,
                        cx,
                        view,
                    ) {
                        section = section.child(sub_el);
                    }
                }
                for (item_ix, item) in group_items.iter().enumerate() {
                    if let Some(item_el) = self.render_nav_tree_item(
                        node,
                        &format!("{eid}-group-{group_ix}-item-{item_ix}"),
                        state_key,
                        active_key.as_deref(),
                        item,
                        view,
                    ) {
                        section = section.child(item_el);
                    }
                }
                root = root.child(section);
                continue;
            }

            let open_explicit = nav_prop_bool(group_obj, &["open", "Open"]);
            let collapsed = nav_prop_bool(group_obj, &["collapsed", "Collapsed"]);
            let initial_open = open_explicit || !collapsed;
            let open_state = window.use_keyed_state(
                (
                    gpui::ElementId::from(eid.clone()),
                    format!("nav-tree-group-{group_ix}"),
                ),
                cx,
                |_, _| initial_open,
            );
            let toggle = open_state.clone();
            let mut nav_group = NavGroup::new(
                SharedString::from(format!("{eid}-group-{group_ix}")),
                label,
                *open_state.read(cx),
            )
            .on_toggle(move |open, _, cx| {
                toggle.update(cx, |current, cx| {
                    *current = open;
                    cx.notify();
                });
            });
            if let Some(count) = count {
                nav_group = nav_group.count(count);
            }
            if !actions.is_empty() {
                nav_group = nav_group.actions(actions);
            }
            for (sub_ix, sub) in subgroups.iter().enumerate() {
                if let Some(sub_el) = self.render_nav_tree_subgroup(
                    node,
                    eid,
                    state_key,
                    active_key.as_deref(),
                    group_ix,
                    sub_ix,
                    sub,
                    window,
                    cx,
                    view,
                ) {
                    nav_group = nav_group.child(sub_el);
                }
            }
            for (item_ix, item) in group_items.iter().enumerate() {
                if let Some(item_el) = self.render_nav_tree_item(
                    node,
                    &format!("{eid}-group-{group_ix}-item-{item_ix}"),
                    state_key,
                    active_key.as_deref(),
                    item,
                    view,
                ) {
                    nav_group = nav_group.child(item_el);
                }
            }
            root = root.child(nav_group);
        }

        for (item_ix, item) in items.iter().enumerate() {
            if let Some(item_el) = self.render_nav_tree_item(
                node,
                &format!("{eid}-item-{item_ix}"),
                state_key,
                active_key.as_deref(),
                item,
                view,
            ) {
                root = root.child(item_el);
            }
        }

        root.into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn render_nav_tree_subgroup(
        &self,
        node: &ScreenNode,
        eid: &SharedString,
        state_key: &str,
        active_key: Option<&str>,
        group_ix: usize,
        sub_ix: usize,
        sub: &Value,
        window: &mut Window,
        cx: &mut App,
        view: &gpui::WeakEntity<Self>,
    ) -> Option<AnyElement> {
        let sub_obj = sub.as_object()?;
        let label = nav_prop_str(sub_obj, &["label", "Label", "value", "Value"])
            .unwrap_or_else(|| format!("Folder {}", sub_ix + 1));
        let count = nav_prop_str(sub_obj, &["count", "Count"]).filter(|s| !s.is_empty());
        let open_explicit = nav_prop_bool(sub_obj, &["open", "Open"]);
        let collapsed = nav_prop_bool(sub_obj, &["collapsed", "Collapsed"]);
        let initial_open = open_explicit || !collapsed;
        let open_state = window.use_keyed_state(
            (
                gpui::ElementId::from(eid.clone()),
                format!("nav-tree-group-{group_ix}-sub-{sub_ix}"),
            ),
            cx,
            |_, _| initial_open,
        );
        let toggle = open_state.clone();
        let mut subgroup = NavGroup::new(
            SharedString::from(format!("{eid}-group-{group_ix}-sub-{sub_ix}")),
            label,
            *open_state.read(cx),
        )
        .nested(true)
        .on_toggle(move |open, _, cx| {
            toggle.update(cx, |current, cx| {
                *current = open;
                cx.notify();
            });
        });
        if let Some(count) = count {
            subgroup = subgroup.count(count);
        }
        let actions = self.render_nav_header_actions(
            node,
            &format!("{eid}-group-{group_ix}-sub-{sub_ix}-action"),
            sub_obj.get("actions").or_else(|| sub_obj.get("Actions")),
            view,
        );
        if !actions.is_empty() {
            subgroup = subgroup.actions(actions);
        }
        for (item_ix, item) in sub_obj
            .get("items")
            .or_else(|| sub_obj.get("Items"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(item_el) = self.render_nav_tree_item(
                node,
                &format!("{eid}-group-{group_ix}-sub-{sub_ix}-item-{item_ix}"),
                state_key,
                active_key,
                item,
                view,
            ) {
                subgroup = subgroup.child(item_el);
            }
        }
        Some(subgroup.into_any_element())
    }

    fn render_nav_tree_item(
        &self,
        node: &ScreenNode,
        item_id: &str,
        state_key: &str,
        active_key: Option<&str>,
        item: &Value,
        view: &gpui::WeakEntity<Self>,
    ) -> Option<AnyElement> {
        let obj = item.as_object()?;
        let label = nav_prop_str(obj, &["label", "Label", "title", "Title"])
            .unwrap_or_else(|| "Item".into());
        let value = nav_prop_str(obj, &["value", "Value", "id", "ID", "href", "Href"])
            .unwrap_or_else(|| label.clone());
        let href = nav_prop_str(obj, &["href", "Href"]);
        let icon = nav_icon(
            nav_prop_str(obj, &["icon", "Icon"]).as_deref(),
            IconName::FileText,
        );
        let active = active_key == Some(value.as_str())
            || (active_key.is_none()
                && nav_prop_bool(obj, &["current", "Current", "selected", "Selected"]));
        let v = view.clone();
        let sk = state_key.to_owned();
        let ntype = node.node_type.clone();
        let mut nav = NavItem::new(SharedString::from(item_id.to_owned()), icon, label)
            .active(active)
            .on_click(move |_, cx| {
                let _ = v.update(cx, |this, cx| {
                    this.trigger_event(&sk, &ntype, "change", json!(value), cx);
                    if let Some(href) = &href {
                        this.trigger_event(&sk, &ntype, "ely:action", json!(href), cx);
                    }
                });
            });
        if let Some(count) = nav_prop_str(obj, &["count", "Count"]).filter(|c| !c.is_empty()) {
            nav = nav.count(count);
        }
        Some(nav.into_any_element())
    }

    fn render_nav_header_actions(
        &self,
        node: &ScreenNode,
        id_prefix: &str,
        raw: Option<&Value>,
        view: &gpui::WeakEntity<Self>,
    ) -> Vec<AnyElement> {
        let mut out = Vec::new();
        let items: Vec<Value> = match raw {
            Some(Value::Array(arr)) => arr.clone(),
            Some(Value::String(s)) if !s.trim().is_empty() => vec![json!({"label": s.trim()})],
            Some(Value::Object(_)) => vec![raw.cloned().unwrap()],
            _ => return out,
        };
        for (ix, entry) in items.iter().enumerate() {
            let (label, action_val, icon_name) = match entry {
                Value::String(s) => (s.clone(), s.clone(), None),
                Value::Object(obj) => {
                    let lbl = nav_prop_str(obj, &["label", "Label", "ariaLabel", "title"])
                        .unwrap_or_else(|| "+".into());
                    let val = nav_prop_str(
                        obj,
                        &[
                            "action", "Action", "value", "Value", "href", "Href", "id", "ID",
                        ],
                    )
                    .unwrap_or_else(|| lbl.clone());
                    let icon = nav_prop_str(obj, &["icon", "Icon"]);
                    (lbl, val, icon)
                }
                _ => continue,
            };
            let v = view.clone();
            let nid = node.id.clone();
            let ntype = node.node_type.clone();
            let btn_id = format!("{id_prefix}-{ix}");
            let selector = format!("nav-action-{action_val}");
            if let Some(icon_str) = icon_name {
                let icon = nav_icon(Some(icon_str.as_str()), IconName::Plus);
                let btn = IconButton::new(SharedString::from(btn_id), icon)
                    .debug_selector(move || selector.clone())
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .tooltip(label)
                    .on_click(move |_, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "ely:action", json!(action_val), cx);
                        });
                    });
                out.push(btn.into_any_element());
            } else {
                let btn = Button::new(SharedString::from(btn_id), label)
                    .debug_selector(move || selector.clone())
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(move |_, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "ely:action", json!(action_val), cx);
                        });
                    });
                out.push(btn.into_any_element());
            }
        }
        out
    }
}

fn prop_str_any(node: &ScreenNode, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| prop_str(node, key))
}

fn nav_prop_str(obj: &serde_json::Map<String, Value>, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| match obj.get(*key) {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    })
}

fn nav_prop_bool(obj: &serde_json::Map<String, Value>, keys: &[&str]) -> bool {
    keys.iter()
        .any(|key| obj.get(*key).and_then(Value::as_bool) == Some(true))
}

fn nav_icon(name: Option<&str>, fallback: IconName) -> IconName {
    match name.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("folder") => IconName::Folder,
        Some("folder-plus" | "folder_plus" | "new-folder") => IconName::FolderPlus,
        Some("inbox") => IconName::Inbox,
        Some("plus" | "add") => IconName::Plus,
        Some("share" | "share2") => IconName::Share2,
        Some("edit" | "pencil" | "rename") => IconName::Pencil,
        Some("trash" | "delete") => IconName::Trash2,
        Some("settings" | "gear") => IconName::Settings,
        Some("home") => IconName::House,
        Some("database" | "data") => IconName::Database,
        Some("file" | "file-text") => IconName::FileText,
        Some("more" | "ellipsis") => IconName::Ellipsis,
        _ => fallback,
    }
}
