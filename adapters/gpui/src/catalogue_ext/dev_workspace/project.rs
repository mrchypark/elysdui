use super::*;

pub(super) fn render_database_view(
    node: &ScreenNode,
    eid: &SharedString,
    disabled: bool,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let today = parse_date(prop_str(node, "today").as_deref()).unwrap_or_else(default_date);
    let mut seen = HashSet::new();
    let tasks: Vec<Task> = node
        .props
        .get("items")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, item)| {
                    let t = parse_task(item, ix);
                    seen.insert(t.key.to_string()).then_some(t)
                })
                .collect()
        })
        .unwrap_or_default();
    let (v1, v2) = (view.clone(), view.clone());
    let (nid1, nid2) = (node.id.clone(), node.id.clone());
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());
    DatabaseView::new(gpui::ElementId::from(eid.clone()), tasks)
        .today(today)
        .disabled(disabled)
        .on_open(move |k, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "open": k.as_ref() }),
                cx,
            );
        })
        .on_status(move |k, status, _, cx| {
            emit_event(
                &v2,
                &nid2,
                &nt2,
                "ely:action",
                json!({ "task": k.as_ref(), "status": status.words() }),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_gantt_chart(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let today = parse_date(prop_str(node, "today").as_deref()).unwrap_or_else(default_date);
    let mut chart = GanttChart::new(eid.clone()).today(today);
    let items = node
        .props
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if items.is_empty() {
        let d1 = default_date();
        let d2 = jiff::civil::date(2026, 10, 20);
        chart = chart.task(GanttTask::new("Task 1", d1, d2).done(0.5));
        return chart.into_any_element();
    }
    for (ix, item) in items.iter().enumerate() {
        let name = json_str(item, "label")
            .or_else(|| json_str(item, "title"))
            .unwrap_or_else(|| format!("Task {}", ix + 1));
        let start = parse_date(json_str(item, "start").as_deref()).unwrap_or(today);
        let raw_end = parse_date(json_str(item, "end").as_deref()).unwrap_or(start);
        // GanttTask::new asserts end >= start.
        let end = if raw_end >= start { raw_end } else { start };
        let raw_done = item
            .get("progress")
            .and_then(value_to_f64)
            .filter(|f| f.is_finite())
            .unwrap_or(0.0);
        let share = if raw_done > 1.0 {
            (raw_done / 100.0).clamp(0.0, 1.0)
        } else {
            raw_done.clamp(0.0, 1.0)
        } as f32;
        let mut task = GanttTask::new(name, start, end).done(share);
        if let Some(after) = item.get("after").and_then(Value::as_array) {
            for dep in after {
                if let Some(dep_ix) = dep.as_u64().map(|n| n as usize)
                    && dep_ix < ix
                {
                    task = task.after(dep_ix);
                }
            }
        }
        chart = chart.task(task);
    }
    chart.into_any_element()
}

pub(super) fn render_label_manager(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let mut seen_keys = HashSet::new();
    let mut seen_names = HashSet::new();
    let labels: Vec<Label> = node
        .props
        .get("items")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, item)| {
                    let name = json_str(item, "label")
                        .or_else(|| json_str(item, "name"))
                        .unwrap_or_else(|| format!("Label {}", ix + 1));
                    let trimmed = name.trim();
                    if trimmed.is_empty() {
                        return None;
                    }
                    let lower = trimmed.to_ascii_lowercase();
                    let key = json_str(item, "value")
                        .or_else(|| json_str(item, "key"))
                        .filter(|k| !k.is_empty())
                        .unwrap_or_else(|| format!("lbl-{ix}"));
                    // LabelManager::new asserts unique keys and unique non-blank case-insensitive names.
                    if !seen_keys.insert(key.clone()) || !seen_names.insert(lower) {
                        return None;
                    }
                    let hue = item.get("hue").and_then(Value::as_u64).unwrap_or(0) as usize;
                    Some(Label::new(key, trimmed.to_owned(), hue))
                })
                .collect()
        })
        .unwrap_or_default();
    let (v1, v2, v3, v4) = (view.clone(), view.clone(), view.clone(), view.clone());
    let (nid1, nid2, nid3, nid4) = (
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
        node.id.clone(),
    );
    let (nt1, nt2, nt3, nt4) = (
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
    );
    LabelManager::new(gpui::ElementId::from(eid.clone()), labels)
        .disabled(disabled)
        .on_rename(move |k, name, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "rename": k.as_ref(), "name": name.as_ref() }),
                cx,
            );
        })
        .on_recolor(move |k, hue, _, cx| {
            emit_event(
                &v2,
                &nid2,
                &nt2,
                "ely:action",
                json!({ "recolor": k.as_ref(), "hue": hue }),
                cx,
            );
        })
        .on_delete(move |k, _, cx| {
            emit_event(
                &v3,
                &nid3,
                &nt3,
                "ely:action",
                json!({ "delete": k.as_ref() }),
                cx,
            );
        })
        .on_create(move |name, _, cx| {
            emit_event(
                &v4,
                &nid4,
                &nt4,
                "ely:action",
                json!({ "create": name.as_ref() }),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_milestone_progress(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let fallback_today = parse_date(prop_str(node, "due").as_deref()).unwrap_or_else(default_date);
    if let Some(items) = node.props.get("items").and_then(Value::as_array)
        && !items.is_empty()
    {
        let mut stack = v_stack().gap_3();
        for (ix, item) in items.iter().enumerate() {
            let name = json_str(item, "title")
                .or_else(|| json_str(item, "label"))
                .unwrap_or_else(|| format!("Milestone {}", ix + 1));
            let start = parse_date(json_str(item, "start").as_deref()).unwrap_or(fallback_today);
            let raw_target = parse_date(json_str(item, "end").as_deref()).unwrap_or(start);
            let target = if raw_target >= start {
                raw_target
            } else {
                start
            };
            let done = item.get("completed").and_then(Value::as_u64).unwrap_or(0) as usize;
            let total = item
                .get("total")
                .and_then(Value::as_u64)
                .unwrap_or(done.max(1) as u64)
                .max(1) as usize;
            let today = parse_date(json_str(item, "today").as_deref()).unwrap_or(fallback_today);
            stack = stack.child(
                MilestoneProgress::new(
                    SharedString::from(format!("{eid}-ms-{ix}")),
                    name,
                    (start, target),
                    (done, total),
                )
                .today(today),
            );
        }
        return stack.into_any_element();
    }
    let name = non_empty_or(&best_title(node), "Milestone");
    let start = parse_date(prop_str(node, "start").as_deref()).unwrap_or(fallback_today);
    let raw_target = parse_date(prop_str(node, "end").as_deref()).unwrap_or(start);
    let target = if raw_target >= start {
        raw_target
    } else {
        start
    };
    let progress = prop_f64(node, "progress")
        .filter(|f| f.is_finite())
        .unwrap_or(0.0)
        .clamp(0.0, 100.0) as usize;
    MilestoneProgress::new(
        gpui::ElementId::from(eid.clone()),
        name,
        (start, target),
        (progress, 100),
    )
    .today(fallback_today)
    .into_any_element()
}

pub(super) fn render_pomodoro_timer(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let focus = node
        .props
        .get("focusMinutes")
        .and_then(Value::as_u64)
        .unwrap_or(25)
        .max(1);
    let short = node
        .props
        .get("shortBreakMinutes")
        .and_then(Value::as_u64)
        .unwrap_or(5)
        .max(1);
    let long = node
        .props
        .get("longBreakMinutes")
        .and_then(Value::as_u64)
        .unwrap_or(15)
        .max(1);
    let rounds = node
        .props
        .get("rounds")
        .and_then(Value::as_u64)
        .unwrap_or(4)
        .clamp(1, u8::MAX as u64) as u8;
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    PomodoroTimer::new(eid.clone())
        .minutes(focus, short, long)
        .rounds(rounds)
        .disabled(disabled)
        .on_phase(move |phase, _, cx| {
            emit_event(&v, &nid, &ntype, "ely:action", json!(phase.words()), cx);
        })
        .into_any_element()
}

pub(super) fn render_status_select(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let current = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| prop_str(node, "status"))
        .or_else(|| prop_str(node, "value"));
    let status = parse_project_status(current.as_deref());
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    StatusSelect::new(gpui::ElementId::from(eid.clone()), status)
        .on_change(move |next, _, cx| {
            emit_event(&v, &sk, &ntype, "change", json!(next.words()), cx);
        })
        .into_any_element()
}

pub(super) fn render_task_detail_panel(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let mut task = Task::new(
        prop_str(node, "value")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| node.id.clone()),
        non_empty_or(&best_title(node), "Task"),
    )
    .status(parse_project_status(prop_str(node, "status").as_deref()))
    .priority(parse_project_priority(
        prop_str(node, "priority").as_deref(),
    ));
    if let Some(issue) = prop_str(node, "issue").and_then(|s| parse_issue_id(&s)) {
        task = task.issue(issue);
    }
    if let Some(due) = parse_date(prop_str(node, "due").as_deref()) {
        task = task.due(due);
    }
    if let Some(person) = parse_person_opt(
        prop_str(node, "assignee"),
        prop_str(node, "assigneeValue"),
        0,
    ) {
        task = task.assignee(person);
    }
    if let Some(labels) = node.props.get("labels").and_then(Value::as_array) {
        for (ix, l) in labels.iter().enumerate() {
            let name = json_str(l, "label").unwrap_or_else(|| format!("Label {ix}"));
            let hue = l.get("hue").and_then(Value::as_u64).unwrap_or(0) as usize;
            task = task.label(Label::new(format!("lbl-{ix}"), name, hue));
        }
    }

    let mut seen_people = HashSet::new();
    let people: Vec<Person> = node
        .props
        .get("assignees")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, p)| {
                    let name = json_str(p, "label")
                        .or_else(|| json_str(p, "name"))
                        .unwrap_or_else(|| format!("Member {}", ix + 1));
                    let key = json_str(p, "value")
                        .or_else(|| json_str(p, "key"))
                        .filter(|k| !k.trim().is_empty())
                        .unwrap_or_else(|| format!("person-{ix}"));
                    seen_people
                        .insert(key.clone())
                        .then(|| Person::new(key, name))
                })
                .collect()
        })
        .unwrap_or_default();

    let steps: Vec<(String, bool)> = node
        .props
        .get("items")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, s)| {
                    (
                        json_str(s, "label").unwrap_or_else(|| format!("Step {}", ix + 1)),
                        s.get("done").and_then(Value::as_bool).unwrap_or(false),
                    )
                })
                .collect()
        })
        .unwrap_or_default();

    let mut panel = TaskDetailPanel::new(gpui::ElementId::from(eid.clone()), task, people)
        .steps(steps)
        .disabled(disabled);
    if let Some(notes) = prop_str(node, "notes").filter(|s| !s.is_empty()) {
        panel = panel.notes(notes);
    }
    let (v1, v2, v3, v4) = (view.clone(), view.clone(), view.clone(), view.clone());
    let sk = state_key.to_owned();
    let (nid2, nid3, nid4) = (node.id.clone(), node.id.clone(), node.id.clone());
    let (nt1, nt2, nt3, nt4) = (
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
    );
    panel
        .on_change(move |t, _, cx| {
            emit_event(
                &v1,
                &sk,
                &nt1,
                "change",
                json!({ "title": t.title.as_ref(), "status": t.status.words() }),
                cx,
            );
        })
        .on_close(move |_, cx| {
            emit_event(&v2, &nid2, &nt2, "ely:action", json!("close"), cx);
        })
        .on_step(move |ix, done, _, cx| {
            emit_event(
                &v3,
                &nid3,
                &nt3,
                "ely:action",
                json!({ "step": ix, "done": done }),
                cx,
            );
        })
        .on_add_step(move |text, _, cx| {
            emit_event(
                &v4,
                &nid4,
                &nt4,
                "ely:action",
                json!({ "addStep": text.as_ref() }),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_task_item(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let today = parse_date(prop_str(node, "due").as_deref()).unwrap_or_else(default_date);
    let disabled = prop_disabled(node);
    if let Some(items) = node.props.get("items").and_then(Value::as_array)
        && !items.is_empty()
    {
        let mut list = v_stack().gap_1();
        for (ix, item) in items.iter().enumerate() {
            let task = parse_task(item, ix);
            let tkey = task.key.to_string();
            let v = view.clone();
            let ntype = node.node_type.clone();
            list = list.child(
                TaskItem::new(SharedString::from(format!("{eid}-task-{ix}")), task)
                    .today(today)
                    .disabled(disabled)
                    .on_toggle(move |done, _, cx| {
                        if !disabled {
                            emit_event(&v, &tkey, &ntype, "change", json!(done), cx);
                        }
                    }),
            );
        }
        return list.into_any_element();
    }
    let task = Task::new(node.id.clone(), non_empty_or(&best_title(node), "Task"))
        .status(parse_project_status(prop_str(node, "status").as_deref()))
        .priority(parse_project_priority(
            prop_str(node, "priority").as_deref(),
        ));
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    TaskItem::new(gpui::ElementId::from(eid.clone()), task)
        .today(today)
        .disabled(disabled)
        .on_toggle(move |done, _, cx| {
            if !disabled {
                emit_event(&v, &sk, &ntype, "change", json!(done), cx);
            }
        })
        .into_any_element()
}

pub(super) fn render_time_tracker(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let entries: Vec<TimeEntry> = node
        .props
        .get("entries")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, e)| {
                    let secs = e.get("seconds").and_then(Value::as_u64).unwrap_or(0);
                    TimeEntry::new(
                        format!("entry-{ix}"),
                        json_str(e, "label").unwrap_or_else(|| format!("Task {}", ix + 1)),
                        Duration::from_secs(secs),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let mut tracker =
        TimeTracker::new(gpui::ElementId::from(eid.clone()), entries).disabled(disabled);
    if let Some(running_task) = prop_str(node, "task").filter(|s| !s.is_empty()) {
        tracker = tracker.running(running_task, Instant::now());
    }
    let (v1, v2) = (view.clone(), view.clone());
    let (nid1, nid2) = (node.id.clone(), node.id.clone());
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());
    tracker
        .on_start(move |task, _, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "start": task.as_ref() }),
                cx,
            );
        })
        .on_stop(move |_, _, cx| {
            emit_event(&v2, &nid2, &nt2, "ely:action", json!("stop"), cx);
        })
        .into_any_element()
}

pub(super) fn render_workload_view(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let unit = prop_str(node, "unit").unwrap_or_else(|| "pts".into());
    let mut seen = HashSet::new();
    let loads: Vec<Load> = node
        .props
        .get("items")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(ix, item)| {
                    let name = json_str(item, "label")
                        .or_else(|| json_str(item, "name"))
                        .unwrap_or_else(|| format!("Member {}", ix + 1));
                    let key = json_str(item, "id")
                        .or_else(|| json_str(item, "key"))
                        .filter(|k| !k.trim().is_empty())
                        .unwrap_or_else(|| format!("wl-{ix}"));
                    if !seen.insert(key.clone()) {
                        return None;
                    }
                    let assigned = item
                        .get("value")
                        .and_then(value_to_f64)
                        .filter(|f| f.is_finite() && *f >= 0.0)
                        .unwrap_or(0.0) as f32;
                    let capacity = item
                        .get("capacity")
                        .and_then(value_to_f64)
                        .filter(|f| f.is_finite() && *f > 0.0)
                        .unwrap_or(10.0) as f32;
                    Some(Load::new(Person::new(key, name), assigned, capacity))
                })
                .collect()
        })
        .unwrap_or_default();
    WorkloadView::new(gpui::ElementId::from(eid.clone()), loads, unit).into_any_element()
}
