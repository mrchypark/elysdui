use super::*;

// ============================================================================
// git
// ============================================================================

pub(super) fn render_blame_view(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let rows = node
        .props
        .get("rows")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut lines = Vec::new();
    let mut owners = Vec::new();
    let mut blames = Vec::new();
    for (ix, row) in rows.iter().enumerate() {
        lines.push(json_str(row, "text").unwrap_or_default());
        owners.push(ix);
        let age = match json_str(row, "age").unwrap_or_default().as_str() {
            "recent" => 0.1,
            "older" => 0.7,
            _ => 0.4,
        };
        blames.push(Blame {
            commit: json_str(row, "revision")
                .unwrap_or_else(|| format!("c{ix:06}"))
                .into(),
            author: json_str(row, "author")
                .unwrap_or_else(|| "Author".into())
                .into(),
            when: json_str(row, "age")
                .unwrap_or_else(|| "today".into())
                .into(),
            subject: json_str(row, "subject")
                .unwrap_or_else(|| "Update".into())
                .into(),
            age,
        });
    }
    let code = if lines.is_empty() {
        "fn main() {}".to_owned()
    } else {
        lines.join("\n")
    };
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    sized_box(
        260.,
        BlameView::new(gpui::ElementId::from(eid.clone()), code, owners, blames)
            .disabled(disabled)
            .on_commit(move |rev, _, cx| {
                emit_event(&v, &nid, &ntype, "ely:action", json!(rev.as_ref()), cx);
            }),
    )
}

pub(super) fn render_branch_selector(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let selected = prop_str(node, "selected").unwrap_or_default();
    let branches: Vec<Branch> = node
        .props
        .get("branches")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, b)| {
                    let name = json_str(b, "label")
                        .or_else(|| json_str(b, "value"))
                        .unwrap_or_else(|| format!("branch-{ix}"));
                    Branch {
                        current: name == selected,
                        remote: b.get("remote").and_then(Value::as_bool).unwrap_or(false),
                        ahead: b.get("ahead").and_then(Value::as_u64).unwrap_or(0) as usize,
                        behind: b.get("behind").and_then(Value::as_u64).unwrap_or(0) as usize,
                        subject: json_str(b, "upstream").unwrap_or_default().into(),
                        when: json_str(b, "when").unwrap_or_default().into(),
                        name: name.into(),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let open_state = window.use_keyed_state(
        SharedString::from(format!("{eid}-branch-open")),
        cx,
        |_, _| false,
    );
    let is_open = *open_state.read(cx);
    let open_for_btn = open_state.clone();
    let open_for_close = open_state.clone();

    let v1 = view.clone();
    let sk1 = state_key.to_owned();
    let nt1 = node.node_type.clone();

    let mut list = BranchList::new(gpui::ElementId::from(eid.clone()), branches.clone())
        .disabled(disabled)
        .on_pick(move |name, _, cx| {
            emit_event(&v1, &sk1, &nt1, "change", json!(name.as_ref()), cx);
        });
    if !selected.is_empty() {
        list = list.selected(selected);
    }

    let mut box_el = v_stack()
        .gap_2()
        .child(
            Button::new(
                SharedString::from(format!("{eid}-open-selector")),
                "Switch branch",
            )
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Secondary)
            .disabled(disabled)
            .on_click(move |_, _, cx| {
                if disabled {
                    return;
                }
                open_for_btn.update(cx, |open, cx| {
                    *open = true;
                    cx.notify();
                });
            }),
        )
        .child(list);

    if is_open {
        let v2 = view.clone();
        let v3 = view.clone();
        let sk2 = state_key.to_owned();
        let nid3 = node.id.clone();
        let (nt2, nt3) = (node.node_type.clone(), node.node_type.clone());
        let open_after_pick = open_state.clone();
        box_el = box_el.child(
            BranchSelector::new(
                SharedString::from(format!("{eid}-palette")),
                branches,
                move |_, cx| {
                    open_for_close.update(cx, |open, cx| {
                        *open = false;
                        cx.notify();
                    });
                },
            )
            .disabled(disabled)
            .on_pick(move |name, _, cx| {
                open_after_pick.update(cx, |open, cx| {
                    *open = false;
                    cx.notify();
                });
                emit_event(&v2, &sk2, &nt2, "change", json!(name.as_ref()), cx);
            })
            .on_create(move |name, _, cx| {
                emit_event(
                    &v3,
                    &nid3,
                    &nt3,
                    "ely:action",
                    json!({ "create": name.as_ref() }),
                    cx,
                );
            }),
        );
    }
    box_el.into_any_element()
}

pub(super) fn render_changes_list(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let staged = parse_changed_list(node.props.get("stagedChanges"));
    let unstaged = parse_changed_list(node.props.get("changes"));
    let disabled = prop_disabled(node);
    let (v1, v2) = (view.clone(), view.clone());
    let (nid1, nid2) = (node.id.clone(), node.id.clone());
    let (nt1, nt2) = (node.node_type.clone(), node.node_type.clone());
    ChangesList::new(gpui::ElementId::from(eid.clone()), staged, unstaged)
        .disabled(disabled)
        .on_action(move |path, section, action, _, cx| {
            emit_event(
                &v1,
                &nid1,
                &nt1,
                "ely:action",
                json!({
                    "path": path.as_ref(),
                    "section": format!("{section:?}"),
                    "action": format!("{action:?}")
                }),
                cx,
            );
        })
        .on_all(move |stage, _, cx| {
            emit_event(
                &v2,
                &nid2,
                &nt2,
                "ely:action",
                json!({ "stageAll": stage }),
                cx,
            );
        })
        .into_any_element()
}

pub(super) fn render_diff_viewer(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let path = prop_str(node, "path").unwrap_or_else(|| "src/lib.rs".into());
    let (old_text, new_text) =
        if let (Some(o), Some(n)) = (prop_str(node, "old"), prop_str(node, "new")) {
            (o, n)
        } else if let Some(hunks) = node.props.get("hunks").and_then(Value::as_array) {
            let mut old_lines = Vec::new();
            let mut new_lines = Vec::new();
            for h in hunks {
                if let Some(lines) = h.get("lines").and_then(Value::as_array) {
                    for l in lines {
                        let txt = json_str(l, "text").unwrap_or_default();
                        match json_str(l, "type")
                            .unwrap_or_default()
                            .to_ascii_lowercase()
                            .as_str()
                        {
                            "remove" | "deleted" => old_lines.push(txt),
                            "add" | "added" => new_lines.push(txt),
                            _ => {
                                old_lines.push(txt.clone());
                                new_lines.push(txt);
                            }
                        }
                    }
                }
            }
            (old_lines.join("\n"), new_lines.join("\n"))
        } else {
            ("old\n".into(), "new\n".into())
        };
    let layout_str = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| prop_str(node, "diffLayout"))
        .unwrap_or_default();
    let layout = if layout_str.eq_ignore_ascii_case("split") {
        DiffLayout::Split
    } else {
        DiffLayout::Unified
    };
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    sized_box(
        280.,
        DiffViewer::new(
            gpui::ElementId::from(eid.clone()),
            path,
            &old_text,
            &new_text,
        )
        .disabled(prop_disabled(node))
        .layout(layout)
        .on_layout(move |next, _, cx| {
            let s = match next {
                DiffLayout::Unified => "unified",
                DiffLayout::Split => "split",
            };
            emit_event(&v, &sk, &ntype, "change", json!(s), cx);
        }),
    )
}

pub(super) fn render_pull_request_card(
    node: &ScreenNode,
    eid: &SharedString,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let state = match prop_str(node, "status")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "draft" => PullState::Draft,
        "merged" => PullState::Merged,
        "closed" => PullState::Closed,
        _ => PullState::Open,
    };
    let (mut passed, mut failed, mut running) = (0usize, 0usize, 0usize);
    if let Some(checks) = node.props.get("checks").and_then(Value::as_array) {
        for c in checks {
            match json_str(c, "status")
                .unwrap_or_default()
                .to_ascii_lowercase()
                .as_str()
            {
                "passed" | "success" => passed += 1,
                "failed" | "error" => failed += 1,
                _ => running += 1,
            }
        }
    }
    let reviewers: Vec<SharedString> = node
        .props
        .get("reviewers")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|r| {
                    r.as_str()
                        .map(ToOwned::to_owned)
                        .or_else(|| json_str(r, "name"))
                })
                .map(Into::into)
                .collect()
        })
        .unwrap_or_default();
    let pr = PullRequest {
        number: node
            .props
            .get("number")
            .and_then(Value::as_u64)
            .unwrap_or(1) as u32,
        title: prop_str(node, "subject")
            .unwrap_or_else(|| non_empty_or(&best_title(node), "Pull request"))
            .into(),
        author: prop_str(node, "author")
            .unwrap_or_else(|| "Author".into())
            .into(),
        head: prop_str(node, "sourceBranch")
            .unwrap_or_else(|| "feature".into())
            .into(),
        base: prop_str(node, "targetBranch")
            .unwrap_or_else(|| "main".into())
            .into(),
        state,
        checks: (passed, failed, running),
        reviewers,
        comments: node
            .props
            .get("commentCount")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize,
        added: node.props.get("added").and_then(Value::as_u64).unwrap_or(0) as usize,
        removed: node
            .props
            .get("removed")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize,
        when: prop_str(node, "updated")
            .unwrap_or_else(|| "now".into())
            .into(),
    };
    let v = view.clone();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    PullRequestCard::new(gpui::ElementId::from(eid.clone()), pr)
        .on_open(move |_, cx| {
            emit_event(&v, &nid, &ntype, "ely:action", json!("open"), cx);
        })
        .into_any_element()
}

pub(super) fn render_three_way_merge(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let base = prop_str(node, "base").unwrap_or_default();
    let ours = prop_str(node, "ours").unwrap_or_default();
    let theirs = prop_str(node, "theirs").unwrap_or_default();
    let mut labels = ["ours".to_owned(), "base".to_owned(), "theirs".to_owned()];
    if let Some(sides) = node.props.get("mergeSides").and_then(Value::as_array) {
        for s in sides {
            if let (Some(id), Some(lbl)) = (json_str(s, "id"), json_str(s, "label")) {
                match id.as_str() {
                    "ours" => labels[0] = lbl,
                    "base" => labels[1] = lbl,
                    "theirs" => labels[2] = lbl,
                    _ => {}
                }
            }
        }
    }
    let merge_regions = Rc::new(regions(&base, &ours, &theirs));
    let v = view.clone();
    let sk = state_key.to_owned();
    let ntype = node.node_type.clone();
    sized_box(
        260.,
        ThreeWayMerge::new(
            gpui::ElementId::from(eid.clone()),
            [labels[0].as_str(), labels[1].as_str(), labels[2].as_str()],
            merge_regions,
        )
        .disabled(disabled)
        .on_take(move |ix, take, _, cx| {
            emit_event(
                &v,
                &sk,
                &ntype,
                "change",
                json!({ "conflict": ix, "take": format!("{take:?}") }),
                cx,
            );
        }),
    )
}
