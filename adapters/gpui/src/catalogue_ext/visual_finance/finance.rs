use super::*;
use ely_gpui_component::{buttons::SegmentedControl, theme::ControlSize};

pub(super) fn render_candlestick(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let chart = render_candlestick_chart(node, eid);
    let ranges: Vec<(String, String)> = node
        .props
        .get("ranges")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|range| {
            let value = range.get("value").and_then(Value::as_str)?.trim();
            if value.is_empty() {
                return None;
            }
            let label = range
                .get("label")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|label| !label.is_empty())
                .unwrap_or(value);
            Some((value.to_owned(), label.to_owned()))
        })
        .collect();
    if ranges.is_empty() {
        return chart;
    }
    let initial = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .filter(|selected| ranges.iter().any(|(value, _)| value == selected))
        .unwrap_or_else(|| ranges[0].0.clone());
    let selected = window.use_keyed_state(
        (gpui::ElementId::from(eid.clone()), "range"),
        cx,
        |_, _| initial,
    );
    let mut control = SegmentedControl::new(
        (gpui::ElementId::from(eid.clone()), "ranges"),
        selected.read(cx).clone(),
    )
    .size(ControlSize::Sm);
    for (value, label) in ranges {
        control = control.segment(value, label, None);
    }
    let v = view.clone();
    let sk = state_key.to_owned();
    let nt = node.node_type.clone();
    let state = selected.clone();
    control = control.on_change(move |value, _, cx| {
        let value = value.to_string();
        state.update(cx, |current, cx| {
            *current = value.clone();
            cx.notify();
        });
        emit_action(
            &v,
            &sk,
            &nt,
            "ely:action",
            json!({"action": "range", "value": value}),
            cx,
        );
    });
    v_stack()
        .gap_2()
        .child(control)
        .child(chart)
        .into_any_element()
}

fn render_candlestick_chart(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let candles = Rc::new(parse_candles(node));
    let mut chart =
        CandlestickChart::new(gpui::ElementId::from(eid.clone()), candles).zone(TimeZone::UTC);
    chart = match node.node_type.as_str() {
        "finance/HeikinAshiChart" => chart.kind(ChartKind::HeikinAshi),
        "finance/LineQuoteChart" => chart.kind(ChartKind::Line),
        "finance/VolumeChart" => chart.volume(),
        _ => chart,
    };
    if let Some(title) = prop_str(node, "caption").filter(|s| !s.is_empty()) {
        chart = chart.title(title);
    }
    chart.into_any_element()
}

pub(super) fn render_currency_converter(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let compact_transfers =
        cx.theme().touch_mode && window.viewport_size().width <= window.rem_size() * 24.;
    let saved = view_state.value(state_key);
    let amount = saved
        .and_then(|v| v.get("amount"))
        .and_then(value_to_f64)
        .or_else(|| prop_f64(node, "value"))
        .map(|v| finite_or(v, 1000.0).max(0.0))
        .unwrap_or(1000.0);
    let from = saved
        .and_then(|v| v.get("from"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| prop_str(node, "from"))
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "USD".into());
    let to = saved
        .and_then(|v| v.get("to"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| prop_str(node, "to"))
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "EUR".into());
    let rate = node
        .props
        .get("currencies")
        .and_then(Value::as_array)
        .and_then(|arr| {
            let find_rate = |code: &str| {
                arr.iter()
                    .find(|c| c.get("value").and_then(Value::as_str) == Some(code))
                    .and_then(|c| c.get("rate"))
                    .and_then(value_to_f64)
                    .filter(|r| r.is_finite() && *r > 0.0)
            };
            Some(find_rate(&from)? / find_rate(&to)?)
        })
        .filter(|r| r.is_finite() && *r > 0.0)
        .unwrap_or(0.92);
    let currencies = node
        .props
        .get("currencies")
        .and_then(Value::as_array)
        .map(|currencies| {
            currencies
                .iter()
                .filter_map(Value::as_object)
                .map(|currency| {
                    Choice::new(
                        currency
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or_default(),
                        currency
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or_default(),
                    )
                })
                .collect::<Vec<_>>()
        });
    let converted = node
        .props
        .get("converted")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    let mut converter = CurrencyConverter::new(
        gpui::ElementId::from(eid.clone()),
        amount,
        (&from, &to),
        rate,
    );
    if let Some(currencies) = currencies {
        converter = converter.currencies(currencies);
    }
    if let Some(converted) = converted {
        converter = converter.converted(converted);
    }
    let converter = converter.on_change(move |amt, f, t, _, cx| {
        emit_change(
            &v,
            &sk,
            &ntype,
            json!({"amount": amt, "from": f.to_string(), "to": t.to_string()}),
            cx,
        );
    });

    let wallet = node
        .props
        .get("wallet")
        .and_then(Value::as_object)
        .filter(|wallet| !wallet.is_empty())
        .map(|wallet| {
            let label = wallet
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let detail = wallet
                .get("detail")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let value = wallet
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            Card::new()
                .header(CardHeader::new(label).description(detail))
                .child(
                    div()
                        .debug_selector(|| "currency-composite-wallet".into())
                        .child(value),
                )
                .into_any_element()
        });
    let transfers = node
        .props
        .get("transfers")
        .and_then(Value::as_array)
        .filter(|transfers| !transfers.is_empty())
        .map(|transfers| {
            (if compact_transfers {
                Card::new().content_padding(px(12.))
            } else {
                Card::new()
            })
            .child(
                div()
                    .debug_selector(|| "currency-composite-transfers".into())
                    .flex()
                    .flex_col()
                    .children(
                        transfers
                            .iter()
                            .filter_map(Value::as_object)
                            .enumerate()
                            .map(|(ix, transfer)| {
                                let text = |name| {
                                    transfer
                                        .get(name)
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned()
                                };
                                if compact_transfers {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .gap_2()
                                        .child(
                                            div()
                                                .debug_selector(move || {
                                                    format!("currency-transfer-label-{ix}")
                                                })
                                                .w_full()
                                                .min_w_0()
                                                .whitespace_normal()
                                                .child(text("label")),
                                        )
                                        .child(
                                            div()
                                                .debug_selector(move || {
                                                    format!("currency-transfer-value-{ix}")
                                                })
                                                .w_full()
                                                .min_w_0()
                                                .whitespace_normal()
                                                .child(text("value")),
                                        )
                                        .child(
                                            div()
                                                .debug_selector(move || {
                                                    format!("currency-transfer-state-{ix}")
                                                })
                                                .w_full()
                                                .min_w_0()
                                                .whitespace_normal()
                                                .child(text("state")),
                                        )
                                } else {
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .items_start()
                                        .justify_between()
                                        .gap_3()
                                        .child(
                                            div()
                                                .debug_selector(move || {
                                                    format!("currency-transfer-label-{ix}")
                                                })
                                                .min_w_0()
                                                .flex_1()
                                                .child(text("label")),
                                        )
                                        .child(
                                            div()
                                                .debug_selector(move || {
                                                    format!("currency-transfer-value-{ix}")
                                                })
                                                .min_w_0()
                                                .max_w_full()
                                                .whitespace_normal()
                                                .child(text("value")),
                                        )
                                        .child(
                                            div()
                                                .debug_selector(move || {
                                                    format!("currency-transfer-state-{ix}")
                                                })
                                                .min_w_0()
                                                .max_w_full()
                                                .whitespace_normal()
                                                .child(text("state")),
                                        )
                                }
                            }),
                    ),
            )
            .into_any_element()
        });

    v_stack()
        .w_full()
        .gap_3()
        .child(converter)
        .children(wallet)
        .children(transfers)
        .into_any_element()
}

pub(super) fn render_depth_chart(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let (bids, asks) = parse_book_sides(node);
    DepthChart::new(gpui::ElementId::from(eid.clone()), bids, asks).into_any_element()
}

pub(super) fn render_dividend_table(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let mut divs = Vec::new();
    if let Some(rows) = node.props.get("rows").and_then(Value::as_array) {
        for row in rows {
            let Some(cells) = row.get("cells").and_then(Value::as_array) else {
                continue;
            };
            let str_at = |i: usize| cells.get(i).and_then(Value::as_str).unwrap_or("");
            let ex = parse_date(str_at(0)).unwrap_or_else(|| date(2026, 2, 6));
            let pay = parse_date(str_at(1)).unwrap_or_else(|| date(2026, 2, 13));
            let amount = cells
                .get(2)
                .and_then(value_to_f64)
                .map(|v| finite_or(v, 0.25))
                .unwrap_or(0.25);
            let yield_raw = str_at(3);
            let yield_val = cells
                .get(3)
                .and_then(value_to_f64)
                .map(|v| {
                    if yield_raw.contains('%') {
                        v / 100.0
                    } else {
                        v
                    }
                })
                .map(|v| finite_or(v, 0.01))
                .unwrap_or(0.01);
            let freq = non_empty_or(str_at(4), "Quarterly");
            divs.push(Dividend {
                ex,
                pay,
                amount,
                dividend_yield: yield_val,
                frequency: freq.into(),
            });
        }
    }
    if divs.is_empty() {
        divs.push(Dividend {
            ex: date(2026, 2, 6),
            pay: date(2026, 2, 13),
            amount: 0.45,
            dividend_yield: 0.012,
            frequency: "Quarterly".into(),
        });
    }
    DividendTable::new(gpui::ElementId::from(eid.clone()), divs, "USD").into_any_element()
}

pub(super) fn render_economic_calendar(node: &ScreenNode) -> AnyElement {
    let base_day = date(2026, 10, 13);
    let mut releases = Vec::new();
    for item in extract_item_objects(node) {
        let event = item
            .get("label")
            .and_then(Value::as_str)
            .unwrap_or("Release")
            .to_owned();
        let detail = item.get("detail").and_then(Value::as_str).unwrap_or("US");
        let region = detail
            .split('·')
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("US")
            .to_owned();
        let weight = if detail.contains("high") {
            3
        } else if detail.contains("low") {
            1
        } else {
            2
        };
        let time = item
            .get("time")
            .and_then(Value::as_str)
            .and_then(|t| parse_timestamp(t, base_day))
            .unwrap_or_else(|| ts_at(base_day, 8, 30, 0));
        let actual_raw = item.get("actual").and_then(Value::as_str).unwrap_or("");
        let unit = if actual_raw.contains('%') { "%" } else { "" };
        let actual = item.get("actual").and_then(value_to_f64);
        let forecast = item.get("forecast").and_then(value_to_f64);
        let previous = item.get("previous").and_then(value_to_f64);
        releases.push(EconRelease {
            time,
            region: region.into(),
            event: event.into(),
            weight,
            actual,
            forecast,
            previous,
            unit: unit.into(),
        });
    }
    if releases.is_empty() {
        releases.push(EconRelease {
            time: ts_at(base_day, 8, 30, 0),
            region: "US".into(),
            event: "CPI".into(),
            weight: 3,
            actual: Some(2.4),
            forecast: Some(2.3),
            previous: Some(2.5),
            unit: "%".into(),
        });
    }
    EconomicCalendar::new(releases)
        .zone(TimeZone::UTC)
        .into_any_element()
}

pub(super) fn render_leverage_slider(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let max = prop_f64(node, "max")
        .unwrap_or(100.0)
        .floor()
        .clamp(2.0, 200.0);
    let val = view_state
        .value(state_key)
        .and_then(value_to_f64)
        .or_else(|| prop_f64(node, "value"))
        .unwrap_or(5.0)
        .clamp(1.0, max);
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    LeverageSlider::new(gpui::ElementId::from(eid.clone()), val, max)
        .on_change(move |next, _, cx| {
            emit_change(&v, &sk, &ntype, json!(next), cx);
        })
        .into_any_element()
}

pub(super) fn render_market_heatmap(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let items = node
        .props
        .get("items")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let label = items
        .iter()
        .filter_map(|item| item.get("label").and_then(Value::as_str))
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    render_svg_chart(eid, market_heatmap_svg(items), label)
}

pub(super) fn render_market_overview(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let mut ov = MarketOverview::new(eid.clone());
    if let Some(st) = node.props.get("status").and_then(Value::as_object) {
        let label = st.get("label").and_then(Value::as_str).unwrap_or("Market");
        let session = match st
            .get("state")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "open" => Session::Open,
            "before" => Session::Before,
            "after" => Session::After,
            _ => Session::Closed,
        };
        let mut ms = MarketStatus::new(label.to_owned(), session);
        if let Some(detail) = st.get("detail").and_then(Value::as_str) {
            ms = ms.next(detail.to_owned());
        }
        ov = ov.status(ms);
    }
    if let Some(items) = node.props.get("items").and_then(Value::as_array) {
        for idx in items {
            let sym = idx.get("label").and_then(Value::as_str).unwrap_or("IDX");
            let desc = idx
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("Index");
            let last = idx
                .get("value")
                .and_then(value_to_f64)
                .filter(|v| *v > 0.0)
                .unwrap_or(100.0);
            let pct = idx
                .get("change")
                .and_then(value_to_f64)
                .map(|v| (v / 100.0).clamp(-0.9, 10.0))
                .unwrap_or(0.0);
            let close = (last / (1.0 + pct)).max(0.01);
            ov = ov.index(
                (sym.to_owned(), desc.to_owned()),
                (last, close),
                [close as f32, ((close + last) * 0.5) as f32, last as f32],
            );
        }
    }
    if let Some(movers) = node.props.get("movers").and_then(Value::as_array) {
        for m in movers {
            let sym = m.get("label").and_then(Value::as_str).unwrap_or("MOV");
            let last = m
                .get("value")
                .and_then(value_to_f64)
                .filter(|v| *v > 0.0)
                .unwrap_or(100.0);
            let pct = m
                .get("change")
                .and_then(value_to_f64)
                .map(|v| (v / 100.0).clamp(-0.9, 10.0))
                .unwrap_or(0.0);
            let close = (last / (1.0 + pct)).max(0.01);
            ov = ov.mover(sym.to_owned(), last, close);
        }
    }
    ov.into_any_element()
}

pub(super) fn render_trading_session_clock(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let rows = node
        .props
        .get("sessions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(ix, session)| {
            let session = session.as_object()?;
            let label = session
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let hours = session
                .get("hours")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let state = session
                .get("state")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let row_label = format!("{label} {hours} {state}");
            let row_id = gpui::ElementId::from(eid.clone());
            Some(
                div()
                    .id((row_id.clone(), format!("trading-session-row-{ix}")))
                    .debug_selector(move || format!("trading-session-row-{ix}"))
                    .role(gpui::Role::Group)
                    .aria_label(row_label)
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(label))
                    .child(
                        div()
                            .min_w_0()
                            .max_w_full()
                            .whitespace_normal()
                            .child(hours),
                    )
                    .child(Tag::new(
                        (row_id, format!("trading-session-state-{ix}")),
                        state,
                    )),
            )
        })
        .collect::<Vec<_>>();
    div()
        .id((gpui::ElementId::from(eid.clone()), "trading-session-clock"))
        .debug_selector(|| "trading-session-clock".into())
        .role(gpui::Role::Group)
        .aria_label("Trading sessions")
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_2()
        .children(rows)
        .into_any_element()
}

pub(super) fn render_multi_chart(
    node: &ScreenNode,
    eid: &SharedString,
    _state_key: &str,
    _view: &WeakEntity<CatalogueView>,
    cx: &App,
) -> AnyElement {
    let charts = node
        .props
        .get("charts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    charts
        .iter()
        .enumerate()
        .fold(v_stack().w_full().gap_3(), |stack, (index, chart)| {
            let chart_node = multi_chart_node(node, chart, index);
            stack.child(render_ely_chart(
                "charts/LineChart",
                &chart_node,
                &SharedString::from(format!("{eid}-chart-{index}")),
                cx,
            ))
        })
        .into_any_element()
}

pub(super) fn render_option_chain(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut strikes = Vec::new();
    if let Some(rows) = node.props.get("rows").and_then(Value::as_array) {
        for (idx, row) in rows.iter().enumerate() {
            let Some(cells) = row.get("cells").and_then(Value::as_array) else {
                continue;
            };
            let num = |i: usize, fb: f64| {
                cells
                    .get(i)
                    .and_then(value_to_f64)
                    .map(|v| finite_or(v, fb))
                    .unwrap_or(fb)
            };
            let strike_p = if cells.len() >= 9 {
                num(4, 100.0 + idx as f64 * 5.0)
            } else {
                num(3, 100.0 + idx as f64 * 5.0)
            };
            let call = OptionQuote {
                bid: num(0, 1.0),
                ask: num(1, 1.1),
                volume: num(2, 100.0).max(0.0),
                volatility: 0.25,
            };
            let put = OptionQuote {
                bid: num(cells.len().saturating_sub(3), 1.0),
                ask: num(cells.len().saturating_sub(2), 1.1),
                volume: num(cells.len().saturating_sub(1), 100.0).max(0.0),
                volatility: 0.25,
            };
            strikes.push(Strike {
                strike: strike_p,
                call,
                put,
            });
        }
    }
    if strikes.is_empty() {
        strikes.push(Strike {
            strike: 185.0,
            call: OptionQuote {
                bid: 5.2,
                ask: 5.4,
                volume: 420.0,
                volatility: 0.24,
            },
            put: OptionQuote {
                bid: 2.1,
                ask: 2.3,
                volume: 310.0,
                volatility: 0.26,
            },
        });
    }
    let spot = strikes[strikes.len() / 2].strike;
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    OptionChain::new(gpui::ElementId::from(eid.clone()), strikes, spot)
        .on_pick(move |strike, is_call, _, cx| {
            emit_action(
                &v,
                &nid,
                &ntype,
                "click",
                json!({"strike": strike, "call": is_call}),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_order_book(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let (bids, asks) = parse_book_sides(node);
    OrderBook::new(gpui::ElementId::from(eid.clone()), bids, asks).into_any_element()
}

pub(super) fn render_order_entry(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let symbol = prop_str(node, "symbol").unwrap_or_else(|| "ELY".into());
    let price = prop_f64(node, "price")
        .map(|v| finite_or(v, 100.0).max(0.01))
        .unwrap_or(100.0);
    let quantity = prop_f64(node, "quantity")
        .map(|v| finite_or(v, 100.0).max(0.0))
        .unwrap_or(100.0);
    let kind = node
        .props
        .get("orderKinds")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .find(|k| k.get("selected").and_then(Value::as_bool) == Some(true))
                .and_then(|k| k.get("value"))
                .and_then(Value::as_str)
        })
        .map(|k| match k {
            "limit" => OrderKind::Limit,
            "stop" => OrderKind::Stop,
            _ => OrderKind::Market,
        })
        .unwrap_or(OrderKind::Limit);
    let order_state = window.use_keyed_state(
        (gpui::ElementId::from(eid.clone()), "order-entry"),
        cx,
        |_, _| Order {
            symbol: symbol.clone().into(),
            side: Side::Buy,
            kind,
            quantity,
            price,
        },
    );
    let current = order_state.read(cx).clone();
    let st1 = order_state.clone();
    let v1 = view.clone();
    let sk = state_key.to_owned();
    let nt1 = node.node_type.clone();
    let v2 = view.clone();
    let nid = node.id.clone();
    let nt2 = node.node_type.clone();
    OrderEntry::new(gpui::ElementId::from(eid.clone()), current, price)
        .on_change(move |next, _, cx| {
            st1.update(cx, |o, cx| {
                *o = next.clone();
                cx.notify();
            });
            emit_change(
                &v1,
                &sk,
                &nt1,
                json!({"quantity": next.quantity, "price": next.price}),
                cx,
            );
        })
        .on_submit(move |placed, _, cx| {
            emit_action(&v2, &nid, &nt2, "ely:action", json!(placed.words(2)), cx);
        })
        .into_any_element()
}

pub(super) fn render_portfolio_summary(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let stats = node.props.get("statistics").and_then(Value::as_array);
    let stat_val = |idx: usize, fb: f64| {
        stats
            .and_then(|arr| arr.get(idx))
            .and_then(|s| s.get("value"))
            .and_then(value_to_f64)
            .map(|v| finite_or(v, fb))
            .unwrap_or(fb)
    };
    let stat_trend = |idx: usize| {
        stats
            .and_then(|arr| arr.get(idx))
            .and_then(|s| s.get("trend"))
            .and_then(value_to_f64)
            .map(|v| finite_or(v / 100.0, 0.0))
            .unwrap_or(0.0)
    };
    let total_val = stat_val(0, 100_000.0).max(0.0);
    let day_amt = stat_val(1, 0.0);
    let day_pct = stat_trend(1);
    let all_amt = stat_val(2, 0.0);
    let all_pct = stat_trend(2);
    let cash = stat_val(3, 10_000.0).max(0.0);
    let mut summary = PortfolioSummary::new(
        gpui::ElementId::from(eid.clone()),
        total_val,
        ((day_amt, day_pct), (all_amt, all_pct)),
        cash,
        "USD",
    );
    if let Some(holdings) = node.props.get("holdings").and_then(Value::as_array) {
        for h in holdings {
            let name = h.get("label").and_then(Value::as_str).unwrap_or("Asset");
            let worth = h
                .get("value")
                .and_then(value_to_f64)
                .map(|v| finite_or(v, 0.0).max(0.0))
                .unwrap_or(0.0);
            summary = summary.holding(name.to_owned(), worth);
        }
    }
    summary.into_any_element()
}

pub(super) fn render_position_table(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let mut positions = Vec::new();
    if let Some(rows) = node.props.get("rows").and_then(Value::as_array) {
        for row in rows {
            let Some(cells) = row.get("cells").and_then(Value::as_array) else {
                continue;
            };
            let sym = cells
                .first()
                .and_then(Value::as_str)
                .unwrap_or("SYM")
                .to_owned();
            let qty = cells
                .get(1)
                .and_then(value_to_f64)
                .map(|v| finite_or(v, 10.0))
                .unwrap_or(10.0);
            let cost = cells
                .get(2)
                .and_then(value_to_f64)
                .map(|v| finite_or(v, 100.0))
                .unwrap_or(100.0);
            let last = cells
                .get(3)
                .and_then(value_to_f64)
                .map(|v| finite_or(v, cost))
                .unwrap_or(cost);
            positions.push(Position {
                symbol: sym.into(),
                quantity: qty,
                cost,
                last,
            });
        }
    }
    if positions.is_empty() {
        positions.push(Position {
            symbol: "ELY".into(),
            quantity: 100.0,
            cost: 160.0,
            last: 182.79,
        });
    }
    PositionTable::new(gpui::ElementId::from(eid.clone()), positions).into_any_element()
}

pub(super) fn render_renko_chart(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let candles = parse_candles(node);
    let (low, high) = candles.iter().fold((f64::MAX, f64::MIN), |(lo, hi), c| {
        (lo.min(c.low), hi.max(c.high))
    });
    let brick = ((high - low) / 8.0).max(0.5);
    RenkoChart::new(gpui::ElementId::from(eid.clone()), Rc::new(candles), brick)
        .zone(TimeZone::UTC)
        .into_any_element()
}

pub(super) fn render_screener(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut columns: Vec<Column> = node
        .props
        .get("columns")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(i, c)| {
                    let title = c
                        .as_str()
                        .or_else(|| c.get("label").and_then(Value::as_str))
                        .unwrap_or("Column");
                    Column::new(format!("col-{i}"), title.to_owned())
                })
                .collect()
        })
        .unwrap_or_default();
    if columns.is_empty() {
        columns.push(Column::new("col-0", "Symbol"));
    }
    let col_count = columns.len();
    let rows: Vec<Row> = node
        .props
        .get("rows")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(r_idx, r)| {
                    let mut cells: Vec<Cell> = r
                        .get("cells")
                        .and_then(Value::as_array)
                        .map(|cs| {
                            cs.iter()
                                .map(|v| match v {
                                    Value::String(s) => Cell::Text(s.clone().into()),
                                    Value::Number(n) => n
                                        .as_f64()
                                        .filter(|f| f.is_finite())
                                        .map(Cell::Number)
                                        .unwrap_or(Cell::Empty),
                                    _ => Cell::Empty,
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    cells.resize(col_count, Cell::Empty);
                    Row::new(format!("row-{r_idx}"), cells)
                })
                .collect()
        })
        .unwrap_or_default();
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    Screener::new(gpui::ElementId::from(eid.clone()), columns, rows)
        .on_rules(move |rules, any, _, cx| {
            emit_change(
                &v,
                &sk,
                &ntype,
                json!({"rules": rules.len(), "any": any}),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_time_and_sales(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let base_day = date(2026, 10, 13);
    let mut trades = Vec::new();
    if let Some(rows) = node.props.get("rows").and_then(Value::as_array) {
        for row in rows {
            let Some(cells) = row.get("cells").and_then(Value::as_array) else {
                continue;
            };
            let time = cells
                .first()
                .and_then(Value::as_str)
                .and_then(|s| parse_timestamp(s, base_day))
                .unwrap_or_else(|| ts_at(base_day, 13, 24, 0));
            let price = cells
                .get(1)
                .and_then(value_to_f64)
                .map(|v| finite_or(v, 100.0))
                .unwrap_or(100.0);
            let size = cells
                .get(2)
                .and_then(value_to_f64)
                .map(|v| finite_or(v, 10.0).max(0.0))
                .unwrap_or(10.0);
            let side = match cells
                .get(3)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str()
            {
                "sell" => Side::Sell,
                _ => Side::Buy,
            };
            trades.push(Trade {
                time,
                price,
                size,
                side,
            });
        }
    }
    if trades.is_empty() {
        trades.push(Trade {
            time: ts_at(base_day, 13, 24, 0),
            price: 187.26,
            size: 120.0,
            side: Side::Buy,
        });
    }
    TimeAndSales::new(gpui::ElementId::from(eid.clone()), trades)
        .zone(TimeZone::UTC)
        .into_any_element()
}

pub(super) fn render_watchlist(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut watches = Vec::new();
    for (idx, item) in extract_item_objects(node).into_iter().enumerate() {
        let symbol = item
            .get("label")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| format!("SYM{idx}"));
        let name = item
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or(&symbol)
            .to_owned();
        let trailing = item.get("trailing").and_then(Value::as_str).unwrap_or("");
        let mut parts = trailing.split_whitespace();
        let last = parts
            .next()
            .and_then(|s| value_to_f64(&Value::String(s.to_owned())))
            .filter(|v| *v > 0.0)
            .unwrap_or(100.0);
        let pct = parts
            .next()
            .and_then(|s| value_to_f64(&Value::String(s.to_owned())))
            .map(|v| (v / 100.0).clamp(-0.9, 10.0))
            .unwrap_or(0.01);
        let close = (last / (1.0 + pct)).max(0.01);
        watches.push(Watch {
            symbol: symbol.into(),
            name: name.into(),
            last,
            close,
            day: vec![close as f32, ((close + last) * 0.5) as f32, last as f32],
        });
    }
    if watches.is_empty() {
        watches.push(Watch {
            symbol: "ELY".into(),
            name: "Ely Systems".into(),
            last: 182.79,
            close: 179.48,
            day: vec![179.48, 181.0, 182.79],
        });
    }
    let mut wl = Watchlist::new(gpui::ElementId::from(eid.clone()), watches);
    if let Some(sel) = view_state.value(state_key).and_then(Value::as_str) {
        wl = wl.selected(sel.to_owned());
    }
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    wl.on_select(move |sym, _, cx| {
        emit_change(&v, &sk, &ntype, json!(sym.to_string()), cx);
    })
    .into_any_element()
}
