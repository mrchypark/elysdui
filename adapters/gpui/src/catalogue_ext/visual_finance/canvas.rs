use super::*;

pub(super) fn render_color_panel(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    cx: &App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let initial = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .and_then(parse_hex_hsla)
        .or_else(|| prop_str(node, "color").as_deref().and_then(parse_hex_hsla))
        .unwrap_or_else(|| cx.theme().colors.accent);
    let swatches: Vec<(SharedString, Hsla)> = node
        .props
        .get("canvasScene")
        .and_then(|s| s.get("style"))
        .and_then(|st| st.get("swatches"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|sw| {
                    let name = sw.get("name").and_then(Value::as_str).unwrap_or("Swatch");
                    let color = sw
                        .get("color")
                        .and_then(Value::as_str)
                        .and_then(parse_hex_hsla)?;
                    Some((SharedString::from(name.to_owned()), color))
                })
                .collect()
        })
        .unwrap_or_default();
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    ColorPanel::new(
        gpui::ElementId::from(eid.clone()),
        initial,
        move |color, _, cx| {
            emit_change(&v, &sk, &ntype, json!(hsla_to_hex(color)), cx);
        },
    )
    .swatches(swatches)
    .disabled(prop_disabled(node))
    .into_any_element()
}

pub(super) fn render_constraints_editor(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let rules = node.props.get("canvasScene").and_then(|s| s.get("rules"));
    let saved = view_state.value(state_key);
    let across = parse_pin(
        saved
            .and_then(|v| v.get("across"))
            .and_then(Value::as_str)
            .or_else(|| rules.and_then(|r| r.get("across")).and_then(Value::as_str)),
        Pin::Start,
    );
    let down = parse_pin(
        saved
            .and_then(|v| v.get("down"))
            .and_then(Value::as_str)
            .or_else(|| rules.and_then(|r| r.get("down")).and_then(Value::as_str)),
        Pin::Start,
    );
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    ConstraintsEditor::new(
        gpui::ElementId::from(eid.clone()),
        Constraints { across, down },
        move |next, _, cx| {
            emit_change(
                &v,
                &sk,
                &ntype,
                json!({"across": pin_str(next.across), "down": pin_str(next.down)}),
                cx,
            );
        },
    )
    .into_any_element()
}

pub(super) fn render_flow_chart(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let viewport = parse_canvas_viewport(node);
    let shapes = parse_canvas_shapes(node);
    let steps: Vec<Step> = shapes
        .into_iter()
        .map(|s| {
            let kind = match s.kind {
                ShapeKind::Ellipse => StepKind::Terminal,
                ShapeKind::Polygon(_) => StepKind::Decision,
                _ => StepKind::Process,
            };
            Step::new(s.key, kind, s.label.unwrap_or(s.name), s.frame)
        })
        .collect();
    let links = parse_canvas_links(node);
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    let chart = FlowChart::new(gpui::ElementId::from(eid.clone()), viewport, steps, links)
        .on_viewport(move |vp, _, cx| {
            emit_change(
                &v,
                &sk,
                &ntype,
                json!({"x": vp.x, "y": vp.y, "zoom": vp.zoom}),
                cx,
            );
        });
    div()
        .w_full()
        .h(px(box_height(node, 300.0)))
        .child(chart)
        .into_any_element()
}

pub(super) fn render_infinite_canvas(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let viewport = parse_canvas_viewport(node);
    let shapes = parse_canvas_shapes(node);
    let links = parse_canvas_links(node);
    let artboards: Vec<Artboard> = node
        .props
        .get("canvasScene")
        .and_then(|s| s.get("artboards"))
        .and_then(Value::as_array)
        .or_else(|| node.props.get("artboards").and_then(Value::as_array))
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(i, b)| {
                    let key = b
                        .get("id")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("board-{i}"));
                    let name = b
                        .get("name")
                        .or_else(|| b.get("label"))
                        .and_then(Value::as_str)
                        .unwrap_or(&key)
                        .to_owned();
                    let x = b.get("x").and_then(value_to_f64).unwrap_or(0.0) as f32;
                    let y = b.get("y").and_then(value_to_f64).unwrap_or(0.0) as f32;
                    let w = b
                        .get("w")
                        .or_else(|| b.get("width"))
                        .and_then(value_to_f64)
                        .unwrap_or(300.0)
                        .max(1.0) as f32;
                    let h = b
                        .get("h")
                        .or_else(|| b.get("height"))
                        .and_then(value_to_f64)
                        .unwrap_or(240.0)
                        .max(1.0) as f32;
                    Artboard::new(
                        key,
                        name,
                        Frame::new(
                            if x.is_finite() { x } else { 0.0 },
                            if y.is_finite() { y } else { 0.0 },
                            w,
                            h,
                        ),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let guides: Vec<Guide> = node
        .props
        .get("canvasScene")
        .and_then(|s| s.get("guides"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|g| {
                    let at = g.get("at").and_then(value_to_f64)? as f32;
                    if !at.is_finite() {
                        return None;
                    }
                    match g.get("axis").and_then(Value::as_str) {
                        Some("y") => Some(Guide::Horizontal(at)),
                        _ => Some(Guide::Vertical(at)),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let rulers = prop_bool(node, "rulers")
        || node
            .props
            .get("canvasScene")
            .and_then(|s| s.get("rulers"))
            .and_then(Value::as_bool)
            == Some(true);
    let mut canvas = InfiniteCanvas::new(gpui::ElementId::from(eid.clone()), viewport)
        .shapes(shapes)
        .links(links)
        .artboards(artboards)
        .guides(guides);
    if rulers {
        canvas = canvas.rulers();
    }
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    canvas = canvas.on_viewport(move |vp, _, cx| {
        emit_change(
            &v,
            &sk,
            &ntype,
            json!({"x": vp.x, "y": vp.y, "zoom": vp.zoom}),
            cx,
        );
    });
    div()
        .w_full()
        .h(px(box_height(node, 320.0)))
        .child(canvas)
        .into_any_element()
}

pub(super) fn render_layer_panel(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let shapes = parse_canvas_shapes(node);
    let selected: Vec<String> = match view_state.value(state_key) {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(Value::as_str)
            .map(ToOwned::to_owned)
            .collect(),
        Some(Value::String(s)) => vec![s.clone()],
        _ => node
            .props
            .get("canvasScene")
            .and_then(|s| s.get("selected"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
    };
    let v1 = view.clone();
    let sk = state_key.to_owned();
    let nt1 = node.node_type.clone();
    let v2 = view.clone();
    let nid2 = node.id.clone();
    let nt2 = node.node_type.clone();
    let v3 = view.clone();
    let nid3 = node.id.clone();
    let nt3 = node.node_type.clone();
    let panel = LayerPanel::new(gpui::ElementId::from(eid.clone()), shapes)
        .selected(selected)
        .disabled(prop_disabled(node))
        .on_select(move |keys, _, cx| {
            let vals: Vec<Value> = keys.iter().map(|s| json!(s.to_string())).collect();
            emit_change(&v1, &sk, &nt1, Value::Array(vals), cx);
        })
        .on_show(move |keys, _, cx| {
            let vals: Vec<Value> = keys.iter().map(|s| json!(s.to_string())).collect();
            emit_action(&v2, &nid2, &nt2, "ely:action", json!({"shown": vals}), cx);
        })
        .on_restack(move |keys, _, cx| {
            let vals: Vec<Value> = keys.iter().map(|s| json!(s.to_string())).collect();
            emit_action(&v3, &nid3, &nt3, "ely:action", json!({"order": vals}), cx);
        });
    div().w_full().h(px(260.0)).child(panel).into_any_element()
}

pub(super) fn render_mind_map(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let viewport = parse_canvas_viewport(node);
    let raw_topics: Vec<serde_json::Map<String, Value>> = node
        .props
        .get("canvasScene")
        .and_then(|s| s.get("topics"))
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|v| v.as_object().cloned()).collect())
        .unwrap_or_default();
    let root = if let Some(root_obj) = raw_topics
        .iter()
        .find(|t| t.get("parent").and_then(Value::as_str).is_none())
    {
        let root_id = root_obj.get("id").and_then(Value::as_str).unwrap_or("root");
        let root_text = root_obj
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("Mind Map");
        let mut visited = HashSet::from([root_id.to_owned()]);
        let mut t = Topic::new(root_id.to_owned(), root_text.to_owned());
        for ch in build_topic_tree(root_id, &raw_topics, &mut visited) {
            t = t.child(ch);
        }
        t
    } else {
        Topic::new("root", non_empty_or(&best_title(node), "Mind Map"))
    };
    let selected = node
        .props
        .get("canvasScene")
        .and_then(|s| s.get("selected"))
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let v1 = view.clone();
    let sk = state_key.to_owned();
    let nt1 = node.node_type.clone();
    let v2 = view.clone();
    let nid = node.id.clone();
    let nt2 = node.node_type.clone();
    let map = MindMap::new(gpui::ElementId::from(eid.clone()), root, viewport)
        .selected(selected)
        .on_select(move |key, _, cx| {
            let val = key.map(|s| json!(s.to_string())).unwrap_or(Value::Null);
            emit_change(&v1, &sk, &nt1, val, cx);
        })
        .on_add(move |key, _, cx| {
            emit_action(
                &v2,
                &nid,
                &nt2,
                "ely:action",
                json!(format!("add:{key}")),
                cx,
            );
        });
    div()
        .w_full()
        .h(px(box_height(node, 320.0)))
        .child(map)
        .into_any_element()
}

pub(super) fn render_tool_palette(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut tools: Vec<CanvasTool> = node
        .props
        .get("tools")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    item.as_str()
                        .or_else(|| item.get("value").and_then(Value::as_str))
                        .or_else(|| item.get("label").and_then(Value::as_str))
                        .and_then(parse_canvas_tool)
                })
                .collect()
        })
        .unwrap_or_default();
    if tools.is_empty() {
        tools = CanvasTool::ALL.to_vec();
    }
    let active = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .and_then(parse_canvas_tool)
        .or_else(|| {
            prop_str(node, "tool")
                .as_deref()
                .and_then(parse_canvas_tool)
        })
        .filter(|t| tools.contains(t))
        .unwrap_or(tools[0]);
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    ToolPalette::new(gpui::ElementId::from(eid.clone()), active)
        .tools(tools)
        .disabled(prop_disabled(node))
        .on_change(move |picked, _, cx| {
            emit_change(&v, &sk, &ntype, json!(picked.words()), cx);
        })
        .into_any_element()
}

pub(super) fn render_whiteboard(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let initial_scene = whiteboard_scene(node);
    let scene = window.use_keyed_state(
        (gpui::ElementId::from(eid.clone()), "scene"),
        cx,
        move |_, _| initial_scene.clone(),
    );
    let board = Board {
        shapes: parse_canvas_shapes(node),
        links: parse_canvas_links(node),
    };
    let tools = node
        .props
        .get("canvasScene")
        .and_then(|scene| scene.get("tools"))
        .and_then(Value::as_array)
        .map(|tools| {
            tools
                .iter()
                .filter_map(Value::as_str)
                .filter_map(parse_canvas_tool)
                .collect::<Vec<_>>()
        });
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    let disabled = prop_disabled(node);
    let canvas_height = box_height(node, 340.0);
    let board_scene = scene.clone();
    let mut wb = Whiteboard::new(gpui::ElementId::from(eid.clone()), board)
        .disabled(disabled)
        .canvas_height(canvas_height)
        .viewport(parse_canvas_viewport(node))
        .canvas_label(
            prop_str(node, "canvasLabel")
                .filter(|label| !label.is_empty())
                .unwrap_or_else(|| "Whiteboard canvas".into()),
        )
        .on_change(move |updated, _, cx| {
            let scene = whiteboard_scene_with_board(board_scene.read(cx).clone(), &updated);
            board_scene.update(cx, |scene_state, cx| {
                *scene_state = scene.clone();
                cx.notify();
            });
            emit_action(
                &v,
                &sk,
                &ntype,
                "ely:action",
                json!({"action":"change-canvas","scene":scene.clone()}),
                cx,
            );
            emit_change(&v, &sk, &ntype, scene, cx);
        });
    if let Some(tools) = tools {
        wb = wb.tools(tools);
    }
    let (v, sk, ntype, viewport_scene) = (
        view.clone(),
        state_key.to_owned(),
        node.node_type.clone(),
        scene.clone(),
    );
    let wb = wb.on_viewport(move |viewport, _, cx| {
        let view = whiteboard_viewport(viewport);
        viewport_scene.update(cx, |scene_state, cx| {
            scene_state["view"] = view.clone();
            cx.notify();
        });
        emit_action(
            &v,
            &sk,
            &ntype,
            "ely:action",
            json!({"action":"change-viewport","view":view}),
            cx,
        );
    });
    div()
        .w_full()
        .when(!cx.theme().touch_mode, |wrapper| {
            wrapper.h(px(canvas_height))
        })
        .child(wb)
        .into_any_element()
}
