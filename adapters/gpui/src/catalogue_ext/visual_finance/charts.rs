use super::*;

pub(super) fn render_gantt_chart(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let base = date(2026, 10, 1);
    let mut chart = GanttChart::new(eid.clone()).today(date(2026, 10, 15));
    let mut count = 0usize;
    if let Some(tasks) = node.props.get("tasks").and_then(Value::as_array) {
        for (idx, t) in tasks.iter().enumerate() {
            let name = t
                .get("label")
                .or_else(|| t.get("name"))
                .and_then(Value::as_str)
                .unwrap_or("Task");
            let left = t
                .get("left")
                .and_then(value_to_f64)
                .unwrap_or((idx * 5) as f64)
                .clamp(0.0, 365.0) as i64;
            let width = t
                .get("width")
                .and_then(value_to_f64)
                .unwrap_or(10.0)
                .clamp(1.0, 365.0) as i64;
            let start = t
                .get("start")
                .and_then(Value::as_str)
                .and_then(parse_date)
                .unwrap_or_else(|| base.checked_add(Span::new().days(left)).unwrap_or(base));
            let end = t
                .get("end")
                .and_then(Value::as_str)
                .and_then(parse_date)
                .filter(|e| *e >= start)
                .unwrap_or_else(|| {
                    start
                        .checked_add(Span::new().days((width - 1).max(0)))
                        .unwrap_or(start)
                });
            let done = t
                .get("done")
                .and_then(value_to_f64)
                .map(|v| (v as f32).clamp(0.0, 1.0))
                .unwrap_or(0.5);
            chart = chart.task(GanttTask::new(name.to_owned(), start, end).done(done));
            count += 1;
        }
    }
    if count == 0 {
        chart = chart.task(GanttTask::new("Phase 1", base, date(2026, 10, 14)).done(0.5));
    }
    chart.into_any_element()
}

pub(super) fn render_heatmap_chart(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let cells = node
        .props
        .get("cells")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let labels = cells
        .iter()
        .filter_map(|cell| cell.get("label").and_then(Value::as_str))
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    render_svg_chart(eid, heatmap_svg(cells), labels)
}

pub(super) fn render_svg_chart(eid: &SharedString, svg: String, aria_label: String) -> AnyElement {
    div()
        .id(eid.clone())
        .role(gpui::Role::Image)
        .aria_label(aria_label)
        .w_full()
        .aspect_ratio(320. / 180.)
        .child(
            img(ImageSource::Image(Arc::new(Image::from_bytes(
                ImageFormat::Svg,
                svg.into_bytes(),
            ))))
            .size_full(),
        )
        .into_any_element()
}

pub(super) fn render_network_graph(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let mut graph = NetworkGraph::new(eid.clone());
    let mut node_coords: Vec<(f64, f64)> = Vec::new();
    if let Some(arr) = node.props.get("nodes").and_then(Value::as_array) {
        for (idx, n) in arr.iter().enumerate() {
            let label = n
                .get("label")
                .or_else(|| n.get("name"))
                .and_then(Value::as_str)
                .unwrap_or("Node");
            let group = n.get("group").and_then(Value::as_u64).unwrap_or(idx as u64) as usize;
            let x = n.get("x").and_then(value_to_f64).unwrap_or(0.0);
            let y = n.get("y").and_then(value_to_f64).unwrap_or(0.0);
            node_coords.push((x, y));
            graph = graph.node(label.to_owned(), group);
        }
    }
    if node_coords.is_empty() {
        graph = graph.node("A", 0).node("B", 1).node("C", 2);
        node_coords = vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
    }
    if let Some(edges) = node.props.get("edges").and_then(Value::as_array) {
        for e in edges {
            if let (Some(a), Some(b)) = (
                e.get("from").and_then(Value::as_u64),
                e.get("to").and_then(Value::as_u64),
            ) {
                graph = graph.edge(a as usize, b as usize);
            } else if let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                e.get("x1").and_then(value_to_f64),
                e.get("y1").and_then(value_to_f64),
                e.get("x2").and_then(value_to_f64),
                e.get("y2").and_then(value_to_f64),
            ) {
                let nearest = |tx: f64, ty: f64| {
                    node_coords
                        .iter()
                        .enumerate()
                        .min_by(|(_, a), (_, b)| {
                            let da = (a.0 - tx).hypot(a.1 - ty);
                            let db = (b.0 - tx).hypot(b.1 - ty);
                            da.total_cmp(&db)
                        })
                        .map(|(i, _)| i)
                        .unwrap_or(0)
                };
                graph = graph.edge(nearest(x1, y1), nearest(x2, y2));
            }
        }
    }
    graph.into_any_element()
}

pub(super) fn render_realtime_chart(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let mut values = prop_str(node, "points")
        .as_deref()
        .map(parse_points_y)
        .unwrap_or_default();
    if values.is_empty() {
        values = vec![12.0, 24.0, 18.0, 30.0, 22.0];
    }
    let pushed = prop_f64(node, "samples")
        .map(|n| n.clamp(0.0, 1e12) as u64)
        .unwrap_or(values.len() as u64);
    RealtimeChart::new(gpui::ElementId::from(eid.clone()), values, pushed).into_any_element()
}

pub(super) fn render_sankey_chart(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let mut names: Vec<String> = node
        .props
        .get("nodes")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(i, n)| {
                    n.get("label")
                        .or_else(|| n.get("name"))
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("N{i}"))
                })
                .collect()
        })
        .unwrap_or_default();
    if names.len() < 2 {
        if names.is_empty() {
            names = vec!["In".into(), "Out".into()];
        } else {
            names.push("Out".into());
        }
    }
    let mut valid_links: Vec<(usize, usize, f64)> = node
        .props
        .get("links")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|l| {
                    let from = l.get("from").and_then(Value::as_u64)? as usize;
                    let to = l.get("to").and_then(Value::as_u64)? as usize;
                    let val = l.get("value").and_then(value_to_f64).unwrap_or(10.0);
                    if from < to && to < names.len() && val.is_finite() && val > 0.0 {
                        Some((from, to, val.min(CHART_LIMIT * 0.5)))
                    } else {
                        None
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    if valid_links.is_empty() {
        for i in 0..names.len() - 1 {
            valid_links.push((i, i + 1, 10.0));
        }
    }
    let mut sankey = SankeyChart::new(gpui::ElementId::from(eid.clone()), names);
    for (from, to, val) in valid_links {
        sankey = sankey.link(from, to, val);
    }
    sankey.into_any_element()
}

pub(super) fn render_treemap(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let mut tm = Treemap::new(eid.clone());
    let mut count = 0usize;
    if let Some(items) = node.props.get("items").and_then(Value::as_array) {
        for (idx, item) in items.iter().enumerate() {
            let label = item
                .get("label")
                .or_else(|| item.get("name"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("Tile {}", idx + 1));
            let val = item
                .get("value")
                .and_then(value_to_f64)
                .or_else(|| {
                    let w = item.get("width").and_then(value_to_f64)?;
                    let h = item.get("height").and_then(value_to_f64)?;
                    Some(w * h)
                })
                .unwrap_or(10.0);
            tm = tm.tile(label, clamp_chart(val).max(0.0));
            count += 1;
        }
    }
    if count == 0 {
        tm = tm.tile("Alpha", 60.0).tile("Beta", 40.0);
    }
    tm.into_any_element()
}
