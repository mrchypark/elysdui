use super::*;
use ely_gpui_component::{
    dashboard::{Check, HealthCheck},
    finance::{Candle, DomLadder, PointFigureChart, Side},
    interaction::{RovingFocus, TouchMenu},
    media::{SpeakerRole, TimedWord, TranscriptTurn, TranscriptView},
    menus::{Menu, MenuItem},
    messaging::MentionText,
    navigation::{BottomNavBar, BottomNavItem},
    overlays::DeleteMessageDialog,
    primitives::Disclosure,
    settings::{FeatureFlags, Flag, Stage},
    shell::Vibrancy,
};
use std::time::Duration;

fn text(item: &Value, key: &str) -> String {
    item[key].as_str().unwrap_or_default().to_owned()
}
fn list(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

impl CatalogueView {
    pub(super) fn render_native(
        &self,
        kind: &str,
        node: &ScreenNode,
        eid: &SharedString,
        key: &str,
        prefix: &str,
        window: &mut Window,
        cx: &mut App,
        view: &gpui::WeakEntity<Self>,
    ) -> Option<AnyElement> {
        if kind.starts_with("charts/") {
            return super::advanced::render(kind, node, eid, view, key, self.value(key));
        }
        let p = |name: &str| node.props.get(name).unwrap_or(&Value::Null);
        let id = || gpui::ElementId::from(eid.clone());
        let emit = |event: &'static str| {
            let v = view.clone();
            let k = key.to_owned();
            let ty = node.node_type.clone();
            move |value: Value, cx: &mut App| {
                let _ = v.update(cx, |this, cx| this.trigger_event(&k, &ty, event, value, cx));
            }
        };
        use gpui_kit::component as kit;
        let pixel = |name: &str| px(p(name).as_f64().unwrap_or_default() as f32);
        Some(match kind {
            "primitives/Raised" => {
                let children = div().children(
                    node.children
                        .iter()
                        .map(|child| self.render_node(child, prefix, window, cx, view)),
                );
                let mut raised = ely_gpui_component::primitives::raise(id(), children);
                if let Some(priority) = p("priority").as_u64() {
                    raised = raised.with_priority(priority as usize);
                }
                raised.into_any_element()
            }
            "kit/LiveRegion" => {
                let live = kit::live_region::LiveRegion::new(id(), prop_str(node, "text")?);
                if prop_bool(node, "assertive") {
                    live.assertive()
                } else {
                    live
                }
                .into_any_element()
            }
            "kit/Marker" => kit::marker::Marker::new()
                .id(id())
                .loading(prop_bool(node, "loading"))
                .content(kit::marker::MarkerContent::new().child(prop_str(node, "text")?))
                .into_any_element(),
            "kit/Dot" => {
                let mut dot = kit::plot::tooltip::Dot::new(gpui::point(pixel("x"), pixel("y")))
                    .fill(cx.theme().colors.accent);
                if p("size").is_number() {
                    dot = dot.size(pixel("size"));
                }
                let radius = px(p("size").as_f64().unwrap_or(6.) as f32 / 2.);
                div()
                    .relative()
                    .w_full()
                    .h(pixel("y") + radius)
                    .child(dot)
                    .into_any_element()
            }
            "kit/CrossLine" => div()
                .relative()
                .w(pixel("width"))
                .h(pixel("height"))
                .child(
                    kit::plot::tooltip::CrossLine::new(gpui::point(pixel("x"), pixel("y")))
                        .both()
                        .span(0., pixel("height").into())
                        .h_span(0., pixel("width").into()),
                )
                .into_any_element(),
            "kit/WindowBorder" => {
                let mut border = kit::WindowBorder::new();
                if p("shadowSize").is_number() {
                    border = border.shadow_size(pixel("shadowSize"));
                }
                if p("resizeHitSize").is_number() {
                    border = border.resize_hit_size(pixel("resizeHitSize"));
                }
                border
                    .children(
                        node.children
                            .iter()
                            .map(|child| self.render_node(child, prefix, window, cx, view)),
                    )
                    .into_any_element()
            }
            "kit/AppMenuBar" => window
                .use_keyed_state((id(), "menu-bar"), cx, |_, cx| {
                    kit::menu::AppMenuBar::new(cx)
                })
                .read(cx)
                .clone()
                .into_any_element(),
            "kit/DatePickerState" => {
                use kit::date_picker::{DatePicker, DatePickerEvent, DatePickerState, DateTime};
                let send = emit("change");
                let picker = window.use_keyed_state((id(), "date"), cx, move |window, cx| {
                    let state = cx.new(|cx| DatePickerState::new(window, cx));
                    cx.subscribe(&state, move |_, _, event: &DatePickerEvent, cx| {
                        if let DatePickerEvent::Change(DateTime::Single(date)) = event {
                            send(json!(date.map(|d| d.date().to_string())), cx);
                        }
                    })
                    .detach();
                    state
                });
                let state = picker.read(cx).clone();
                let date = self
                    .value(key)
                    .unwrap_or(p("value"))
                    .as_str()
                    .and_then(|s| format!("{s}T00:00:00").parse().ok());
                if state.read(cx).date_time() != DateTime::Single(date) {
                    state.update(cx, |s, cx| {
                        s.set_date_time(DateTime::Single(date), window, cx)
                    });
                }
                DatePicker::new(&state).into_any_element()
            }
            "canvas/ToolLayer" => {
                use ely_gpui_component::canvas::{
                    Brush, Frame, Shape, ShapeKind, Tool, ToolLayer, Viewport,
                };
                // Pen paths finish with a mouse double-click upstream. Touch drags
                // have no double-click release, so use the equivalent freehand stroke.
                let touch = cx.theme().touch_mode;
                let pen_as_stroke = touch && p("tool").as_str() == Some("pen");
                let tool = match p("tool").as_str() {
                    Some("rect") => Tool::Rect,
                    Some("ellipse") => Tool::Ellipse,
                    Some("text") => Tool::Text,
                    Some("note") => Tool::Note,
                    Some("pen") if touch => Tool::Brush,
                    Some("pen") => Tool::Pen,
                    Some("connector") => Tool::Connector,
                    _ => Tool::Select,
                };
                let shapes = list(p("shapes")).iter().map(|x| {
                    let n = |k: &str| x[k].as_f64().unwrap_or_default() as f32;
                    let kind = match x["kind"].as_str() {
                        Some("ellipse") => ShapeKind::Ellipse,
                        Some("text") => ShapeKind::Text(text(x, "name").into()),
                        Some("note") => ShapeKind::Note(text(x, "name").into()),
                        _ => ShapeKind::Rect,
                    };
                    Shape::new(
                        text(x, "key"),
                        text(x, "name"),
                        kind,
                        Frame::new(n("x"), n("y"), n("width"), n("height")),
                    )
                });
                let select = emit("change");
                let draw = emit("ely:action");
                let moved = emit("ely:action");
                let resize = emit("ely:action");
                let link = emit("ely:action");
                let delete = emit("ely:action");
                let edit = emit("ely:action");
                let frame = |f: Frame| json!({"x":f.x,"y":f.y,"width":f.w,"height":f.h});
                let keys = |values: &[SharedString]| {
                    values.iter().map(ToString::to_string).collect::<Vec<_>>()
                };
                let selected = self
                    .value(key)
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned);
                let shapes = shapes.collect::<Vec<_>>();
                let (min, max) = Viewport::ZOOMS;
                let zoom = p("zoom").as_f64().unwrap_or(1.) as f32;
                let viewport = Viewport::new(0., 0., zoom.clamp(min, max));
                div().relative().debug_selector(|| "native-tool-layer".into()).child(
                    ely_gpui_component::canvas::InfiniteCanvas::new((id(), "plane"), viewport)
                        .shapes(shapes.clone()).touch_pannable(false).layer({
                        let mut layer = ToolLayer::new(
                            id(),
                            tool,
                            viewport,
                            shapes,
                        )
                        .selected(selected)
                        .on_select(move |v, _, cx| select(json!(keys(v)), cx))
                        .on_draw(move |kind, f, _, cx| {
                            let shape = match kind {
                                ShapeKind::Ellipse => json!("ellipse"),
                                ShapeKind::Text(s) => json!({"text":s.as_ref()}),
                                ShapeKind::Note(s) => json!({"note":s.as_ref()}),
                                ShapeKind::Path { points, width } => {
                                    json!({"points":points,"width":width})
                                }
                                _ => json!("rect"),
                            };
                            draw(json!({"action":"draw","shape":shape,"frame":frame(f)}), cx)
                        })
                        .on_move(move |v, (dx, dy), _, cx| {
                            moved(json!({"action":"move","keys":keys(v),"dx":dx,"dy":dy}), cx)
                        })
                        .on_resize(move |k, f, _, cx| {
                            resize(
                                json!({"action":"resize","key":k.as_ref(),"frame":frame(f)}),
                                cx,
                            )
                        })
                        .on_link(move |a, b, _, cx| {
                            link(
                                json!({"action":"link","from":a.as_ref(),"to":b.as_ref()}),
                                cx,
                            )
                        })
                        .on_delete(move |v, _, cx| {
                            delete(json!({"action":"delete","keys":keys(v)}), cx)
                        })
                        .on_text(move |k, s, _, cx| {
                            edit(
                                json!({"action":"text","key":k.as_ref(),"text":s.as_ref()}),
                                cx,
                            )
                        });
                        if pen_as_stroke {
                            layer = layer.brush(Brush { size: 2.0, hue: 0 });
                        }
                        layer
                    }))
                    .w_full()
                    .h(px(320.))
                    .into_any_element()
            }

            "dashboard/HealthCheck" => {
                let mut health = HealthCheck::new(
                    prop_str(node, "label")?,
                    match p("state").as_str()? {
                        "passing" => Check::Passing,
                        "warning" => Check::Warning,
                        "failing" => Check::Failing,
                        _ => Check::Pending,
                    },
                );
                if let Some(ms) = p("durationMs").as_u64() {
                    health = health.took(ms as u32);
                }
                if let Some(at) = p("ranAt").as_str().and_then(|s| s.parse().ok()) {
                    health = health.ran(
                        at,
                        p("now")
                            .as_str()
                            .and_then(|s| s.parse().ok())
                            .unwrap_or_else(jiff::Timestamp::now),
                    );
                }
                health.into_any_element()
            }
            "primitives/Disclosure" => {
                Disclosure::new(id(), prop_bool(node, "open")).into_any_element()
            }
            "shell/Vibrancy" => Vibrancy::new()
                .children(
                    node.children
                        .iter()
                        .map(|child| self.render_node(child, prefix, window, cx, view)),
                )
                .into_any_element(),
            "messaging/MentionText" => {
                let send = emit("ely:action");
                MentionText::new(id(), prop_str(node, "text")?)
                    .on_mention(move |name, _, cx| {
                        send(json!({"action":"mention","value":name.as_ref()}), cx)
                    })
                    .into_any_element()
            }
            "navigation/BottomNavBar" => {
                let send = emit("change");
                let items = list(p("items")).iter().map(|x| {
                    let icon = IconName::ALL
                        .iter()
                        .copied()
                        .find(|i| Some(i.name()) == x["icon"].as_str())
                        .unwrap_or(IconName::Circle);
                    BottomNavItem::new(text(x, "value"), icon, text(x, "label"))
                });
                let selected = self
                    .value(key)
                    .and_then(Value::as_str)
                    .or_else(|| p("value").as_str())
                    .unwrap_or_default()
                    .to_owned();
                BottomNavBar::new(id(), items, selected)
                    .bottom_inset(px(p("bottomInset").as_f64().unwrap_or_default() as f32))
                    .on_select(move |next, _, cx| send(json!(next.as_ref()), cx))
                    .into_any_element()
            }
            "media/TranscriptView" => {
                let seek = emit("change");
                let swap = emit("ely:action");
                let turns = list(p("turns")).iter().map(|t| {
                    TranscriptTurn::new(
                        text(t, "label"),
                        if t["role"] == "me" {
                            SpeakerRole::Me
                        } else {
                            SpeakerRole::Other
                        },
                        list(&t["words"])
                            .iter()
                            .map(|w| {
                                TimedWord::new(
                                    text(w, "text"),
                                    w["startMs"].as_u64().unwrap_or_default(),
                                    w["endMs"].as_u64().unwrap_or_default(),
                                )
                            })
                            .collect(),
                    )
                });
                let ms = self
                    .value(key)
                    .and_then(Value::as_u64)
                    .or_else(|| p("atMs").as_u64())
                    .unwrap_or_default();
                TranscriptView::new(id(), turns)
                    .at(Duration::from_millis(ms))
                    .on_seek(move |at, _, cx| seek(json!(at.as_millis() as u64), cx))
                    .on_swap_speakers(move |_, cx| swap(json!("swap-speakers"), cx))
                    .into_any_element()
            }
            "overlays/DeleteMessageDialog" => {
                let close = emit("ely:action");
                let me = emit("ely:action");
                let all = emit("ely:action");
                // Three full action labels do not fit a phone-width dialog row.
                if window.viewport_size().width < px(480.) && cx.theme().touch_mode {
                    use ely_gpui_component::{buttons::{Button, ButtonVariant}, i18n, overlays::Dialog};
                    let busy = prop_bool(node, "busy");
                    let title = prop_str(node, "title").map(SharedString::from)
                        .unwrap_or_else(|| i18n::text(cx, "messaging.delete_title", &[]));
                    let cancel = i18n::text(cx, "dialog.cancel", &[]);
                    let mine = i18n::text(cx, "messaging.delete_for_me", &[]);
                    let everyone = i18n::text(cx, "messaging.delete_for_everyone", &[]);
                    let key = id();
                    let mut dialog = Dialog::new(id(), title, move |_, cx| {
                        if !busy { close(json!("close"), cx); }
                    });
                    if let Some(message) = prop_str(node, "message") {
                        dialog = dialog.detail(message);
                    }
                    if let Some(status) = prop_str(node, "status") {
                        dialog = dialog.child(div().text_color(cx.theme().colors.danger).child(status));
                    }
                    return Some(dialog.action(move |dismiss| {
                        let cancel_close = dismiss.clone();
                        let mine_close = dismiss.clone();
                        div().w_full().flex().flex_col().gap_2()
                            .child(Button::new((key.clone(), "cancel"), cancel)
                                .variant(ButtonVariant::Ghost).full_width().disabled(busy)
                                .on_click(move |_, w, cx| cancel_close(w, cx)))
                            .child(Button::new((key.clone(), "for-me"), mine)
                                .variant(ButtonVariant::Secondary).full_width().disabled(busy)
                                .on_click(move |_, w, cx| {
                                    mine_close(w, cx);
                                    me(json!("delete-for-me"), cx);
                                }))
                            .child(Button::new((key, "for-everyone"), everyone)
                                .variant(ButtonVariant::Danger).full_width().disabled(busy)
                                .on_click(move |_, w, cx| {
                                    dismiss(w, cx);
                                    all(json!("delete-for-everyone"), cx);
                                }))
                    }).into_any_element());
                }
                let mut dialog =
                    DeleteMessageDialog::new(id(), move |_, cx| close(json!("close"), cx))
                        .busy(prop_bool(node, "busy"))
                        .on_delete_for_me(move |_, cx| me(json!("delete-for-me"), cx))
                        .on_delete_for_everyone(move |_, cx| all(json!("delete-for-everyone"), cx));
                if let Some(v) = prop_str(node, "title") {
                    dialog = dialog.title(v);
                }
                if let Some(v) = prop_str(node, "message") {
                    dialog = dialog.message(v);
                }
                if let Some(v) = prop_str(node, "status") {
                    dialog = dialog.status(v);
                }
                dialog.into_any_element()
            }
            "interaction/RovingFocus" => {
                let items = list(p("items"));
                if items.is_empty() {
                    div().id(id()).into_any_element()
                } else {
                    let send = emit("ely:action");
                    let mut group = RovingFocus::new(
                        id(),
                        if prop_bool(node, "vertical") {
                            gpui::Axis::Vertical
                        } else {
                            gpui::Axis::Horizontal
                        },
                        move |key, _, cx| send(json!(key.as_ref()), cx),
                    );
                    for item in items {
                        group = group.item(text(item, "value"), div().child(text(item, "label")));
                    }
                    group.into_any_element()
                }
            }
            "interaction/TouchMenu" => {
                let mut menu = Menu::new();
                for item in list(p("items")) {
                    let send = emit("ely:action");
                    let value = text(item, "value");
                    menu = menu.item(
                        MenuItem::new(text(item, "label"))
                            .on_click(move |_, cx| send(json!(value), cx)),
                    );
                }
                // Mobile GPUI delivers a gesture instead of a held mouse button.
                if cx.theme().touch_mode {
                    let request = window.use_keyed_state((id(), "touch-request"), cx, |_, _| {
                        None::<(u64, gpui::Point<gpui::Pixels>)>
                    });
                    let pending = *request.read(cx);
                    let open = move |position, cx: &mut App| {
                        request.update(cx, |last, cx| {
                            let serial = last.map_or(1, |(n, _)| n.wrapping_add(1));
                            *last = Some((serial, position));
                            cx.notify();
                        });
                    };
                    let trigger = div().id((id(), "trigger")).relative().min_h(px(48.))
                        .flex().items_center().child(prop_str(node, "label")?);
                    let trigger = if p("longPress").as_bool().unwrap_or(true) {
                        trigger.child(gpui::canvas(
                            |bounds, _, _| bounds,
                            move |_, bounds, window, _| {
                                window.on_mouse_event(move |event: &gpui::LongPressEvent, phase, window, cx| {
                                    if phase.bubble() && event.phase == gpui::TouchPhase::Started
                                        && !window.default_prevented() && bounds.contains(&event.start_position)
                                    {
                                        window.prevent_default();
                                        cx.stop_propagation();
                                        open(event.position, cx);
                                    }
                                });
                            },
                        ).absolute().size_full())
                    } else {
                        trigger.on_click(move |event, _, cx| open(event.position(), cx))
                    };
                    return Some(ely_gpui_component::menus::ContextMenu::new(id(), menu)
                        .manual(pending).child(trigger).into_any_element());
                }
                TouchMenu::new(id(), menu)
                    .long_press(p("longPress").as_bool().unwrap_or(true))
                    .child(prop_str(node, "label")?)
                    .into_any_element()
            }
            "settings/FeatureFlags" => {
                let search = window.use_keyed_state((id(), "search"), cx, TextInput::new);
                let send = emit("change");
                let flags = list(p("items"))
                    .iter()
                    .map(|x| Flag {
                        key: text(x, "key").into(),
                        name: text(x, "name").into(),
                        description: text(x, "description").into(),
                        on: self
                            .value(key)
                            .and_then(|v| v.get(text(x, "key")))
                            .and_then(Value::as_bool)
                            .or_else(|| x["on"].as_bool())
                            .unwrap_or(false),
                        stage: match x["stage"].as_str() {
                            Some("beta") => Stage::Beta,
                            Some("experimental") => Stage::Experimental,
                            _ => Stage::Stable,
                        },
                    })
                    .collect::<Vec<_>>();
                let values = flags
                    .iter()
                    .map(|f| (f.key.to_string(), json!(f.on)))
                    .collect::<serde_json::Map<_, _>>();
                FeatureFlags::new(id(), flags, &search, move |name, on, _, cx| {
                    let mut next = values.clone();
                    next.insert(name.to_string(), json!(on));
                    send(Value::Object(next), cx)
                })
                .into_any_element()
            }
            "finance/DomLadder" => {
                let levels = |name| {
                    list(p(name))
                        .iter()
                        .filter_map(|x| Some((x["price"].as_f64()?, x["size"].as_f64()?)))
                        .collect::<Vec<_>>()
                };
                let send = emit("ely:action");
                let mut ladder = DomLadder::new(
                    id(),
                    levels("bids"),
                    levels("asks"),
                    p("last").as_f64()?,
                    p("tick").as_f64()?,
                )
                .on_trade(move |side, price, _, cx| {
                    let side = if side == Side::Buy { "buy" } else { "sell" };
                    send(json!({"action": "trade", "side": side, "price": price}), cx)
                });
                if prop_bool(node, "redUp") {
                    ladder = ladder.red_up();
                }
                ladder.into_any_element()
            }
            "finance/PointFigureChart" => {
                let candles = list(p("candles"))
                    .iter()
                    .enumerate()
                    .map(|(i, x)| Candle {
                        time: jiff::Timestamp::from_second(i as i64)
                            .unwrap_or(jiff::Timestamp::UNIX_EPOCH),
                        open: x["open"].as_f64().unwrap_or_default(),
                        close: x["close"].as_f64().unwrap_or_default(),
                        high: x["high"].as_f64().unwrap_or_default(),
                        low: x["low"].as_f64().unwrap_or_default(),
                        volume: 0.,
                    })
                    .collect::<Vec<_>>();
                let mut chart = PointFigureChart::new(
                    id(),
                    candles,
                    p("size").as_f64()?,
                    p("reversal").as_i64()?,
                );
                if prop_bool(node, "redUp") {
                    chart = chart.red_up();
                }
                chart.into_any_element()
            }
            _ => return None,
        })
    }
}

/// Check relations that cannot be expressed by the scalar property schema.
pub(crate) fn validate(kind: &str, props: &BTreeMap<String, Value>) -> Result<(), CatalogueError> {
    let p = |name: &str| props.get(name).unwrap_or(&Value::Null);
    let invalid = |field: &str| CatalogueError::new(format!("{kind}: invalid {field}"));
    match kind {
        "charts/SurfaceChart" => {
            let grid = list(p("grid"));
            let cols = grid.first().map(list).map_or(0, <[Value]>::len);
            if grid.len() < 2 || cols < 2 || grid.iter().any(|r| list(r).len() != cols) {
                return Err(invalid("grid dimensions"));
            }
        }
        "charts/ParallelSetsChart" => {
            let n = list(p("dimensions")).len();
            if n < 2
                || list(p("ribbons"))
                    .iter()
                    .any(|r| list(&r["path"]).len() != n)
            {
                return Err(invalid("ribbon dimensions"));
            }
        }
        "media/TranscriptView" => {
            for turn in list(p("turns")) {
                for word in list(&turn["words"]) {
                    if word["endMs"].as_u64() < word["startMs"].as_u64() {
                        return Err(invalid("word interval"));
                    }
                }
            }
        }
        "kit/DatePickerState" => {
            if let Some(date) = p("value").as_str() {
                if date.parse::<jiff::civil::Date>().is_err() || date.len() != 10 {
                    return Err(invalid("value"));
                }
            }
        }
        "dashboard/HealthCheck" => {
            for field in ["ranAt", "now"] {
                if p(field)
                    .as_str()
                    .is_some_and(|v| v.parse::<jiff::Timestamp>().is_err())
                {
                    return Err(invalid(field));
                }
            }
        }
        "finance/PointFigureChart" => {
            for c in list(p("candles")) {
                let n = |k: &str| c[k].as_f64().unwrap_or_default();
                if n("low") > n("open").min(n("close")) || n("high") < n("open").max(n("close")) {
                    return Err(invalid("candle range"));
                }
            }
        }
        "navigation/BottomNavBar"
        | "interaction/RovingFocus"
        | "interaction/TouchMenu"
        | "settings/FeatureFlags"
        | "canvas/ToolLayer" => {
            let (field, key) = match kind {
                "settings/FeatureFlags" => ("items", "key"),
                "canvas/ToolLayer" => ("shapes", "key"),
                _ => ("items", "value"),
            };
            let mut seen = std::collections::BTreeSet::new();
            for item in list(p(field)) {
                let id = item[key].as_str().unwrap_or_default();
                if id.is_empty() || !seen.insert(id) {
                    return Err(invalid("missing or duplicate item key"));
                }
            }
            if kind == "navigation/BottomNavBar"
                && p("value").as_str().is_some_and(|id| !seen.contains(id))
            {
                return Err(invalid("selection"));
            }
        }
        _ => {}
    }
    Ok(())
}
