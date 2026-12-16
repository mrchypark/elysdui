use gpui::prelude::FluentBuilder as _;
use std::{collections::HashSet, path::Path, rc::Rc, sync::Arc};

use ely_gpui_component::{
    calendar::{
        AgendaView, Answer, Attendee, AvailabilityPicker, CalendarMonthView, Ends, Event,
        EventCard, EventDraft, EventEditor, EventPopover, Frequency, Recurrence, When, YearView,
    },
    canvas::{
        Artboard, Board, ColorPanel, Constraints, ConstraintsEditor, Corner, FlowChart, Frame,
        Guide, InfiniteCanvas, LayerPanel, Link as CanvasLink, MindMap, Pin, Shape, ShapeKind,
        Step, StepKind, Tool as CanvasTool, ToolPalette, Topic, Viewport, Whiteboard,
    },
    charts::{
        GanttChart, LIMIT as CHART_LIMIT, NetworkGraph, RealtimeChart, SankeyChart,
        Task as GanttTask, Treemap,
    },
    dashboard::{
        DashboardCard, DashboardFilter, DashboardFilterBar, DashboardGrid, RefreshIntervalSelector,
        Tile as DashTile, TimeWindow,
    },
    data_display::{Change, Changelog, Gallery, Release, Tag, Watermark},
    finance::{
        Candle, CandlestickChart, ChartKind, CurrencyConverter, DepthChart, Dividend,
        DividendTable, EconomicCalendar, LeverageSlider, MarketOverview, MarketStatus, OptionChain,
        OptionQuote, Order, OrderBook, OrderEntry, OrderKind, PortfolioSummary, Position,
        PositionTable, Release as EconRelease, RenkoChart, Screener, Session, Side, Strike,
        TimeAndSales, Trade, Watch, Watchlist,
    },
    forms::Choice,
    layout::{Card, CardHeader, h_stack, v_stack},
    maps::{
        ChoroplethLayer, ChoroplethMap, CoordFormat, GeoHeatmap, GeoJsonLayer, LatLon,
        LocationPicker, MapView, MapViewport, RouteLine, WorldMap, read_geojson,
    },
    overlays::Slide,
    tables::{Cell, Column, Row},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    AnyElement, App, Hsla, Image, ImageFormat, ImageSource, InteractiveElement, IntoElement,
    ParentElement, Rgba, SharedString, SharedUri, StatefulInteractiveElement, Styled, WeakEntity,
    Window, div, img, px,
};
use jiff::{
    Span, Timestamp,
    civil::{Date, Weekday, date},
    tz::TimeZone,
};
use serde_json::{Value, json};

use crate::{
    catalogue::{
        CatalogueView, best_body, best_title, extract_item_objects, non_empty_or, prop_bool,
        prop_disabled, prop_f64, prop_str, render_ely_chart, value_to_f64,
    },
    dashboard::ScreenNode,
};

pub(crate) fn render(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    let el = match kind {
        "calendar/AgendaView" => render_agenda(node, eid, view),
        "calendar/AvailabilityPicker" => {
            render_availability(node, eid, state_key, view_state, view)
        }
        "calendar/CalendarDayView" => render_calendar_days::<1>(node, eid, state_key, view),
        "calendar/CalendarWeekView" => render_calendar_days::<7>(node, eid, state_key, view),
        "calendar/CalendarMonthView" => render_calendar_month(node, eid, state_key, view),
        "calendar/EventCard" => render_event_card(node, eid, view),
        "calendar/EventEditor" => render_event_editor(node, eid, state_key, view),
        "calendar/EventPopover" => render_event_popover(node, eid, view),
        "calendar/YearView" => render_year_view(node, eid, state_key, view),

        "canvas/ColorPanel" => render_color_panel(node, eid, state_key, view_state, cx, view),
        "canvas/ConstraintsEditor" => {
            render_constraints_editor(node, eid, state_key, view_state, view)
        }
        "canvas/FlowChart" => render_flow_chart(node, eid, state_key, view),
        "canvas/InfiniteCanvas" => render_infinite_canvas(node, eid, state_key, view),
        "canvas/LayerPanel" => render_layer_panel(node, eid, state_key, view_state, view),
        "canvas/MindMap" => render_mind_map(node, eid, state_key, view),
        "canvas/ToolPalette" => render_tool_palette(node, eid, state_key, view_state, view),
        "canvas/Whiteboard" => render_whiteboard(node, eid, state_key, window, cx, view),

        "charts/GanttChart" => render_gantt_chart(node, eid),
        "charts/HeatmapChart" => render_heatmap_chart(node, eid),
        "charts/NetworkGraph" => render_network_graph(node, eid),
        "charts/RealtimeChart" => render_realtime_chart(node, eid),
        "charts/SankeyChart" => render_sankey_chart(node, eid),
        "charts/Treemap" => render_treemap(node, eid),

        "finance/CandlestickChart" => {
            render_candlestick(node, eid, state_key, view_state, window, cx, view)
        }
        "finance/CurrencyConverter" => {
            render_currency_converter(node, eid, state_key, view_state, window, cx, view)
        }
        "finance/DepthChart" => render_depth_chart(node, eid),
        "finance/DividendTable" => render_dividend_table(node, eid),
        "finance/EconomicCalendar" => render_economic_calendar(node),
        "finance/LeverageSlider" => render_leverage_slider(node, eid, state_key, view_state, view),
        "finance/MarketHeatmap" => render_market_heatmap(node, eid),
        "finance/MarketOverview" => render_market_overview(node, eid),
        "finance/TradingSessionClock" => render_trading_session_clock(node, eid),
        "finance/MultiChartLayout" => render_multi_chart(node, eid, state_key, view, cx),
        "finance/OptionChain" => render_option_chain(node, eid, view),
        "finance/OrderBook" => render_order_book(node, eid),
        "finance/OrderEntry" => render_order_entry(node, eid, state_key, window, cx, view),
        "finance/PortfolioSummary" => render_portfolio_summary(node, eid),
        "finance/PositionTable" => render_position_table(node, eid),
        "finance/RenkoChart" => render_renko_chart(node, eid),
        "finance/Screener" => render_screener(node, eid, state_key, view),
        "finance/TimeAndSales" => render_time_and_sales(node, eid),
        "finance/Watchlist" => render_watchlist(node, eid, state_key, view_state, view),

        "maps/ChoroplethMap" => render_choropleth(node, eid),
        "maps/GeoHeatmap" => render_geo_heatmap(node, eid),
        "maps/LocationPicker" => render_location_picker(node, eid, state_key, view),
        "maps/RouteLine" => render_route_line(node, eid),

        "data/Changelog" => render_changelog(node),
        "data/Gallery" => render_gallery(node, eid),
        "data/Watermark" => render_watermark(node, eid),

        "dashboard/Dashboard Grid" => render_dashboard_grid(node, eid, state_key, view_state, view),

        _ => return None,
    };
    Some(el)
}

fn finite_or(v: f64, fallback: f64) -> f64 {
    if v.is_finite() { v } else { fallback }
}

fn clamp_chart(v: f64) -> f64 {
    if v.is_finite() {
        v.clamp(-CHART_LIMIT * 0.5, CHART_LIMIT * 0.5)
    } else {
        0.0
    }
}

fn clamp_date(d: Date) -> Date {
    let y = d.year().clamp(-9998, 9998);
    Date::new(y, d.month(), d.day()).unwrap_or_else(|_| date(2026, 10, 13))
}

fn parse_date(raw: &str) -> Option<Date> {
    let s = raw.trim();
    if let Some(date_part) = s.split(['T', ' ']).next() {
        let mut parts = date_part.split('-');
        if let (Some(y), Some(m), Some(d)) = (parts.next(), parts.next(), parts.next())
            && let (Ok(y), Ok(m), Ok(d)) = (y.parse::<i16>(), m.parse::<i8>(), d.parse::<i8>())
        {
            let y = y.clamp(-9998, 9998);
            if let Ok(parsed) = Date::new(y, m, d) {
                return Some(parsed);
            }
        }
    }
    Date::strptime("%b %d, %Y", s)
        .or_else(|_| Date::strptime("%B %d, %Y", s))
        .ok()
        .map(clamp_date)
}

fn parse_hhmm(raw: &str) -> Option<(i8, i8)> {
    let s = raw.trim();
    let (h, m) = s.split_once(':')?;
    let h = h.trim().parse::<i8>().ok()?;
    let m_str: String = m.chars().take_while(|c| c.is_ascii_digit()).collect();
    let m = m_str.parse::<i8>().ok()?;
    if (0..24).contains(&h) && (0..60).contains(&m) {
        Some((h, m))
    } else {
        None
    }
}

fn ts_at(day: Date, hour: i8, min: i8, sec: i8) -> Timestamp {
    clamp_date(day)
        .at(hour.clamp(0, 23), min.clamp(0, 59), sec.clamp(0, 59), 0)
        .to_zoned(TimeZone::UTC)
        .map(|z| z.timestamp())
        .unwrap_or(Timestamp::UNIX_EPOCH)
}

fn parse_timestamp(raw: &str, base_day: Date) -> Option<Timestamp> {
    let s = raw.trim();
    if let Ok(ts) = s.parse::<Timestamp>() {
        return Some(ts);
    }
    if let Some((d_str, t_str)) = s.split_once('T').or_else(|| s.split_once(' '))
        && let Some(d) = parse_date(d_str)
        && let Some((h, m)) = parse_hhmm(t_str)
    {
        return Some(ts_at(d, h, m, 0));
    }
    if let Some((h, m)) = parse_hhmm(s) {
        return Some(ts_at(base_day, h, m, 0));
    }
    None
}

fn parse_hex_hsla(raw: &str) -> Option<Hsla> {
    let hex = raw.trim().strip_prefix('#')?;
    let (r, g, b, a) = match hex.len() {
        6 => (
            u8::from_str_radix(&hex[0..2], 16).ok()?,
            u8::from_str_radix(&hex[2..4], 16).ok()?,
            u8::from_str_radix(&hex[4..6], 16).ok()?,
            255u8,
        ),
        8 => (
            u8::from_str_radix(&hex[0..2], 16).ok()?,
            u8::from_str_radix(&hex[2..4], 16).ok()?,
            u8::from_str_radix(&hex[4..6], 16).ok()?,
            u8::from_str_radix(&hex[6..8], 16).ok()?,
        ),
        _ => return None,
    };
    Some(
        Rgba {
            r: f32::from(r) / 255.0,
            g: f32::from(g) / 255.0,
            b: f32::from(b) / 255.0,
            a: f32::from(a) / 255.0,
        }
        .into(),
    )
}

fn hsla_to_hex(color: Hsla) -> String {
    let rgba = Rgba::from(color);
    let r = (rgba.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (rgba.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (rgba.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn box_height(node: &ScreenNode, default_px: f32) -> f32 {
    prop_f64(node, "height")
        .map(|v| (v as f32).clamp(180.0, 640.0))
        .unwrap_or(default_px)
}

fn emit_change(
    view: &WeakEntity<CatalogueView>,
    key: &str,
    ntype: &str,
    value: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |this, cx| {
        this.trigger_event(key, ntype, "change", value, cx);
    });
}

fn emit_action(
    view: &WeakEntity<CatalogueView>,
    id: &str,
    ntype: &str,
    event: &str,
    value: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |this, cx| {
        this.trigger_event(id, ntype, event, value, cx);
    });
}

fn safe_timed_event(
    key: String,
    title: String,
    start: Timestamp,
    end: Timestamp,
    hue: usize,
    place: Option<String>,
) -> Event {
    let end = if end > start {
        end
    } else {
        start
            .checked_add(Span::new().minutes(30))
            .unwrap_or_else(|_| {
                Timestamp::from_second(start.as_second().saturating_add(1800)).unwrap_or(start)
            })
    };
    let end = if end > start {
        end
    } else {
        Timestamp::from_second(start.as_second() + 60).unwrap_or(start)
    };
    let mut ev = Event::timed(key, title, start, end, hue % 8);
    if let Some(p) = place.filter(|p| !p.trim().is_empty()) {
        ev = ev.place(p);
    }
    ev
}

fn safe_all_day_event(
    key: String,
    title: String,
    first: Date,
    last: Date,
    hue: usize,
    place: Option<String>,
) -> Event {
    let first = clamp_date(first);
    let last = clamp_date(last).max(first);
    let mut ev = Event::all_day(key, title, first, last, hue % 8);
    if let Some(p) = place.filter(|p| !p.trim().is_empty()) {
        ev = ev.place(p);
    }
    ev
}

fn calendar_time(raw: &str, day: Date, zone: &TimeZone) -> Option<Timestamp> {
    event_editor_timestamp(Some(raw.to_owned()), zone).or_else(|| {
        let (hour, minute) = parse_hhmm(raw)?;
        day.at(hour, minute, 0, 0)
            .to_zoned(zone.clone())
            .ok()
            .map(|v| v.timestamp())
    })
}

fn parse_calendar_events(node: &ScreenNode, base_day: Date) -> Vec<Event> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    fn push_unique(out: &mut Vec<Event>, seen: &mut HashSet<String>, mut ev: Event, idx: usize) {
        if !seen.insert(ev.key.to_string()) {
            let k = format!("{}-{idx}", ev.key);
            seen.insert(k.clone());
            ev.key = k.into();
        }
        out.push(ev);
    }

    if let Some(arr) = node.props.get("allDayEvents").and_then(Value::as_array) {
        for (idx, item) in arr.iter().enumerate() {
            let title = item
                .get("label")
                .or_else(|| item.get("title"))
                .and_then(Value::as_str)
                .unwrap_or("All day");
            let raw_key = item
                .get("value")
                .or_else(|| item.get("id"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("allday-{idx}"));
            let col = item
                .get("column")
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .clamp(0, 6);
            let span = item
                .get("span")
                .and_then(Value::as_i64)
                .unwrap_or(1)
                .clamp(1, 30);
            let first = base_day
                .checked_add(Span::new().days(col))
                .unwrap_or(base_day);
            let last = first
                .checked_add(Span::new().days(span - 1))
                .unwrap_or(first);
            let hue = item.get("hue").and_then(Value::as_u64).unwrap_or(0) as usize;
            push_unique(
                &mut out,
                &mut seen,
                safe_all_day_event(raw_key, title.to_owned(), first, last, hue, None),
                idx,
            );
        }
    }

    if let Some(rows) = node.props.get("timeGrid").and_then(Value::as_array) {
        for (r_idx, row) in rows.iter().enumerate() {
            let row_time = row.get("time").and_then(Value::as_str).unwrap_or("09:00");
            if let Some(cells) = row.get("cells").and_then(Value::as_array) {
                for (c_idx, cell) in cells.iter().enumerate() {
                    let c_day = cell
                        .get("date")
                        .and_then(Value::as_str)
                        .and_then(parse_date)
                        .unwrap_or(base_day);
                    if let Some(evs) = cell.get("events").and_then(Value::as_array) {
                        for (e_idx, ev) in evs.iter().enumerate() {
                            let title = ev
                                .get("label")
                                .or_else(|| ev.get("title"))
                                .and_then(Value::as_str)
                                .unwrap_or("Event");
                            let key = ev
                                .get("value")
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                                .unwrap_or_else(|| format!("tg-{r_idx}-{c_idx}-{e_idx}"));
                            let start = calendar_time(row_time, c_day, &event_editor_zone(node))
                                .unwrap_or_else(|| ts_at(c_day, 9, 0, 0));
                            let end = start.checked_add(Span::new().minutes(60)).unwrap_or(start);
                            let hue = ev.get("hue").and_then(Value::as_u64).unwrap_or(0) as usize;
                            push_unique(
                                &mut out,
                                &mut seen,
                                safe_timed_event(key, title.to_owned(), start, end, hue, None),
                                r_idx * 100 + c_idx * 10 + e_idx,
                            );
                        }
                    }
                }
            }
        }
    }

    if out.is_empty()
        && let Some(items) = node.props.get("items").and_then(Value::as_array)
    {
        let mut cursor_day = base_day;
        for (idx, item) in items.iter().enumerate() {
            if let Some(d) = item
                .get("date")
                .and_then(Value::as_str)
                .and_then(parse_date)
            {
                cursor_day = d;
                if let Some(evs) = item.get("events").and_then(Value::as_array) {
                    for (e_idx, ev) in evs.iter().enumerate() {
                        let title = ev
                            .get("label")
                            .or_else(|| ev.get("title"))
                            .and_then(Value::as_str)
                            .unwrap_or("Event");
                        let key = ev
                            .get("value")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .unwrap_or_else(|| format!("m-{idx}-{e_idx}"));
                        let hue = ev.get("hue").and_then(Value::as_u64).unwrap_or(0) as usize;
                        if let Some(span) = ev.get("span").and_then(Value::as_i64) {
                            let last = cursor_day
                                .checked_add(Span::new().days((span - 1).max(0)))
                                .unwrap_or(cursor_day);
                            push_unique(
                                &mut out,
                                &mut seen,
                                safe_all_day_event(
                                    key,
                                    title.to_owned(),
                                    cursor_day,
                                    last,
                                    hue,
                                    None,
                                ),
                                idx * 10 + e_idx,
                            );
                        } else {
                            let start = ev
                                .get("time")
                                .and_then(Value::as_str)
                                .and_then(|t| parse_timestamp(t, cursor_day))
                                .unwrap_or_else(|| ts_at(cursor_day, 9, 0, 0));
                            let end = start.checked_add(Span::new().minutes(60)).unwrap_or(start);
                            push_unique(
                                &mut out,
                                &mut seen,
                                safe_timed_event(key, title.to_owned(), start, end, hue, None),
                                idx * 10 + e_idx,
                            );
                        }
                    }
                    continue;
                }
            }
            let title = item
                .get("label")
                .or_else(|| item.get("title"))
                .and_then(Value::as_str)
                .unwrap_or("Event");
            let key = item
                .get("value")
                .or_else(|| item.get("id"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("ev-{idx}"));
            let hue = item.get("hue").and_then(Value::as_u64).unwrap_or(0) as usize;
            let place = item
                .get("location")
                .or_else(|| item.get("content"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let start_raw = item.get("start").and_then(Value::as_str);
            let end_raw = item.get("end").and_then(Value::as_str);
            if let (Some(s_raw), Some(e_raw)) = (start_raw, end_raw)
                && let (Some(s_ts), Some(e_ts)) = (
                    parse_timestamp(s_raw, cursor_day),
                    parse_timestamp(e_raw, cursor_day),
                )
            {
                push_unique(
                    &mut out,
                    &mut seen,
                    safe_timed_event(key, title.to_owned(), s_ts, e_ts, hue, place),
                    idx,
                );
            } else {
                let ev_day = clamp_date(
                    base_day
                        .checked_add(Span::new().days((idx as i64).min(14)))
                        .unwrap_or(base_day),
                );
                push_unique(
                    &mut out,
                    &mut seen,
                    safe_all_day_event(key, title.to_owned(), ev_day, ev_day, hue, place),
                    idx,
                );
            }
        }
    }

    if out.is_empty() {
        let s = ts_at(base_day, 9, 0, 0);
        let e = ts_at(base_day, 10, 0, 0);
        out.push(safe_timed_event(
            "event-1".into(),
            non_empty_or(&best_title(node), "Meeting"),
            s,
            e,
            0,
            prop_str(node, "location"),
        ));
    }
    out
}

fn build_single_event(node: &ScreenNode) -> Event {
    let base_day = date(2026, 10, 12);
    let title = non_empty_or(&best_title(node), "Event");
    let key = prop_str(node, "value").unwrap_or_else(|| node.id.clone());
    let hue = prop_f64(node, "hue").unwrap_or(0.0).max(0.0) as usize;
    let place = prop_str(node, "location");
    let start = prop_str(node, "start")
        .as_deref()
        .and_then(|s| parse_timestamp(s, base_day))
        .unwrap_or_else(|| ts_at(base_day, 9, 0, 0));
    let end = prop_str(node, "end")
        .as_deref()
        .and_then(|s| parse_timestamp(s, base_day))
        .unwrap_or_else(|| ts_at(base_day, 10, 0, 0));
    safe_timed_event(key, title, start, end, hue, place)
}

fn event_editor_zone(node: &ScreenNode) -> TimeZone {
    prop_str(node, "timezone")
        .and_then(|name| TimeZone::get(&name).ok())
        .unwrap_or(TimeZone::UTC)
}

fn event_editor_timestamp(raw: Option<String>, zone: &TimeZone) -> Option<Timestamp> {
    raw.as_deref().and_then(|raw| {
        raw.parse::<Timestamp>().ok().or_else(|| {
            let (day, time) = raw.split_once('T').or_else(|| raw.split_once(' '))?;
            let day = parse_date(day)?;
            let (hour, minute) = parse_hhmm(time)?;
            day.at(hour, minute, 0, 0)
                .to_zoned(zone.clone())
                .ok()
                .map(|zoned| zoned.timestamp())
        })
    })
}

fn event_editor_weekday(value: i64) -> Option<Weekday> {
    match value {
        0 => Some(Weekday::Monday),
        1 => Some(Weekday::Tuesday),
        2 => Some(Weekday::Wednesday),
        3 => Some(Weekday::Thursday),
        4 => Some(Weekday::Friday),
        5 => Some(Weekday::Saturday),
        6 => Some(Weekday::Sunday),
        _ => None,
    }
}

fn event_editor_draft(node: &ScreenNode, zone: &TimeZone) -> (EventDraft, bool, bool) {
    let base = date(2026, 10, 12);
    let start_raw = prop_str(node, "start");
    let end_raw = prop_str(node, "end");
    let start = event_editor_timestamp(start_raw.clone(), zone);
    let end = event_editor_timestamp(end_raw.clone(), zone);
    let (when, invalid_start, invalid_end) = if prop_bool(node, "allDay") {
        let day = |raw: Option<String>| {
            raw.as_deref()
                .and_then(|value| value.split('T').next())
                .and_then(parse_date)
        };
        let first = day(start_raw);
        let last = day(end_raw);
        (
            When::AllDay {
                first: first.unwrap_or(base),
                last: last.unwrap_or(base),
            },
            first.is_none(),
            last.is_none(),
        )
    } else {
        (
            When::Timed {
                start: start.unwrap_or_else(|| ts_at(base, 9, 0, 0)),
                end: end.unwrap_or_else(|| ts_at(base, 10, 0, 0)),
            },
            start.is_none(),
            end.is_none(),
        )
    };
    let mut draft = EventDraft {
        title: prop_str(node, "title").unwrap_or_default().into(),
        when,
        place: prop_str(node, "location").unwrap_or_default().into(),
        hue: prop_f64(node, "hue").unwrap_or(0.0).max(0.0) as usize % 8,
        repeat: None,
        reminders: node
            .props
            .get("reminders")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_i64)
            .collect(),
        notes: prop_str(node, "notes").unwrap_or_default().into(),
    };
    let frequency = prop_str(node, "frequency").map(|value| value.to_ascii_lowercase());
    let frequency = match frequency.as_deref() {
        Some("daily") => Some(Frequency::Daily),
        Some("weekly") => Some(Frequency::Weekly),
        Some("monthly") => Some(Frequency::Monthly),
        Some("yearly") => Some(Frequency::Yearly),
        Some("never") | None => None,
        _ => None,
    };
    if let Some(frequency) = frequency {
        let mut recurrence = Recurrence::new(frequency);
        recurrence.interval = prop_f64(node, "interval").unwrap_or(1.0).clamp(1.0, 999.0) as u16;
        recurrence.weekdays = node
            .props
            .get("weekdays")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|weekday| weekday.get("selected").and_then(Value::as_bool) == Some(true))
            .filter_map(|weekday| {
                weekday
                    .get("value")
                    .and_then(Value::as_i64)
                    .and_then(event_editor_weekday)
            })
            .collect();
        recurrence.ends = if let Some(until) =
            prop_str(node, "repeatUntil").and_then(|value| parse_date(&value))
        {
            Ends::On(until)
        } else if let Some(count) = prop_f64(node, "repeatCount").filter(|count| *count >= 1.0) {
            Ends::After(count.min(999.0) as u16)
        } else {
            Ends::Never
        };
        draft.repeat = Some(recurrence);
    }
    (draft, invalid_start, invalid_end)
}

fn event_editor_form_values(draft: &EventDraft, zone: &TimeZone) -> Vec<(String, String)> {
    let mut values = vec![
        ("title".into(), draft.title.to_string()),
        ("location".into(), draft.place.to_string()),
        ("hue".into(), draft.hue.to_string()),
        ("notes".into(), draft.notes.to_string()),
    ];
    match draft.when {
        When::AllDay { first, last } => values.extend([
            ("all_day".into(), "on".into()),
            ("start".into(), first.to_string()),
            ("end".into(), last.to_string()),
        ]),
        When::Timed { start, end } => values.extend([
            (
                "start".into(),
                start.to_zoned(zone.clone()).datetime().to_string(),
            ),
            (
                "end".into(),
                end.to_zoned(zone.clone()).datetime().to_string(),
            ),
        ]),
    }
    if let Some(recurrence) = &draft.repeat {
        let frequency = match recurrence.frequency {
            Frequency::Daily => "Daily",
            Frequency::Weekly => "Weekly",
            Frequency::Monthly => "Monthly",
            Frequency::Yearly => "Yearly",
        };
        values.extend([
            ("frequency".into(), frequency.into()),
            ("interval".into(), recurrence.interval.to_string()),
        ]);
        values.extend(
            recurrence
                .weekdays
                .iter()
                .map(|day| ("weekday".into(), day.to_monday_zero_offset().to_string())),
        );
        match recurrence.ends {
            Ends::Never => values.push(("repeat_end".into(), "never".into())),
            Ends::On(day) => values.extend([
                ("repeat_end".into(), "on".into()),
                ("repeat_until".into(), day.to_string()),
            ]),
            Ends::After(count) => values.extend([
                ("repeat_end".into(), "after".into()),
                ("repeat_count".into(), count.to_string()),
            ]),
        };
    } else {
        values.push(("frequency".into(), "Never".into()));
    }
    values.extend(
        draft
            .reminders
            .iter()
            .map(|minutes| ("reminders".into(), minutes.to_string())),
    );
    values
}

fn event_editor_form_data(values: &[(String, String)]) -> Value {
    let mut form_data = serde_json::Map::new();
    for (name, value) in values {
        match form_data.get_mut(name) {
            Some(Value::Array(values)) => values.push(Value::String(value.clone())),
            Some(existing) => {
                let prior = existing.take();
                *existing = Value::Array(vec![prior, Value::String(value.clone())]);
            }
            None => {
                form_data.insert(name.clone(), Value::String(value.clone()));
            }
        }
    }
    Value::Object(form_data)
}

fn event_editor_field_change(name: &str, draft: &EventDraft, zone: &TimeZone) -> Value {
    let values = event_editor_form_values(draft, zone);
    let value_for = |key: &str| {
        values
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    };
    let values_for = |key: &str| {
        Value::Array(
            values
                .iter()
                .filter(|(name, _)| name == key)
                .map(|(_, value)| Value::String(value.clone()))
                .collect(),
        )
    };
    let (value, checked, kind) = match name {
        "title" => (Value::String(draft.title.to_string()), false, "text"),
        "location" => (Value::String(draft.place.to_string()), false, "text"),
        "notes" => (Value::String(draft.notes.to_string()), false, "textarea"),
        "all_day" => (
            Value::String("on".into()),
            matches!(draft.when, When::AllDay { .. }),
            "checkbox",
        ),
        "hue" => (json!(draft.hue.to_string()), true, "radio"),
        "start" => (json!(value_for("start")), false, "datetime-local"),
        "end" => (json!(value_for("end")), false, "datetime-local"),
        "reminders" => (values_for("reminders"), false, "select"),
        "interval" => (json!(value_for("interval")), false, "number"),
        "weekday" => (values_for("weekday"), true, "checkbox"),
        "repeat_end" => (json!(value_for("repeat_end")), true, "radio"),
        "repeat_until" => (json!(value_for("repeat_until")), false, "date"),
        "repeat_count" => (json!(value_for("repeat_count")), false, "number"),
        _ => (json!(value_for("frequency")), false, "select"),
    };
    json!({"name": name, "value": value, "checked": checked, "type": kind})
}

fn parse_canvas_viewport(node: &ScreenNode) -> Viewport {
    let view_obj = node.props.get("canvasScene").and_then(|s| s.get("view"));
    let x = view_obj
        .and_then(|v| v.get("x"))
        .and_then(value_to_f64)
        .map(|v| finite_or(v, 0.0) as f32)
        .unwrap_or(0.0);
    let y = view_obj
        .and_then(|v| v.get("y"))
        .and_then(value_to_f64)
        .map(|v| finite_or(v, 0.0) as f32)
        .unwrap_or(0.0);
    let zoom = view_obj
        .and_then(|v| v.get("zoom"))
        .and_then(value_to_f64)
        .or_else(|| prop_f64(node, "zoom").map(|z| if z > 10.0 { z / 100.0 } else { z }))
        .map(|z| (finite_or(z, 1.0) as f32).clamp(Viewport::ZOOMS.0, Viewport::ZOOMS.1))
        .unwrap_or(1.0);
    Viewport::new(x, y, zoom)
}

fn parse_canvas_shapes(node: &ScreenNode) -> Vec<Shape> {
    let raw_shapes = node
        .props
        .get("canvasScene")
        .and_then(|s| s.get("shapes"))
        .and_then(Value::as_array)
        .or_else(|| node.props.get("shapes").and_then(Value::as_array));
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    if let Some(arr) = raw_shapes {
        for (idx, item) in arr.iter().enumerate() {
            let mut key = item
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            if key.is_empty() || !seen.insert(key.clone()) {
                key = format!("shape-{idx}");
                seen.insert(key.clone());
            }
            let name = item
                .get("name")
                .or_else(|| item.get("label"))
                .and_then(Value::as_str)
                .unwrap_or(&key)
                .to_owned();
            let text = item
                .get("text")
                .or_else(|| item.get("label"))
                .and_then(Value::as_str)
                .unwrap_or(&name)
                .to_owned();
            let x = item
                .get("x")
                .and_then(value_to_f64)
                .map(|v| finite_or(v, 0.0) as f32)
                .unwrap_or(20.0 + idx as f32 * 40.0);
            let y = item
                .get("y")
                .and_then(value_to_f64)
                .map(|v| finite_or(v, 0.0) as f32)
                .unwrap_or(20.0);
            let w = item
                .get("w")
                .or_else(|| item.get("width"))
                .and_then(value_to_f64)
                .map(|v| (finite_or(v, 120.0) as f32).max(1.0))
                .unwrap_or(120.0);
            let h = item
                .get("h")
                .or_else(|| item.get("height"))
                .and_then(value_to_f64)
                .map(|v| (finite_or(v, 60.0) as f32).max(1.0))
                .unwrap_or(60.0);
            let line_points = parse_canvas_points(item);
            let kind = match item.get("type").and_then(Value::as_str).unwrap_or("rect") {
                "ellipse" => ShapeKind::Ellipse,
                "diamond" | "polygon" => ShapeKind::Polygon(4),
                "line" => ShapeKind::Line(Corner::BottomRight),
                "arrow" => ShapeKind::Arrow(Corner::BottomRight),
                "text" => ShapeKind::Text(text.clone().into()),
                "note" => ShapeKind::Note(text.clone().into()),
                "path" => ShapeKind::Path {
                    points: line_points.clone().unwrap_or_default(),
                    width: item
                        .get("stroke")
                        .and_then(value_to_f64)
                        .map(|stroke| finite_or(stroke, 1.0).max(0.0) as f32)
                        .unwrap_or(1.0),
                },
                _ => ShapeKind::Rect,
            };
            let hue = item.get("hue").and_then(Value::as_u64).unwrap_or(0) as usize;
            let mut shape = Shape::new(key, name, kind, Frame::new(x, y, w, h)).hue(hue);
            if matches!(&shape.kind, ShapeKind::Line(_) | ShapeKind::Arrow(_))
                && let Some(points) = line_points
            {
                shape = shape.points(points);
            }
            if !text.is_empty() {
                shape = shape.label(text);
            }
            if item.get("hidden").and_then(Value::as_bool) == Some(true)
                || item.get("visible").and_then(Value::as_bool) == Some(false)
            {
                shape = shape.hidden(true);
            }
            if item.get("locked").and_then(Value::as_bool) == Some(true) {
                shape = shape.locked(true);
            }
            out.push(shape);
        }
    }
    if out.is_empty()
        && raw_shapes.is_none()
        && let Some(layers) = node.props.get("layers").and_then(Value::as_array)
    {
        for (idx, l) in layers.iter().enumerate() {
            let key = l
                .get("id")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("layer-{idx}"));
            let name = l
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or(&key)
                .to_owned();
            let visible = l.get("visible").and_then(Value::as_bool).unwrap_or(true);
            out.push(
                Shape::new(
                    key,
                    name,
                    ShapeKind::Rect,
                    Frame::new(20.0, 20.0 + idx as f32 * 80.0, 140.0, 60.0),
                )
                .hidden(!visible),
            );
        }
    }
    if out.is_empty() && raw_shapes.is_none() && !node.props.contains_key("layers") {
        out.push(
            Shape::new(
                "node-1",
                non_empty_or(&best_title(node), "Canvas"),
                ShapeKind::Rect,
                Frame::new(24.0, 24.0, 160.0, 80.0),
            )
            .label(non_empty_or(&best_title(node), "Canvas")),
        );
    }
    out
}

fn parse_canvas_points(item: &Value) -> Option<Vec<(f32, f32)>> {
    item.get("points").and_then(Value::as_array).map(|points| {
        points
            .iter()
            .filter_map(|point| {
                Some((
                    finite_or(value_to_f64(point.get("x")?)?, 0.0) as f32,
                    finite_or(value_to_f64(point.get("y")?)?, 0.0) as f32,
                ))
            })
            .collect()
    })
}

fn parse_canvas_links(node: &ScreenNode) -> Vec<CanvasLink> {
    let raw = node
        .props
        .get("canvasScene")
        .and_then(|s| s.get("links"))
        .and_then(Value::as_array);
    let mut links = Vec::new();
    if let Some(arr) = raw {
        for (idx, item) in arr.iter().enumerate() {
            let Some(from) = item.get("from").and_then(Value::as_str) else {
                continue;
            };
            let Some(to) = item.get("to").and_then(Value::as_str) else {
                continue;
            };
            if from == to || from.is_empty() || to.is_empty() {
                continue;
            }
            let key = item
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty())
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("link-{idx}"));
            let mut link = CanvasLink::new(key, from.to_owned(), to.to_owned());
            if let Some(txt) = item
                .get("text")
                .or_else(|| item.get("label"))
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
            {
                link = link.label(txt.to_owned());
            }
            if item.get("elbow").and_then(Value::as_bool) == Some(true) {
                link = link.elbow();
            }
            links.push(link);
        }
    }
    links
}

fn parse_pin(raw: Option<&str>, fallback: Pin) -> Pin {
    match raw.unwrap_or("").to_ascii_lowercase().as_str() {
        "start" => Pin::Start,
        "end" => Pin::End,
        "both" => Pin::Both,
        "center" => Pin::Center,
        "scale" => Pin::Scale,
        _ => fallback,
    }
}

fn pin_str(pin: Pin) -> &'static str {
    match pin {
        Pin::Start => "start",
        Pin::End => "end",
        Pin::Both => "both",
        Pin::Center => "center",
        Pin::Scale => "scale",
    }
}

fn build_topic_tree(
    parent_id: &str,
    raw: &[serde_json::Map<String, Value>],
    visited: &mut HashSet<String>,
) -> Vec<Topic> {
    let mut children = Vec::new();
    for item in raw {
        let p = item.get("parent").and_then(Value::as_str).unwrap_or("");
        if p != parent_id {
            continue;
        }
        let Some(id) = item.get("id").and_then(Value::as_str) else {
            continue;
        };
        if !visited.insert(id.to_owned()) {
            continue;
        }
        let text = item.get("text").and_then(Value::as_str).unwrap_or(id);
        let mut topic = Topic::new(id.to_owned(), text.to_owned());
        for sub in build_topic_tree(id, raw, visited) {
            topic = topic.child(sub);
        }
        children.push(topic);
    }
    children
}

fn parse_canvas_tool(raw: &str) -> Option<CanvasTool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "select" => Some(CanvasTool::Select),
        "hand" => Some(CanvasTool::Hand),
        "rect" | "rectangle" => Some(CanvasTool::Rect),
        "ellipse" => Some(CanvasTool::Ellipse),
        "polygon" => Some(CanvasTool::Polygon),
        "line" => Some(CanvasTool::Line),
        "arrow" => Some(CanvasTool::Arrow),
        "pen" => Some(CanvasTool::Pen),
        "text" => Some(CanvasTool::Text),
        "brush" => Some(CanvasTool::Brush),
        "note" => Some(CanvasTool::Note),
        "connector" => Some(CanvasTool::Connector),
        _ => None,
    }
}

fn whiteboard_scene(node: &ScreenNode) -> Value {
    let source = node.props.get("canvasScene").and_then(Value::as_object);
    let mut object = serde_json::Map::new();
    for key in ["height", "tools", "width"] {
        if let Some(value) = source.and_then(|scene| scene.get(key)) {
            object.insert(key.into(), value.clone());
        }
    }
    object.insert(
        "view".into(),
        whiteboard_viewport(parse_canvas_viewport(node)),
    );
    object.insert("shapes".into(), json!([]));
    object.insert("links".into(), json!([]));
    let scene = Value::Object(object);
    scene
}

fn whiteboard_viewport(view: Viewport) -> Value {
    json!({"x":view.x,"y":view.y,"zoom":view.zoom})
}

fn whiteboard_scene_with_board(mut scene: Value, board: &Board) -> Value {
    let existing = scene.as_object_mut().expect("a scene object");
    let mut object = serde_json::Map::new();
    for key in ["height", "tools", "view", "width"] {
        if let Some(value) = existing.get(key) {
            object.insert(key.into(), value.clone());
        }
    }
    let shapes = board
        .shapes
        .iter()
        .map(|shape| {
            let kind = match &shape.kind {
                ShapeKind::Rect => "rect",
                ShapeKind::Ellipse => "ellipse",
                ShapeKind::Polygon(_) => "polygon",
                ShapeKind::Line(_) => "line",
                ShapeKind::Arrow(_) => "arrow",
                ShapeKind::Text(_) => "text",
                ShapeKind::Path { .. } => "path",
                ShapeKind::Note(_) => "note",
            };
            let mut value = serde_json::Map::from_iter([
                ("h".into(), json!(shape.frame.h)),
                ("hue".into(), json!(shape.hue)),
                ("id".into(), json!(shape.key.as_ref())),
                ("name".into(), json!(shape.name.as_ref())),
                ("type".into(), json!(kind)),
                ("w".into(), json!(shape.frame.w)),
                ("x".into(), json!(shape.frame.x)),
                ("y".into(), json!(shape.frame.y)),
            ]);
            if let Some(text) = shape.words().or(shape.label.as_ref()) {
                value.insert("text".into(), json!(text.as_ref()));
            }
            value.insert("hidden".into(), json!(shape.hidden));
            value.insert("locked".into(), json!(shape.locked));
            if let ShapeKind::Line(_) | ShapeKind::Arrow(_) = &shape.kind {
                value.insert(
                    "points".into(),
                    Value::Array(
                        shape
                            .points
                            .as_deref()
                            .filter(|points| points.len() >= 2)
                            .map(|points| {
                                points.iter().map(|(x, y)| json!({"x":x,"y":y})).collect()
                            })
                            .unwrap_or_else(|| {
                                vec![
                                    json!({"x":0.0,"y":0.0}),
                                    json!({"x":shape.frame.w,"y":shape.frame.h}),
                                ]
                            }),
                    ),
                );
            }
            if let ShapeKind::Path { points, width } = &shape.kind {
                value.insert(
                    "points".into(),
                    Value::Array(points.iter().map(|(x, y)| json!({"x":x,"y":y})).collect()),
                );
                value.insert("stroke".into(), json!(width));
            }
            Value::Object(value)
        })
        .collect();
    object.insert("shapes".into(), Value::Array(shapes));
    let links = board
        .links
        .iter()
        .map(|link| {
            let mut value = serde_json::Map::from_iter([
                ("from".into(), json!(link.from.as_ref())),
                ("to".into(), json!(link.to.as_ref())),
            ]);
            if let Some(text) = &link.label {
                value.insert("text".into(), json!(text.as_ref()));
            }
            Value::Object(value)
        })
        .collect();
    object.insert("links".into(), Value::Array(links));
    Value::Object(object)
}

fn svg_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\'', "&apos;")
}

fn heatmap_color(level: &str) -> &'static str {
    match level {
        "2" => "#bfdbfe",
        "3" => "#93c5fd",
        "4" => "#60a5fa",
        "5" => "#2563eb",
        _ => "#e5e7eb",
    }
}

fn heatmap_svg(cells: &[Value]) -> String {
    let columns = (cells.len() as f64).sqrt().ceil().max(1.0) as usize;
    let rows = cells.len().div_ceil(columns).max(1);
    let cell_w = 320.0 / columns as f64;
    let cell_h = 180.0 / rows as f64;
    let body = cells
        .iter()
        .enumerate()
        .map(|(index, cell)| {
            let label = cell.get("label").and_then(Value::as_str).unwrap_or_default();
            let level = cell.get("level").and_then(Value::as_str).unwrap_or_default();
            let value = cell.get("value").map(Value::to_string).unwrap_or_default();
            let x = index % columns;
            let y = index / columns;
            format!(
                r##"<g data-level="{level}"><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><text x="{}" y="{}" fill="#111827" font-size="10">{}</text><text x="{}" y="{}" fill="#111827" font-size="9">{}</text></g>"##,
                x as f64 * cell_w,
                y as f64 * cell_h,
                cell_w,
                cell_h,
                heatmap_color(level),
                x as f64 * cell_w + 4.0,
                y as f64 * cell_h + 14.0,
                svg_escape(label),
                x as f64 * cell_w + 4.0,
                y as f64 * cell_h + 27.0,
                svg_escape(&value),
            )
        })
        .collect::<String>();
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="540" viewBox="0 0 320 180">{body}</svg>"#
    )
}

fn market_heatmap_color(level: &str) -> &'static str {
    match level {
        "4" | "5" => "#86efac",
        "2" => "#fca5a5",
        _ => "#e5e7eb",
    }
}

fn market_heatmap_svg(items: &[Value]) -> String {
    let mut column = 0usize;
    let mut row = 0usize;
    let body = items
        .iter()
        .map(|item| {
            let span = item
                .get("span")
                .and_then(Value::as_str)
                .and_then(|span| span.parse::<usize>().ok())
                .filter(|span| (2..=5).contains(span))
                .unwrap_or(2);
            if column + span > 12 {
                column = 0;
                row += 1;
            }
            let x = column as f64 * (320.0 / 12.0);
            let y = row as f64 * 45.0;
            let width = span as f64 * (320.0 / 12.0);
            column += span;
            let label = item.get("label").and_then(Value::as_str).unwrap_or_default();
            let value = item.get("value").and_then(Value::as_str).unwrap_or_default();
            let level = item.get("level").and_then(Value::as_str).unwrap_or_default();
            format!(
                r##"<g data-level="{level}" data-span="{span}"><rect x="{x}" y="{y}" width="{width}" height="43" fill="{}"/><text x="{}" y="{}" fill="#111827" font-size="11">{}</text><text x="{}" y="{}" fill="#111827" font-size="10">{}</text></g>"##,
                market_heatmap_color(level),
                x + 4.0,
                y + 16.0,
                svg_escape(label),
                x + 4.0,
                y + 31.0,
                svg_escape(value),
            )
        })
        .collect::<String>();
    let height = ((row + 1) as f64 * 45.0).max(45.0);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="540" viewBox="0 0 320 {height}">{body}</svg>"#
    )
}

fn parse_points_y(raw: &str) -> Vec<f64> {
    raw.split_whitespace()
        .filter_map(|pair| pair.split_once(',')?.1.parse::<f64>().ok())
        .map(clamp_chart)
        .collect()
}

fn parse_candles(node: &ScreenNode) -> Vec<Candle> {
    let mut out = Vec::new();
    let base_sec = Timestamp::from_second(1_760_000_000).unwrap_or(Timestamp::UNIX_EPOCH);
    if let Some(arr) = node.props.get("candles").and_then(Value::as_array) {
        for (idx, c) in arr.iter().enumerate() {
            let open = c
                .get("open")
                .and_then(value_to_f64)
                .map(|v| finite_or(v, 100.0))
                .unwrap_or(100.0);
            let close = c
                .get("close")
                .and_then(value_to_f64)
                .map(|v| finite_or(v, open))
                .unwrap_or_else(|| {
                    let body = c
                        .get("bodyHeight")
                        .and_then(value_to_f64)
                        .map(|v| finite_or(v, 2.0).abs())
                        .unwrap_or(2.0);
                    if c.get("direction").and_then(Value::as_str) == Some("down") {
                        open - body
                    } else {
                        open + body
                    }
                });
            let raw_hi = c
                .get("high")
                .and_then(value_to_f64)
                .map(|v| finite_or(v, open.max(close)))
                .unwrap_or_else(|| open.max(close));
            let raw_lo = c
                .get("low")
                .and_then(value_to_f64)
                .map(|v| finite_or(v, open.min(close)))
                .unwrap_or_else(|| open.min(close));
            let high = open.max(close).max(raw_hi).max(raw_lo);
            let low = open.min(close).min(raw_hi).min(raw_lo);
            let vol = c
                .get("volume")
                .and_then(value_to_f64)
                .map(|v| finite_or(v, 100.0).max(0.0))
                .unwrap_or(100.0);
            let time = Timestamp::from_second(base_sec.as_second() + idx as i64 * 86_400)
                .unwrap_or(base_sec);
            out.push(Candle::new(time, (open, high, low, close), vol));
        }
    }
    if out.len() < 2 {
        let existing = out.len() as i64;
        for offset in existing..4 {
            let base_p = 100.0 + offset as f64 * 2.5;
            let time =
                Timestamp::from_second(base_sec.as_second() + offset * 86_400).unwrap_or(base_sec);
            out.push(Candle::new(
                time,
                (base_p, base_p + 4.0, base_p - 3.0, base_p + 1.5),
                1_000.0,
            ));
        }
    }
    out
}

fn parse_book_sides(node: &ScreenNode) -> (Vec<(f64, f64)>, Vec<(f64, f64)>) {
    let parse_side = |key: &str| -> Vec<(f64, f64)> {
        node.props
            .get(key)
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|row| {
                        let cells = row.get("cells").and_then(Value::as_array)?;
                        let p = cells.first().and_then(value_to_f64)?;
                        let sz = cells.get(1).and_then(value_to_f64)?;
                        if p.is_finite() && p > 0.0 && sz.is_finite() && sz > 0.0 {
                            Some((p, sz))
                        } else {
                            None
                        }
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut bids = parse_side("bids");
    let mut asks = parse_side("asks");
    if bids.is_empty() {
        bids = vec![(187.20, 320.0), (187.15, 415.0), (187.10, 620.0)];
    }
    if asks.is_empty() {
        asks = vec![(187.30, 280.0), (187.35, 370.0), (187.40, 540.0)];
    }
    (bids, asks)
}

fn multi_chart_node(node: &ScreenNode, chart: &Value, index: usize) -> ScreenNode {
    let label = chart
        .get("label")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let mut chart_node = node.clone();
    chart_node.id = format!("{}-chart-{index}", node.id);
    chart_node.node_type = "charts/LineChart".into();
    chart_node.props.clear();
    chart_node.props.insert(
        "points".into(),
        chart.get("points").cloned().unwrap_or_default(),
    );
    chart_node.props.insert(
        "viewBox".into(),
        chart.get("viewBox").cloned().unwrap_or_default(),
    );
    chart_node
        .props
        .insert("caption".into(), Value::String(label.clone()));
    chart_node
        .props
        .insert("ariaLabel".into(), Value::String(label));
    chart_node
}

fn safe_latlon(lat: f64, lon: f64) -> LatLon {
    LatLon::new(
        finite_or(lat, 0.0).clamp(-90.0, 90.0),
        finite_or(lon, 0.0).clamp(-180.0, 180.0),
    )
}

fn parse_map_viewport(node: &ScreenNode) -> MapViewport {
    let center_obj = node.props.get("center").and_then(Value::as_object);
    let lat = center_obj
        .and_then(|c| c.get("latitude"))
        .and_then(value_to_f64)
        .unwrap_or(25.0);
    let lon = center_obj
        .and_then(|c| c.get("longitude"))
        .and_then(value_to_f64)
        .unwrap_or(10.0);
    let zoom = prop_f64(node, "zoom")
        .map(|z| finite_or(z, 2.0).clamp(MapViewport::ZOOMS.0, MapViewport::ZOOMS.1))
        .unwrap_or(2.0);
    MapViewport::new(safe_latlon(lat, lon), zoom)
}

fn base_map_view(node: &ScreenNode, eid: &SharedString) -> MapView {
    let mut map = MapView::new(gpui::ElementId::from(eid.clone()), parse_map_viewport(node));
    if let Some(attr) = prop_str(node, "attribution").filter(|s| !s.trim().is_empty()) {
        map = map.attribution(attr);
    }
    map
}

fn is_iso_alpha2(code: &str) -> bool {
    const CODES: &[&str] = &[
        "AD", "AE", "AF", "AG", "AI", "AL", "AM", "AO", "AQ", "AR", "AS", "AT", "AU", "AW", "AX",
        "AZ", "BA", "BB", "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BL", "BM", "BN", "BO", "BQ",
        "BR", "BS", "BT", "BV", "BW", "BY", "BZ", "CA", "CC", "CD", "CF", "CG", "CH", "CI", "CK",
        "CL", "CM", "CN", "CO", "CR", "CU", "CV", "CW", "CX", "CY", "CZ", "DE", "DJ", "DK", "DM",
        "DO", "DZ", "EC", "EE", "EG", "EH", "ER", "ES", "ET", "FI", "FJ", "FK", "FM", "FO", "FR",
        "GA", "GB", "GD", "GE", "GF", "GG", "GH", "GI", "GL", "GM", "GN", "GP", "GQ", "GR", "GS",
        "GT", "GU", "GW", "GY", "HK", "HM", "HN", "HR", "HT", "HU", "ID", "IE", "IL", "IM", "IN",
        "IO", "IQ", "IR", "IS", "IT", "JE", "JM", "JO", "JP", "KE", "KG", "KH", "KI", "KM", "KN",
        "KP", "KR", "KW", "KY", "KZ", "LA", "LB", "LC", "LI", "LK", "LR", "LS", "LT", "LU", "LV",
        "LY", "MA", "MC", "MD", "ME", "MF", "MG", "MH", "MK", "ML", "MM", "MN", "MO", "MP", "MQ",
        "MR", "MS", "MT", "MU", "MV", "MW", "MX", "MY", "MZ", "NA", "NC", "NE", "NF", "NG", "NI",
        "NL", "NO", "NP", "NR", "NU", "NZ", "OM", "PA", "PE", "PF", "PG", "PH", "PK", "PL", "PM",
        "PN", "PR", "PS", "PT", "PW", "PY", "QA", "RE", "RO", "RS", "RU", "RW", "SA", "SB", "SC",
        "SD", "SE", "SG", "SH", "SI", "SJ", "SK", "SL", "SM", "SN", "SO", "SR", "SS", "ST", "SV",
        "SX", "SY", "SZ", "TC", "TD", "TF", "TG", "TH", "TJ", "TK", "TL", "TM", "TN", "TO", "TR",
        "TT", "TV", "TW", "TZ", "UA", "UG", "UM", "US", "UY", "UZ", "VA", "VC", "VE", "VG", "VI",
        "VN", "VU", "WF", "WS", "XK", "YE", "YT", "ZA", "ZM", "ZW",
    ];
    CODES.binary_search(&code).is_ok()
}

fn image_source(raw: &str) -> ImageSource {
    if raw.starts_with("http://") || raw.starts_with("https://") {
        SharedUri::from(raw.to_owned()).into()
    } else {
        Path::new(raw).into()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::{Image, ImageFormat, SvgRenderer};
    use serde_json::json;

    use crate::dashboard::ScreenNode;

    use super::{heatmap_svg, market_heatmap_svg, multi_chart_node};

    #[test]
    fn heatmap_svg_keeps_labels_levels_and_entries_past_the_former_400_item_cap() {
        let cells: Vec<_> = (0..401)
            .map(|value| json!({"label": format!("cell-{value}"), "level": "5", "value": value}))
            .collect();
        let svg = heatmap_svg(&cells);

        assert_eq!(svg.matches("data-level=\"5\"").count(), 401);
        assert!(svg.contains("cell-400"));
        assert!(svg.contains(">400</text>"));
    }

    #[test]
    fn multi_chart_node_preserves_declared_points_viewbox_and_label() {
        let parent: ScreenNode =
            serde_json::from_value(json!({"id": "multi", "type": "finance/MultiChartLayout"}))
                .unwrap();
        let chart = json!({"label": "ACME", "points": "0,90 320,40", "viewBox": "0 0 320 120"});
        let node = multi_chart_node(&parent, &chart, 4);

        assert_eq!(node.id, "multi-chart-4");
        assert_eq!(node.props["points"], "0,90 320,40");
        assert_eq!(node.props["viewBox"], "0 0 320 120");
        assert_eq!(node.props["caption"], "ACME");
    }

    #[test]
    fn market_heatmap_svg_uses_caller_level_span_label_and_value() {
        let svg = market_heatmap_svg(&[
            json!({"label": "ACME", "value": "+1.84%", "level": "5", "span": "5"}),
        ]);

        assert!(svg.contains("data-level=\"5\" data-span=\"5\""));
        assert!(svg.contains("fill=\"#86efac\""));
        assert!(svg.contains("ACME"));
        assert!(svg.contains("+1.84%"));
    }

    #[test]
    fn declared_heatmap_svg_documents_decode_with_the_native_renderer() {
        for svg in [
            heatmap_svg(&[json!({"label": "A", "level": "5", "value": 42})]),
            market_heatmap_svg(&[
                json!({"label": "ACME", "value": "+1.84%", "level": "5", "span": "5"}),
            ]),
        ] {
            Image::from_bytes(ImageFormat::Svg, svg.into_bytes())
                .to_image_data(SvgRenderer::new(Arc::new(())))
                .expect("declared heatmap SVG must decode with the native renderer");
        }
    }
}

mod calendar;
use calendar::{
    render_agenda, render_availability, render_calendar_days, render_calendar_month,
    render_event_card, render_event_editor, render_event_popover, render_year_view,
};
mod canvas;
use canvas::{
    render_color_panel, render_constraints_editor, render_flow_chart, render_infinite_canvas,
    render_layer_panel, render_mind_map, render_tool_palette, render_whiteboard,
};
mod charts;
use charts::{
    render_gantt_chart, render_heatmap_chart, render_network_graph, render_realtime_chart,
    render_sankey_chart, render_svg_chart, render_treemap,
};
mod finance;
use finance::{
    render_candlestick, render_currency_converter, render_depth_chart, render_dividend_table,
    render_economic_calendar, render_leverage_slider, render_market_heatmap,
    render_market_overview, render_multi_chart, render_option_chain, render_order_book,
    render_order_entry, render_portfolio_summary, render_position_table, render_renko_chart,
    render_screener, render_time_and_sales, render_trading_session_clock, render_watchlist,
};
mod maps;
use maps::{
    render_changelog, render_choropleth, render_dashboard_grid, render_gallery, render_geo_heatmap,
    render_location_picker, render_route_line, render_watermark,
};
