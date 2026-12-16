use super::*;

pub(super) fn render_choropleth(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let map = base_map_view(node, eid).disabled(prop_disabled(node));
    let hue = prop_f64(node, "hue").unwrap_or(0.0).max(0.0) as usize;
    let mut seen = HashSet::new();
    let mut pairs: Vec<(String, f64)> = node
        .props
        .get("points")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|p| {
                    let label = p.get("label").and_then(Value::as_str)?.trim().to_owned();
                    let val = p.get("value").and_then(value_to_f64)?;
                    if !label.is_empty() && val.is_finite() && seen.insert(label.clone()) {
                        Some((label, val))
                    } else {
                        None
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let features = prop_str(node, "geoJSON")
        .filter(|s| !s.trim().is_empty())
        .and_then(|raw| read_geojson(&raw).ok())
        .unwrap_or_default();
    let h = box_height(node, 320.0);
    if features.is_empty() && !pairs.is_empty() && pairs.iter().all(|(c, _)| is_iso_alpha2(c)) {
        let wm = WorldMap::new(gpui::ElementId::from(eid.clone()), map, pairs).hue(hue);
        return div().w_full().h(px(h)).child(wm).into_any_element();
    }
    if pairs.is_empty() {
        pairs.push(("region".into(), 1.0));
    }
    let key_prop = features.first().and_then(|f| {
        ["region", "name", "id"]
            .into_iter()
            .find(|k| f.properties.contains_key(*k))
    });
    let mut layer = ChoroplethLayer::new(features, pairs).hue(hue);
    if let Some(prop) = key_prop {
        layer = layer.key_by(prop);
    }
    let cm = ChoroplethMap::new(gpui::ElementId::from(eid.clone()), map, layer);
    div().w_full().h(px(h)).child(cm).into_any_element()
}

pub(super) fn render_geo_heatmap(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let hue = prop_f64(node, "hue").unwrap_or(0.0).max(0.0) as usize;
    let points: Vec<(LatLon, f32)> = node
        .props
        .get("points")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|p| {
                    let lat = p.get("latitude").and_then(value_to_f64)?;
                    let lon = p.get("longitude").and_then(value_to_f64)?;
                    let weight = p
                        .get("value")
                        .and_then(value_to_f64)
                        .map(|v| (finite_or(v, 1.0) as f32).max(0.0))
                        .unwrap_or(1.0);
                    Some((safe_latlon(lat, lon), weight))
                })
                .collect()
        })
        .unwrap_or_default();
    let map = base_map_view(node, eid)
        .disabled(prop_disabled(node))
        .layer(GeoHeatmap::new(points).hue(hue));
    div()
        .w_full()
        .h(px(box_height(node, 320.0)))
        .child(map)
        .into_any_element()
}

pub(super) fn render_location_picker(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let map = base_map_view(node, eid).disabled(disabled);
    let fmt = match prop_str(node, "format").as_deref() {
        Some("dms") => CoordFormat::Dms,
        _ => CoordFormat::Decimal,
    };
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    let picker = LocationPicker::new(gpui::ElementId::from(eid.clone()), map)
        .format(fmt)
        .disabled(disabled)
        .on_pick(move |loc, _, cx| {
            if disabled {
                return;
            }
            emit_change(
                &v,
                &sk,
                &ntype,
                json!(format!("{:.4},{:.4}", loc.lat, loc.lon)),
                cx,
            );
        });
    div()
        .w_full()
        .h(px(box_height(node, 288.0)))
        .child(picker)
        .into_any_element()
}

pub(super) fn render_route_line(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let hue = prop_f64(node, "hue").unwrap_or(0.0).max(0.0) as usize;
    let mut map = base_map_view(node, eid).disabled(prop_disabled(node));
    if let Some(features) = prop_str(node, "geoJSON")
        .filter(|s| !s.trim().is_empty())
        .and_then(|raw| read_geojson(&raw).ok())
    {
        map = map.layer(GeoJsonLayer::new(features).hue(hue));
    }
    if let Some(routes) = node.props.get("routes").and_then(Value::as_array) {
        for r in routes {
            let pts: Vec<LatLon> = r
                .get("points")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|p| {
                            let lat = p.get("latitude").and_then(value_to_f64)?;
                            let lon = p.get("longitude").and_then(value_to_f64)?;
                            Some(safe_latlon(lat, lon))
                        })
                        .collect()
                })
                .unwrap_or_default();
            if pts.len() >= 2 {
                map = map.layer(RouteLine::new(pts).hue(hue));
            }
        }
    }
    div()
        .w_full()
        .h(px(box_height(node, 320.0)))
        .child(map)
        .into_any_element()
}

pub(super) fn render_changelog(node: &ScreenNode) -> AnyElement {
    let mut log = Changelog::new();
    let mut count = 0usize;
    if let Some(releases) = node.props.get("releases").and_then(Value::as_array) {
        for r in releases {
            let ver = r.get("version").and_then(Value::as_str).unwrap_or("1.0.0");
            let date_s = r.get("date").and_then(Value::as_str).unwrap_or("");
            let mut rel = Release::new(ver.to_owned(), date_s.to_owned());
            if let Some(sum) = r.get("summary").and_then(Value::as_str) {
                rel = rel.summary(sum.to_owned());
            }
            if let Some(changes) = r.get("changes").and_then(Value::as_array) {
                for ch in changes {
                    let kind = match ch
                        .get("kind")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_ascii_lowercase()
                        .as_str()
                    {
                        "added" => Change::Added,
                        "deprecated" => Change::Deprecated,
                        "removed" => Change::Removed,
                        "fixed" => Change::Fixed,
                        "security" => Change::Security,
                        _ => Change::Changed,
                    };
                    if let Some(items) = ch.get("items").and_then(Value::as_array) {
                        for text in items.iter().filter_map(Value::as_str) {
                            rel = rel.change(kind, text.to_owned());
                        }
                    }
                }
            }
            log = log.release(rel);
            count += 1;
        }
    }
    if count == 0 {
        log = log.release(Release::new("1.0.0", "Today").change(Change::Added, "Initial release"));
    }
    log.into_any_element()
}

pub(super) fn render_gallery(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let slides: Vec<Slide> = node
        .props
        .get("items")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|item| {
                    let url = item
                        .get("imageURL")
                        .and_then(Value::as_str)
                        .unwrap_or("/missing.png");
                    let cap = item
                        .get("label")
                        .or_else(|| item.get("imageAlt"))
                        .and_then(Value::as_str)
                        .unwrap_or("Image");
                    Slide::new(image_source(url), cap.to_owned())
                })
                .collect()
        })
        .unwrap_or_default();
    Gallery::new(gpui::ElementId::from(eid.clone()), slides)
        .columns(3)
        .into_any_element()
}

pub(super) fn render_watermark(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let mark = prop_str(node, "watermark").unwrap_or_else(|| "Confidential".into());
    let title = non_empty_or(&best_title(node), "Document");
    let body = best_body(node).unwrap_or_default();
    Watermark::new(gpui::ElementId::from(eid.clone()), mark)
        .w_full()
        .min_h(px(140.0))
        .child(Card::new().header(CardHeader::new(title).description(body)))
        .into_any_element()
}

pub(super) fn render_dashboard_grid(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let filters: Vec<DashboardFilter> = node
        .props
        .get("filters")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(idx, f)| {
                    let key = f
                        .get("name")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("filter-{idx}"));
                    let name = f
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or(&key)
                        .to_owned();
                    let mut picked = None;
                    let mut choices: Vec<Choice> = f
                        .get("options")
                        .and_then(Value::as_array)
                        .map(|opts| {
                            opts.iter()
                                .enumerate()
                                .map(|(o_idx, o)| {
                                    let val = o
                                        .get("value")
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                        .unwrap_or_else(|| format!("opt-{o_idx}"));
                                    let lbl = o
                                        .get("label")
                                        .and_then(Value::as_str)
                                        .unwrap_or(&val)
                                        .to_owned();
                                    if o.get("selected").and_then(Value::as_bool) == Some(true) {
                                        picked = Some(SharedString::from(val.clone()));
                                    }
                                    Choice::new(val, lbl)
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if choices.is_empty() {
                        choices.push(Choice::new("all", "All"));
                    }
                    DashboardFilter {
                        key: key.into(),
                        name: name.into(),
                        choices,
                        picked,
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let every = node
        .props
        .get("refreshOptions")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .find(|o| o.get("selected").and_then(Value::as_bool) == Some(true))
                .and_then(|o| o.get("value"))
                .and_then(value_to_f64)
                .map(|n| n as u32)
        })
        .filter(|s| matches!(*s, 5 | 10 | 30 | 60 | 300 | 900));

    let mut tiles = Vec::new();
    let mut cards = Vec::new();
    let mut seen_keys = HashSet::new();
    if let Some(widgets) = node.props.get("widgets").and_then(Value::as_array) {
        for (idx, w_obj) in widgets.iter().enumerate() {
            let mut key = w_obj
                .get("key")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            if key.is_empty() || !seen_keys.insert(key.clone()) {
                key = format!("widget-{idx}");
                seen_keys.insert(key.clone());
            }
            let x = w_obj
                .get("x")
                .and_then(value_to_f64)
                .unwrap_or(0.0)
                .max(0.0) as u32;
            let y = w_obj
                .get("y")
                .and_then(value_to_f64)
                .unwrap_or(0.0)
                .max(0.0) as u32;
            let w = w_obj
                .get("w")
                .and_then(value_to_f64)
                .unwrap_or(4.0)
                .clamp(1.0, 12.0) as u32;
            let h = w_obj
                .get("h")
                .and_then(value_to_f64)
                .unwrap_or(2.0)
                .clamp(1.0, 12.0) as u32;
            let label = w_obj
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or(&key)
                .to_owned();
            let subtitle = w_obj
                .get("subtitle")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let value = w_obj
                .get("value")
                .and_then(|v| match v {
                    Value::String(s) => Some(s.clone()),
                    Value::Number(n) => Some(n.to_string()),
                    _ => None,
                })
                .unwrap_or_default();
            tiles.push(DashTile::new(key.clone(), (x, y), (w, h)));
            let mut card = DashboardCard::new(label);
            if let Some(sub) = subtitle {
                card = card.subtitle(sub);
            }
            if !value.is_empty() {
                card = card.body(Heading::h2(value));
            }
            cards.push((key, card));
        }
    }

    let v1 = view.clone();
    let sk1 = state_key.to_owned();
    let nt1 = node.node_type.clone();
    let v2 = view.clone();
    let sk2 = state_key.to_owned();
    let nt2 = node.node_type.clone();
    let bar = DashboardFilterBar::new(
        (gpui::ElementId::from(eid.clone()), "filters"),
        TimeWindow::Day,
        filters,
        move |win, _, cx| {
            emit_change(&v1, &sk1, &nt1, json!(win.words()), cx);
        },
        move |k, val, _, cx| {
            emit_change(
                &v2,
                &sk2,
                &nt2,
                json!({k.to_string(): val.map(|s| s.to_string())}),
                cx,
            );
        },
    );

    let v3 = view.clone();
    let sk3 = state_key.to_owned();
    let nt3 = node.node_type.clone();
    let v4 = view.clone();
    let nid4 = node.id.clone();
    let nt4 = node.node_type.clone();
    let now = Timestamp::from_second(1_760_000_030).unwrap_or(Timestamp::UNIX_EPOCH);
    let last = Timestamp::from_second(1_760_000_000).unwrap_or(Timestamp::UNIX_EPOCH);
    let refresh = RefreshIntervalSelector::new(
        (gpui::ElementId::from(eid.clone()), "refresh"),
        every,
        last,
        now,
        move |sec, _, cx| {
            emit_change(&v3, &sk3, &nt3, json!(sec), cx);
        },
        move |_, cx| {
            emit_action(&v4, &nid4, &nt4, "ely:action", json!("refresh"), cx);
        },
    );

    let v5 = view.clone();
    let sk5 = state_key.to_owned();
    let nt5 = node.node_type.clone();
    let mut grid = DashboardGrid::new(
        (gpui::ElementId::from(eid.clone()), "grid"),
        12,
        tiles,
        move |next, _, cx| {
            emit_change(&v5, &sk5, &nt5, json!(next.len()), cx);
        },
    );
    for (key, card) in cards {
        grid = grid.card(key, card);
    }
    let _ = view_state;
    v_stack()
        .w_full()
        .gap_3()
        .child(
            h_stack()
                .justify_between()
                .flex_wrap()
                .gap_2()
                .child(bar)
                .child(refresh),
        )
        .child(grid)
        .into_any_element()
}
