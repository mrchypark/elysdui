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
            "basic/nav-tree" | "basic/sidebar-tree" | "lists/Tree" | "lists/CheckboxTree"
            | "lists/FileTree" | "files/FileTree" | "files/FolderTree" => {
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
                col.into_any_element()
            }
            "basic/page-header" => {
                let mut col = v_stack().gap_2().w_full();
                let title = best_title(node);
                if !title.is_empty() {
                    col = col.child(CardHeader::new(title));
                }
                for slot in ["badge", "meta", "actions", "tabs"] {
                    if let Some(items) = node.slots.get(slot) {
                        let mut row = h_stack().flex_wrap().gap_2();
                        for child in items {
                            row = row.child(self.render_node(child, &eid, window, cx, view));
                        }
                        col = col.child(row);
                    }
                }
                for child in &node.children {
                    col = col.child(self.render_node(child, &eid, window, cx, view));
                }
                col.into_any_element()
            }
            "basic/filter-bar" => {
                let mut row = h_stack().flex_wrap().gap_2().w_full();
                for slot in ["body", "actions"] {
                    if let Some(items) = node.slots.get(slot) {
                        for child in items {
                            row = row.child(self.render_node(child, &eid, window, cx, view));
                        }
                    }
                }
                for child in &node.children {
                    row = row.child(self.render_node(child, &eid, window, cx, view));
                }
                row.into_any_element()
            }
            "basic/form-grid" => {
                let mut col = v_stack().gap_3().w_full();
                for slot in ["body", "actions"] {
                    if let Some(items) = node.slots.get(slot) {
                        for child in items {
                            col = col.child(self.render_node(child, &eid, window, cx, view));
                        }
                    }
                }
                for child in &node.children {
                    col = col.child(self.render_node(child, &eid, window, cx, view));
                }
                col.into_any_element()
            }
            "basic/alert-dialog" | "basic/banner" => {
                let title = non_empty_or(
                    &best_title(node),
                    if kind == "basic/banner" {
                        "Banner"
                    } else {
                        "Confirm"
                    },
                );
                let mut card = Card::new().header(CardHeader::new(title));
                for key in ["description", "content"] {
                    if let Some(text) = node.props.get(key).and_then(Value::as_str) {
                        if !text.is_empty() {
                            card = card.child(Caption::new(text.to_owned()));
                        }
                    }
                }
                for slot in ["body", "actions", "footer"] {
                    if let Some(items) = node.slots.get(slot) {
                        for child in items {
                            card = card.child(self.render_node(child, &eid, window, cx, view));
                        }
                    }
                }
                for child in &node.children {
                    card = card.child(self.render_node(child, &eid, window, cx, view));
                }
                card.into_any_element()
            }
            "basic/button-group" => {
                let mut row = h_stack().flex_wrap().gap_2();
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
            "basic/input-group" => {
                let mut row = h_stack().flex_wrap().gap_2();
                if let Some(prefix) = node.props.get("prefix").and_then(Value::as_str) {
                    if !prefix.is_empty() {
                        row = row.child(Caption::new(prefix.to_owned()));
                    }
                }
                for slot in ["leading", "body", "trailing"] {
                    if let Some(items) = node.slots.get(slot) {
                        for child in items {
                            row = row.child(self.render_node(child, &eid, window, cx, view));
                        }
                    }
                }
                if let Some(content) = node.props.get("content").and_then(Value::as_str) {
                    if !content.is_empty() {
                        row = row.child(Caption::new(content.to_owned()));
                    }
                }
                for child in &node.children {
                    row = row.child(self.render_node(child, &eid, window, cx, view));
                }
                if let Some(suffix) = node.props.get("suffix").and_then(Value::as_str) {
                    if !suffix.is_empty() {
                        row = row.child(Caption::new(suffix.to_owned()));
                    }
                }
                row.into_any_element()
            }
            "basic/segmented-control" => {
                let mut row = h_stack().flex_wrap().gap_1();
                if let Some(opts) = node.props.get("options").and_then(Value::as_array) {
                    for (idx, opt) in opts.iter().enumerate() {
                        let lbl = opt
                            .get("label")
                            .or_else(|| opt.get("value"))
                            .and_then(Value::as_str)
                            .unwrap_or("Option");
                        row = row.child(Tag::new(
                            SharedString::from(format!("{eid}-seg-{idx}")),
                            lbl.to_owned(),
                        ));
                    }
                }
                for child in &node.children {
                    row = row.child(self.render_node(child, &eid, window, cx, view));
                }
                row.into_any_element()
            }
            "basic/avatar-group" => {
                let mut row = h_stack().flex_wrap().gap_1();
                let max_items = node
                    .props
                    .get("max")
                    .and_then(Value::as_u64)
                    .map(|v| v as usize)
                    .unwrap_or(0);
                let mut overflow = node
                    .props
                    .get("overflow")
                    .and_then(Value::as_u64)
                    .map(|v| v as usize)
                    .unwrap_or(0);
                if let Some(items) = node.props.get("items").and_then(Value::as_array) {
                    let take = if max_items > 0 && items.len() > max_items {
                        overflow += items.len() - max_items;
                        max_items
                    } else {
                        items.len()
                    };
                    for (idx, item) in items.iter().take(take).enumerate() {
                        let lbl = item
                            .get("text")
                            .or_else(|| item.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or("?");
                        row = row.child(Tag::new(
                            SharedString::from(format!("{eid}-av-{idx}")),
                            lbl.to_owned(),
                        ));
                    }
                }
                if overflow > 0 {
                    row = row.child(Tag::new(
                        SharedString::from(format!("{eid}-av-overflow")),
                        format!("+{overflow}"),
                    ));
                }
                for child in &node.children {
                    row = row.child(self.render_node(child, &eid, window, cx, view));
                }
                row.into_any_element()
            }
            "basic/selectable-card" | "basic/selectable-card-group" => {
                let mut col = v_stack().gap_2().w_full();
                let title = best_title(node);
                if !title.is_empty() {
                    col = col.child(CardHeader::new(title));
                }
                if let Some(desc) = node.props.get("description").and_then(Value::as_str) {
                    if !desc.is_empty() {
                        col = col.child(Caption::new(desc.to_owned()));
                    }
                }
                if let Some(opts) = node.props.get("options").and_then(Value::as_array) {
                    for opt in opts {
                        let lbl = opt
                            .get("label")
                            .or_else(|| opt.get("value"))
                            .and_then(Value::as_str)
                            .unwrap_or("Option");
                        let mut card = Card::new().header(CardHeader::new(lbl.to_owned()));
                        if let Some(d) = opt.get("description").and_then(Value::as_str) {
                            if !d.is_empty() {
                                card = card.child(Caption::new(d.to_owned()));
                            }
                        }
                        col = col.child(card);
                    }
                }
                if let Some(items) = node.slots.get("body") {
                    for child in items {
                        col = col.child(self.render_node(child, &eid, window, cx, view));
                    }
                }
                for child in &node.children {
                    col = col.child(self.render_node(child, &eid, window, cx, view));
                }
                col.into_any_element()
            }
            "basic/spinner" => {
                let mut row = h_stack().gap_2().child(Spinner::new(eid));
                let lbl = best_label(node);
                if !lbl.is_empty() {
                    row = row.child(Caption::new(lbl));
                }
                row.into_any_element()
            }
            "basic/status-dot" => {
                let status = node
                    .props
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("offline");
                let lbl = best_label(node);
                let text = if lbl.is_empty() {
                    status.to_owned()
                } else {
                    format!("{lbl} ({status})")
                };
                Tag::new(eid, text).into_any_element()
            }
            _ => return None,
        };
        Some(el)
    }
}
