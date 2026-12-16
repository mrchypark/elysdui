use super::*;

// ============================================================================
// editor
// ============================================================================

pub(super) fn render_code_action_menu(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let actions: Vec<CodeAction> = node
        .props
        .get("codeActions")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, a)| {
                    let cmd = json_str(a, "command")
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    let kind = if cmd.contains("refactor") {
                        ActionKind::Refactor
                    } else if cmd.contains("source") {
                        ActionKind::Source
                    } else {
                        ActionKind::QuickFix
                    };
                    let mut act = CodeAction::new(
                        json_str(a, "label").unwrap_or_else(|| format!("Action {}", ix + 1)),
                        kind,
                    );
                    if ix == 0 {
                        act = act.preferred();
                    }
                    act
                })
                .collect()
        })
        .unwrap_or_default();
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    let disabled = prop_disabled(node);
    CodeActionMenu::new(gpui::ElementId::from(eid.clone()), actions)
        .disabled(disabled)
        .on_pick(move |ix, _, cx| {
            emit_event(&v, &nid, &ntype, "ely:action", json!(ix), cx);
        })
        .into_any_element()
}

pub(super) fn render_code_editor(
    node: &ScreenNode,
    eid: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let text = node
        .props
        .get("lines")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|line| {
                    if let Some(t) = json_str(line, "text") {
                        t
                    } else if let Some(spans) = line.get("spans").and_then(Value::as_array) {
                        spans
                            .iter()
                            .filter_map(|s| json_str(s, "text"))
                            .collect::<String>()
                    } else {
                        String::new()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|s| !s.is_empty())
        .or_else(|| prop_str(node, "value"))
        .unwrap_or_default();
    let lang = prop_str(node, "language").unwrap_or_else(|| "Rust".into());
    let minimap = prop_bool(node, "minimap");
    let readonly = prop_bool(node, "readonly");
    let editor = window.use_keyed_state(
        SharedString::from(format!("{eid}-code-editor")),
        cx,
        |window, cx| {
            let mut ed = CodeEditor::new(text, window, cx).language(lang);
            if minimap {
                ed = ed.minimap();
            }
            if readonly {
                ed = ed.read_only();
            }
            ed
        },
    );
    sized_box(280., editor)
}

pub(super) fn render_completion_menu(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let items: Vec<CompletionItem> = node
        .props
        .get("candidates")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, c)| {
                    let mut item = CompletionItem::new(
                        json_str(c, "label").unwrap_or_else(|| format!("item_{ix}")),
                        SymbolKind::Function,
                    );
                    if let Some(detail) = json_str(c, "detail") {
                        item = item.detail(detail);
                    }
                    if let Some(docs) = json_str(c, "documentation") {
                        item = item.docs(docs);
                    }
                    item
                })
                .collect()
        })
        .unwrap_or_default();
    let typed = prop_str(node, "value").unwrap_or_default();
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    CompletionMenu::new(gpui::ElementId::from(eid.clone()), items)
        .typed(typed)
        .on_pick(move |item, _, cx| {
            emit_event(
                &v,
                &nid,
                &ntype,
                "ely:action",
                json!(item.label.as_ref()),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_cursor_position(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let (mut line, mut col) = (
        node.props.get("line").and_then(Value::as_u64).unwrap_or(1) as usize,
        node.props
            .get("column")
            .and_then(Value::as_u64)
            .unwrap_or(1) as usize,
    );
    if let Some(cursor) = prop_str(node, "cursor") {
        let nums: Vec<usize> = cursor
            .split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .filter_map(|p| p.parse::<usize>().ok())
            .collect();
        if let Some(&l) = nums.first() {
            line = l;
        }
        if let Some(&c) = nums.get(1) {
            col = c;
        }
    }
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    let disabled = prop_disabled(node);
    CursorPosition::new(gpui::ElementId::from(eid.clone()), line.max(1), col.max(1))
        .disabled(disabled)
        .on_click(move |_, cx| {
            emit_event(&v, &nid, &ntype, "click", json!("cursor"), cx);
        })
        .into_any_element()
}

pub(super) fn render_debug_console(
    node: &ScreenNode,
    eid: &SharedString,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let entries: Vec<ConsoleEntry> = node
        .props
        .get("consoleEntries")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|e| {
                    let text = json_str(e, "text").unwrap_or_default();
                    match json_str(e, "kind")
                        .unwrap_or_default()
                        .to_ascii_lowercase()
                        .as_str()
                    {
                        "input" => ConsoleEntry::Input(text.into()),
                        "value" => ConsoleEntry::Value(
                            text.into(),
                            json_str(e, "type").unwrap_or_default().into(),
                        ),
                        "error" => ConsoleEntry::Error(text.into()),
                        _ => ConsoleEntry::Output(text.into()),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let expr = prop_str(node, "expression").unwrap_or_default();
    let field = keyed_text_input(
        eid,
        "console-in",
        "Evaluate expression...",
        &expr,
        false,
        window,
        cx,
    );
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    sized_box(
        240.,
        DebugConsole::new(gpui::ElementId::from(eid.clone()), &field, entries).on_eval(
            move |cmd, _, cx| {
                emit_event(&v, &nid, &ntype, "ely:action", json!(cmd.as_ref()), cx);
            },
        ),
    )
}

pub(super) fn render_find_widget(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let query = prop_str(node, "query").unwrap_or_default();
    let find_field = keyed_text_input(eid, "find-in", "Find...", &query, disabled, window, cx);
    let total = node
        .props
        .get("lines")
        .and_then(Value::as_array)
        .map(|arr| arr.len())
        .unwrap_or(0);
    let current = (total > 0).then_some(0);
    let opts_state = window.use_keyed_state(
        SharedString::from(format!("{eid}-find-opts")),
        cx,
        |_, _| FindOptions::default(),
    );
    let opts = *opts_state.read(cx);
    let (v1, v2) = (view.clone(), view.clone());
    let sk = state_key.to_owned();
    let nid = node.id.clone();
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());
    FindWidget::new(
        gpui::ElementId::from(eid.clone()),
        &find_field,
        current,
        total,
    )
    .disabled(disabled)
    .options(opts)
    .on_options(move |next, _, cx| {
        opts_state.update(cx, |o, cx| {
            *o = next;
            cx.notify();
        });
        emit_event(
            &v1,
            &sk,
            &nt1,
            "change",
            json!({ "case": next.case, "word": next.word, "regex": next.regex }),
            cx,
        );
    })
    .on_step(move |forward, _, cx| {
        emit_event(
            &v2,
            &nid,
            &nt2,
            "ely:action",
            json!({ "forward": forward }),
            cx,
        );
    })
    .into_any_element()
}

pub(super) fn render_problems_panel(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let problems: Vec<Problem> = node
        .props
        .get("problems")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|p| Problem {
                    path: json_str(p, "file")
                        .or_else(|| json_str(p, "path"))
                        .unwrap_or_else(|| "src/main.rs".into())
                        .into(),
                    line: p.get("line").and_then(Value::as_u64).unwrap_or(1).max(1) as usize,
                    column: p.get("column").and_then(Value::as_u64).unwrap_or(1).max(1) as usize,
                    severity: parse_severity(json_str(p, "severity").as_deref()),
                    message: json_str(p, "message").unwrap_or_default().into(),
                    source: json_str(p, "source").map(Into::into),
                })
                .collect()
        })
        .unwrap_or_default();
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    ProblemsPanel::new(gpui::ElementId::from(eid.clone()), problems)
        .disabled(disabled)
        .on_open(move |p, _, cx| {
            emit_event(
                &v,
                &nid,
                &ntype,
                "ely:action",
                json!({ "path": p.path.as_ref(), "line": p.line }),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_search_panel(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let files: Vec<FileHits> = node
        .props
        .get("items")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, item)| FileHits {
                    path: json_str(item, "path")
                        .or_else(|| json_str(item, "label"))
                        .unwrap_or_else(|| format!("file_{ix}"))
                        .into(),
                    hits: vec![Hit {
                        line: item.get("line").and_then(Value::as_u64).unwrap_or(1).max(1) as usize,
                        text: json_str(item, "detail")
                            .or_else(|| json_str(item, "text"))
                            .unwrap_or_default()
                            .into(),
                        ranges: Vec::new(),
                    }],
                })
                .collect()
        })
        .unwrap_or_default();
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    SearchPanel::new(gpui::ElementId::from(eid.clone()), files)
        .on_open(move |path, line, _, cx| {
            emit_event(
                &v,
                &nid,
                &ntype,
                "ely:action",
                json!({ "path": path.as_ref(), "line": line }),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_settings_editor(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let initial = settings_values(node);
    let values = window.use_keyed_state(SharedString::from(format!("{eid}-values")), cx, |_, _| {
        initial
    });
    let filter = window.use_keyed_state(SharedString::from(format!("{eid}-filter")), cx, |_, _| {
        String::new()
    });
    let validation = window.use_keyed_state(
        SharedString::from(format!("{eid}-validation")),
        cx,
        |_, _| None::<String>,
    );
    let disabled = prop_disabled(node);
    let search = settings_search_input(
        eid,
        &filter,
        disabled,
        state_key,
        &node.node_type,
        view,
        window,
        cx,
    );
    let groups = settings_groups(node, values.read(cx), filter.read(cx));

    let section_state =
        window.use_keyed_state(SharedString::from(format!("{eid}-section")), cx, |_, _| {
            0usize
        });
    let section = if filter.read(cx).is_empty() {
        *section_state.read(cx)
    } else {
        groups
            .iter()
            .position(|(_, settings)| !settings.is_empty())
            .unwrap_or(0)
    };
    let section_view = view.clone();
    let section_key = state_key.to_owned();
    let section_type = node.node_type.clone();
    let value_state = values.clone();
    let editor = SettingsEditor::new(gpui::ElementId::from(eid.clone()), groups)
        .section(section)
        .disabled(disabled)
        .on_section(move |ix, _, cx| {
            section_state.update(cx, |s, cx| {
                *s = ix;
                cx.notify();
            });
            emit_event(
                &section_view,
                &section_key,
                &section_type,
                "change",
                json!({ "name": "settingsSection", "value": ix.to_string() }),
                cx,
            );
        })
        .on_change({
            let v = view.clone();
            let key = state_key.to_owned();
            let node_type = node.node_type.clone();
            let validation = validation.clone();
            move |k, val, _, cx| {
                let raw = val.json();
                let stored = raw.clone();
                value_state.update(cx, |values, cx| {
                    values.insert(k.to_string(), stored);
                    cx.notify();
                });
                validation.update(cx, |message, cx| {
                    *message = None;
                    cx.notify();
                });
                emit_event(
                    &v,
                    &key,
                    &node_type,
                    "change",
                    json!({ "name": k.as_ref(), "value": settings_change_value(&val) }),
                    cx,
                );
            }
        });
    let save_values = values.clone();
    let action = prop_str(node, "action").unwrap_or_else(|| "save-settings".into());
    let save_view = view.clone();
    let save_key = state_key.to_owned();
    let save_type = node.node_type.clone();
    let validation_state = validation.clone();
    let validation_node = node.clone();
    let save = Button::new(SharedString::from(format!("{eid}-save")), "Save settings")
        .debug_selector(|| "settings-editor-save".into())
        .primary()
        .disabled(disabled)
        .on_click(move |_, _, cx| {
            let values = save_values.read(cx);
            if let Some(message) = settings_validation(&validation_node, values) {
                validation_state.update(cx, |state, cx| {
                    *state = Some(message);
                    cx.notify();
                });
                return;
            }
            let form_data = settings_form_data(&validation_node, values);
            emit_event(
                &save_view,
                &save_key,
                &save_type,
                "ely:action",
                json!({ "action": action, "formData": form_data }),
                cx,
            );
        });
    let keybindings = node
        .props
        .get("keybindings")
        .and_then(Value::as_array)
        .map(|bindings| {
            div()
                .debug_selector(|| "settings-editor-keybindings".into())
                .flex()
                .flex_col()
                .gap_1()
                .children(bindings.iter().filter_map(|binding| {
                    let command = json_str(binding, "command")?;
                    let keys = json_str(binding, "keys").unwrap_or_default();
                    Some(div().flex().justify_between().child(command).child(keys))
                }))
        });
    let error = validation.read(cx).clone();
    v_stack()
        .gap_3()
        .child(
            div()
                .debug_selector(|| "settings-editor-search".into())
                .child(Input::new(&search)),
        )
        .child(editor)
        .when_some(error, |layout, error| {
            layout.child(
                div()
                    .id(eid.clone())
                    .debug_selector(|| "settings-editor-validation".into())
                    .role(gpui::Role::Alert)
                    .aria_label(error.clone())
                    .child(error),
            )
        })
        .child(save)
        .when_some(keybindings, |layout, keybindings| layout.child(keybindings))
        .into_any_element()
}

pub(super) fn render_welcome_page(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let title = prop_str(node, "welcomeTitle")
        .or_else(|| prop_str(node, "title"))
        .unwrap_or_else(|| "Ely Editor".into());
    let tagline = prop_str(node, "welcomeSubtitle")
        .or_else(|| prop_str(node, "description"))
        .unwrap_or_else(|| "Quiet tools for careful code.".into());
    let project_values: Vec<String> = node
        .props
        .get("projects")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|project| {
                    json_str(project, "path")
                        .or_else(|| json_str(project, "url"))
                        .unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default();
    let projects: Vec<Project> = node
        .props
        .get("projects")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, p)| Project {
                    name: json_str(p, "name").unwrap_or_default().into(),
                    path: json_str(p, "path")
                        .or_else(|| json_str(p, "detail"))
                        .unwrap_or_default()
                        .into(),
                    branch: json_str(p, "branch").map(Into::into),
                    opened: json_str(p, "opened").unwrap_or_default().into(),
                    pinned: p.get("pinned").and_then(Value::as_bool).unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default();
    let tasks: Vec<(String, String, Option<String>, Option<String>)> = node
        .props
        .get("tasks")
        .and_then(Value::as_array)
        .map(|tasks| {
            tasks
                .iter()
                .map(|task| {
                    (
                        json_str(task, "id").unwrap_or_default(),
                        json_str(task, "label").unwrap_or_default(),
                        json_str(task, "command"),
                        json_str(task, "status"),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let mut help: Vec<(String, String)> = node
        .props
        .get("help")
        .and_then(Value::as_array)
        .map(|help| {
            help.iter()
                .map(|item| {
                    (
                        json_str(item, "label").unwrap_or_default(),
                        json_str(item, "url").unwrap_or_default(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    if help.is_empty() {
        help = vec![
            (
                "Documentation".into(),
                prop_str(node, "helpURL").unwrap_or_else(|| "#help".into()),
            ),
            (
                "Keyboard shortcuts".into(),
                prop_str(node, "keyboardURL").unwrap_or_else(|| "#keyboard-shortcuts".into()),
            ),
        ];
    }
    let disabled = prop_disabled(node);
    let show = view_state
        .value(state_key)
        .and_then(Value::as_bool)
        .unwrap_or_else(|| {
            node.props
                .get("showAtStart")
                .and_then(Value::as_bool)
                .unwrap_or(true)
        });

    let v1 = view.clone();
    let v2 = view.clone();
    let v3 = view.clone();
    let v4 = view.clone();
    let (nid1, nid2, nid4) = (node.id.clone(), node.id.clone(), node.id.clone());
    let sk = state_key.to_owned();
    let (nt1, nt2, nt3, nt4) = (
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
    );

    let mut recent = RecentProjects::new(SharedString::from(format!("{eid}-recent")), projects);
    if !disabled {
        recent = recent.on_open(move |ix, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({ "action": "open-project", "value": project_values[ix] }),
                cx,
            );
        });
    }

    let action_ids = [
        "new-file",
        "open-folder",
        "clone-repository",
        "switch-project",
    ];
    let mut page = WelcomePage::new(gpui::ElementId::from(eid.clone()), title, tagline)
        .action(IconName::FilePlus, "New file", Some("cmd-n"))
        .action(IconName::FolderOpen, "Open folder", Some("cmd-o"))
        .action(IconName::GitBranch, "Clone repository", None)
        .action(IconName::FolderOpen, "Switch project…", None)
        .recent(recent)
        .show_at_start(show)
        .disabled(disabled)
        .on_show(move |next, _, cx| {
            emit_event(&v3, &sk, &nt3, "change", json!(next), cx);
        });
    if !disabled {
        page = page.on_action(move |ix, _, cx| {
            emit_event(
                &v2,
                &nid2,
                &nt2,
                "ely:action",
                json!({ "action": action_ids[ix] }),
                cx,
            );
        });
        let task_ids = tasks
            .iter()
            .map(|(id, _, _, _)| id.clone())
            .collect::<Vec<_>>();
        page = page.on_task(move |ix, _, cx| {
            emit_event(
                &v4,
                &nid4,
                &nt4,
                "ely:action",
                json!({ "action": "run-task", "value": task_ids[ix] }),
                cx,
            );
        });
    }
    for (_, label, command, status) in &tasks {
        page = page.task(label, command.as_deref(), status.as_deref());
    }
    for (label, url) in help {
        page = page.help(label, url);
    }
    div()
        .w_full()
        .min_w_0()
        .flex_shrink(1.)
        .child(page)
        .into_any_element()
}
