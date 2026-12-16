use super::*;

pub(super) fn render_agenda(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let base = prop_str(node, "date")
        .as_deref()
        .and_then(parse_date)
        .unwrap_or_else(|| date(2026, 10, 13));
    let events = parse_calendar_events(node, base);
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    let disabled = prop_disabled(node);
    AgendaView::new(gpui::ElementId::from(eid.clone()), base, 14, events)
        .zone(TimeZone::UTC)
        .today(base)
        .disabled(disabled)
        .on_event(move |key, _, cx| {
            emit_action(&v, &nid, &ntype, "ely:action", json!(key.to_string()), cx);
        })
        .into_any_element()
}

pub(super) fn render_availability(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let mut seen_days = HashSet::new();
    let mut days: Vec<Date> = node
        .props
        .get("days")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|d| d.get("date").and_then(Value::as_str).and_then(parse_date))
                .filter(|d| seen_days.insert(*d))
                .collect()
        })
        .unwrap_or_default();
    if days.is_empty() {
        days = vec![date(2026, 10, 14), date(2026, 10, 15), date(2026, 10, 16)];
    }
    let min_day = days
        .iter()
        .copied()
        .min()
        .unwrap_or_else(|| date(2026, 10, 14));
    let now = ts_at(min_day, 0, 0, 0);
    let mut picker = AvailabilityPicker::new(gpui::ElementId::from(eid.clone()), days)
        .zone(TimeZone::UTC)
        .now(now)
        .hours(9, 17)
        .length(30)
        .disabled(prop_disabled(node));
    if let Some(sel) = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .and_then(|s| parse_timestamp(s, min_day))
    {
        picker = picker.selected(sel);
    }
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    picker
        .on_pick(move |ts, _, cx| {
            emit_change(&v, &sk, &ntype, json!(ts.to_string()), cx);
        })
        .into_any_element()
}

pub(super) fn render_calendar_days<const DAYS: usize>(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let day = prop_str(node, "date")
        .as_deref()
        .and_then(parse_date)
        .unwrap_or_else(|| date(2026, 10, 13));
    let today = prop_str(node, "today")
        .as_deref()
        .and_then(parse_date)
        .unwrap_or(day);
    let events = parse_calendar_events(node, day);
    let zone = event_editor_zone(node);
    let now = prop_str(node, "now")
        .and_then(|s| calendar_time(&s, today, &zone))
        .or_else(|| calendar_time("10:00", today, &zone))
        .unwrap_or_else(|| ts_at(today, 10, 0, 0));
    let overlay = prop_str(node, "overlayTimezone")
        .and_then(|name| TimeZone::get(&name).ok())
        .map(ely_gpui_component::calendar::TimezoneOverlay::new);
    let v1 = view.clone();
    let nid = node.id.clone();
    let nt1 = node.node_type.clone();
    let v2 = view.clone();
    let sk = state_key.to_owned();
    let nt2 = node.node_type.clone();
    let v3 = view.clone();
    let nid3 = node.id.clone();
    let nt3 = node.node_type.clone();
    let v4 = view.clone();
    let nid4 = node.id.clone();
    let nt4 = node.node_type.clone();
    let mut cal = ely_gpui_component::calendar::CalendarDays::<DAYS>::new(
        gpui::ElementId::from(eid.clone()),
        day,
        events,
    )
    .zone(zone)
    .now(now)
    .disabled(prop_disabled(node))
    .on_event(move |key, _, cx| {
        emit_action(&v1, &nid, &nt1, "click", json!(key.to_string()), cx);
    })
    .on_step(move |next_day, _, cx| {
        emit_change(&v2, &sk, &nt2, json!(next_day.to_string()), cx);
    })
    .on_create(move |start, end, _, cx| {
        emit_action(
            &v3,
            &nid3,
            &nt3,
            "ely:action",
            json!({"action": "create", "start": start.to_string(), "end": end.to_string()}),
            cx,
        );
    })
    .on_resize(move |key, end, _, cx| {
        emit_action(
            &v4,
            &nid4,
            &nt4,
            "ely:action",
            json!({"action": "resize", "key": key.as_ref(), "end": end.to_string()}),
            cx,
        );
    });
    if let Some(overlay) = overlay {
        cal = cal.overlay(overlay);
    }
    div().w_full().h(px(380.0)).child(cal).into_any_element()
}

pub(super) fn render_calendar_month(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let month = prop_str(node, "date")
        .as_deref()
        .and_then(parse_date)
        .unwrap_or_else(|| date(2026, 10, 13));
    let today = prop_str(node, "today")
        .as_deref()
        .and_then(parse_date)
        .unwrap_or(month);
    let events = parse_calendar_events(node, month);
    let v1 = view.clone();
    let sk = state_key.to_owned();
    let nt1 = node.node_type.clone();
    let v2 = view.clone();
    let nid = node.id.clone();
    let nt2 = node.node_type.clone();
    CalendarMonthView::new(gpui::ElementId::from(eid.clone()), month, events)
        .today(today)
        .zone(TimeZone::UTC)
        .disabled(prop_disabled(node))
        .on_day(move |d, _, cx| {
            emit_change(&v1, &sk, &nt1, json!(d.to_string()), cx);
        })
        .on_event(move |k, _, cx| {
            emit_action(&v2, &nid, &nt2, "click", json!(k.to_string()), cx);
        })
        .into_any_element()
}

pub(super) fn render_event_card(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let ev = build_single_event(node);
    let key = ev.key.to_string();
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    let card = EventCard::new(gpui::ElementId::from(eid.clone()), ev)
        .zone(TimeZone::UTC)
        .disabled(prop_disabled(node))
        .on_click(move |_, cx| {
            emit_action(&v, &nid, &ntype, "click", json!(key), cx);
        });
    div().w_full().h(px(64.0)).child(card).into_any_element()
}

pub(super) fn render_event_editor(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let zone = event_editor_zone(node);
    let disabled = prop_disabled(node);
    let (draft, invalid_start, invalid_end) = event_editor_draft(node, &zone);
    let mut editor = EventEditor::new(gpui::ElementId::from(eid.clone()), draft)
        .zone(zone.clone())
        .disabled(disabled)
        .invalid_dates(invalid_start, invalid_end);
    let change_view = view.clone();
    let change_key = state_key.to_owned();
    let change_type = node.node_type.clone();
    let change_zone = zone.clone();
    editor = editor.on_change(move |name, changed, cx| {
        emit_change(
            &change_view,
            &change_key,
            &change_type,
            event_editor_field_change(name, changed, &change_zone),
            cx,
        );
    });
    let v1 = view.clone();
    let nid = node.id.clone();
    let nt1 = node.node_type.clone();
    let save_zone = zone.clone();
    editor = editor.on_save_raw(move |saved, _, cx| {
        let values = event_editor_form_values(saved, &save_zone);
        let form_data = event_editor_form_data(&values);
        emit_action(
            &v1,
            &nid,
            &nt1,
            "ely:action",
            json!({"action": "save-event", "formData": form_data, "values": values}),
            cx,
        );
    });
    if prop_bool(node, "showCancel") {
        let v = view.clone();
        let nid = node.id.clone();
        let nt = node.node_type.clone();
        let cancel_zone = zone.clone();
        editor = editor.on_cancel(move |draft, _, cx| {
            let values = event_editor_form_values(draft, &cancel_zone);
            emit_action(&v, &nid, &nt, "ely:action", json!({"action": "cancel-event", "formData": event_editor_form_data(&values), "values": values}), cx);
        });
    }
    if prop_bool(node, "showDelete") {
        let v = view.clone();
        let nid = node.id.clone();
        let nt = node.node_type.clone();
        let delete_zone = zone.clone();
        editor = editor.on_delete(move |draft, _, cx| {
            let values = event_editor_form_values(draft, &delete_zone);
            emit_action(&v, &nid, &nt, "ely:action", json!({"action": "delete-event", "formData": event_editor_form_data(&values), "values": values}), cx);
        });
    }
    editor.into_any_element()
}

pub(super) fn render_event_popover(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let ev = build_single_event(node);
    let mut attendees = Vec::new();
    let mut seen_emails = HashSet::new();
    let mut has_organizer = false;
    if let Some(arr) = node.props.get("attendees").and_then(Value::as_array) {
        for (idx, item) in arr.iter().enumerate() {
            let name = item
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Guest")
                .to_owned();
            let mut email = item
                .get("email")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_owned();
            if email.is_empty() || !seen_emails.insert(email.clone()) {
                email = format!("guest-{idx}@example.com");
                seen_emails.insert(email.clone());
            }
            let answer = match item
                .get("answer")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str()
            {
                "going" => Answer::Going,
                "maybe" => Answer::Maybe,
                "declined" => Answer::Declined,
                _ => Answer::Waiting,
            };
            let mut guest = Attendee::new(name, email, answer);
            if item.get("organizer").and_then(Value::as_bool) == Some(true) && !has_organizer {
                guest = guest.organizer();
                has_organizer = true;
            }
            attendees.push(guest);
        }
    }
    let mut pop = EventPopover::new(gpui::ElementId::from(eid.clone()), ev)
        .zone(TimeZone::UTC)
        .attendees(attendees)
        .disabled(prop_disabled(node));
    if prop_bool(node, "showEdit") {
        let v = view.clone();
        let nid = node.id.clone();
        let nt = node.node_type.clone();
        pop = pop.on_edit(move |key, _, cx| {
            emit_action(
                &v,
                &nid,
                &nt,
                "ely:action",
                json!(format!("edit:{key}")),
                cx,
            );
        });
    }
    if prop_bool(node, "showDelete") {
        let v = view.clone();
        let nid = node.id.clone();
        let nt = node.node_type.clone();
        pop = pop.on_delete(move |key, _, cx| {
            emit_action(
                &v,
                &nid,
                &nt,
                "ely:action",
                json!(format!("delete:{key}")),
                cx,
            );
        });
    }
    pop.into_any_element()
}

pub(super) fn render_year_view(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let d = prop_str(node, "date")
        .as_deref()
        .and_then(parse_date)
        .unwrap_or_else(|| date(2026, 10, 13));
    let year = prop_str(node, "title")
        .and_then(|s| s.trim().parse::<i16>().ok())
        .unwrap_or_else(|| d.year())
        .clamp(-9998, 9998);
    let today = prop_str(node, "today")
        .as_deref()
        .and_then(parse_date)
        .unwrap_or(d);
    let events = parse_calendar_events(node, d);
    let v1 = view.clone();
    let sk = state_key.to_owned();
    let nt1 = node.node_type.clone();
    let v2 = view.clone();
    let nid = node.id.clone();
    let nt2 = node.node_type.clone();
    YearView::new(gpui::ElementId::from(eid.clone()), year, events)
        .today(today)
        .zone(TimeZone::UTC)
        .disabled(prop_disabled(node))
        .on_day(move |picked, _, cx| {
            emit_change(&v1, &sk, &nt1, json!(picked.to_string()), cx);
        })
        .on_year(move |yr, _, cx| {
            emit_action(&v2, &nid, &nt2, "ely:action", json!(yr), cx);
        })
        .into_any_element()
}
