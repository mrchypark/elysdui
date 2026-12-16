use super::*;

impl CatalogueView {
    pub(super) fn render_data_controls(
        &self,
        kind: &str,
        node: &ScreenNode,
        eid: &SharedString,
        state_key: &str,
        prefix: &str,
        window: &mut Window,
        cx: &mut App,
        view: &gpui::WeakEntity<Self>,
    ) -> Option<AnyElement> {
        if !matches!(
            kind,
            "data/Avatar"
                | "data/AvatarUpload"
                | "data/AvatarGroup"
                | "basic/avatar"
                | "data/UserChip"
                | "basic/chip"
                | "basic/badge"
                | "data/Badge"
                | "data/Tag"
                | "data/Chip"
                | "data/CountBadge"
                | "data/DotBadge"
                | "account/PlanBadge"
                | "basic/toast-stack"
                | "basic/button"
                | "buttons/Button"
                | "buttons/IconButton"
                | "buttons/Icon button"
                | "buttons/BackButton"
                | "buttons/CloseButton"
                | "buttons/CopyButton"
                | "buttons/MoreButton"
                | "buttons/ShareButton"
                | "buttons/SubmitButton"
                | "basic/pin-input"
                | "forms/PinInput"
                | "basic/hotkey-input"
                | "forms/HotkeyInput"
                | "basic/input"
                | "basic/clearable-input"
                | "basic/password-input"
                | "basic/textarea"
                | "forms/Input"
                | "forms/PasswordInput"
                | "forms/EmailInput"
                | "forms/UrlInput"
                | "forms/MaskedInput"
                | "forms/PhoneInput"
                | "forms/CodeInput"
                | "forms/JsonInput"
                | "forms/ExpressionInput"
                | "forms/RegexInput"
                | "forms/InlineEdit"
        ) {
            return None;
        }
        let eid = eid.clone();
        let state_key = state_key.to_owned();
        let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");
        let readonly = prop_bool(node, "readonly");

        let el: AnyElement = match kind {
            "data/Avatar" | "data/AvatarUpload" => {
                let rows = node
                    .props
                    .get("avatarRows")
                    .and_then(Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(Value::as_array)
                            .cloned()
                            .collect::<Vec<_>>()
                    })
                    .or_else(|| {
                        node.props
                            .get("avatars")
                            .and_then(Value::as_array)
                            .cloned()
                            .map(|items| vec![items])
                    })
                    .unwrap_or_default();
                let mut collection = v_stack().w_full().gap_3();
                for (row_ix, row) in rows.iter().enumerate() {
                    let mut rendered_row = h_stack().flex_wrap().gap_3();
                    for (item_ix, item) in row.iter().enumerate() {
                        let Some(item) = item.as_object() else {
                            continue;
                        };
                        let label = item
                            .get("label")
                            .or_else(|| item.get("initials"))
                            .and_then(Value::as_str)
                            .filter(|value| !value.is_empty())
                            .unwrap_or("Avatar");
                        let size = match item.get("size").and_then(Value::as_str) {
                            Some("xs") => AvatarSize::Xs,
                            Some("sm") => AvatarSize::Sm,
                            Some("lg") => AvatarSize::Lg,
                            Some("xl") => AvatarSize::Xl,
                            _ => AvatarSize::Md,
                        };
                        let mut avatar = Avatar::new(
                            SharedString::from(format!("{eid}-avatar-{row_ix}-{item_ix}")),
                            label.to_owned(),
                        )
                        .size(size);
                        if let Some(image) = item.get("imageURL").and_then(Value::as_str) {
                            avatar = avatar.image(image.to_owned());
                        } else if item.get("icon").and_then(Value::as_str).is_some() {
                            avatar = avatar.icon(IconName::CircleDot);
                        }
                        avatar = match item.get("presence").and_then(Value::as_str) {
                            Some("online") => avatar.presence(Presence::Online),
                            Some("away") => avatar.presence(Presence::Away),
                            Some("busy") => avatar.presence(Presence::Busy),
                            Some("offline") => avatar.presence(Presence::Offline),
                            _ => avatar,
                        };
                        let mut entry = v_stack().items_center().gap_1().child(
                            div()
                                .debug_selector({
                                    let selector =
                                        format!("cat-avatar-{}-{row_ix}-{item_ix}", node.id);
                                    move || selector.clone()
                                })
                                .child(avatar),
                        );
                        if let Some(caption) = item.get("caption").and_then(Value::as_str) {
                            entry = entry.child(Label::new(caption.to_owned()));
                        }
                        rendered_row = rendered_row.child(entry);
                    }
                    collection = collection.child(rendered_row);
                }
                if rows.is_empty() {
                    Avatar::new(eid, non_empty_or(&best_label(node), "Avatar")).into_any_element()
                } else {
                    collection.into_any_element()
                }
            }
            "data/AvatarGroup" => {
                let groups = node.props.get("groups").and_then(Value::as_array).cloned().unwrap_or_else(|| {
                    vec![json!({"items": node.props.get("items").cloned().unwrap_or_else(|| json!([]))})]
                });
                let mut rendered = v_stack().w_full().gap_3();
                for (group_ix, group) in groups.iter().enumerate() {
                    let Some(group) = group.as_object() else {
                        continue;
                    };
                    let size = match group.get("size").and_then(Value::as_str) {
                        Some("xs") => AvatarSize::Xs,
                        Some("sm") => AvatarSize::Sm,
                        Some("lg") => AvatarSize::Lg,
                        Some("xl") => AvatarSize::Xl,
                        _ => AvatarSize::Md,
                    };
                    let people = group
                        .get("items")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .enumerate()
                        .filter_map(|(item_ix, item)| {
                            let item = item.as_object()?;
                            let label = item
                                .get("label")
                                .or_else(|| item.get("initials"))
                                .and_then(Value::as_str)
                                .filter(|value| !value.is_empty())
                                .unwrap_or("Avatar");
                            let mut avatar = Avatar::new(
                                SharedString::from(format!(
                                    "{eid}-avatar-group-{group_ix}-{item_ix}"
                                )),
                                label.to_owned(),
                            );
                            if let Some(image) = item.get("imageURL").and_then(Value::as_str) {
                                avatar = avatar.image(image.to_owned());
                            }
                            Some(avatar)
                        })
                        .collect::<Vec<_>>();
                    let people_len = people.len();
                    let mut row = h_stack().items_center().gap_1().child(
                        div()
                            .debug_selector({
                                let selector = format!("cat-avatar-group-{}-{group_ix}", node.id);
                                move || selector.clone()
                            })
                            .child(AvatarGroup::new(people).max(people_len.max(1)).size(size)),
                    );
                    if let Some(more) = group.get("more").and_then(Value::as_u64) {
                        row = row.child(Label::new(format!("+{more}")));
                    }
                    rendered = rendered.child(row);
                }
                if let Some(assignment) = node.props.get("assignment").and_then(Value::as_object) {
                    let person = assignment
                        .get("person")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let team = assignment.get("team").and_then(Value::as_str).unwrap_or("");
                    if !person.is_empty() || !team.is_empty() {
                        rendered = rendered.child(Paragraph::new(format!(
                            "Assigned to {person} and {team} for review."
                        )));
                    }
                }
                rendered.into_any_element()
            }
            "basic/avatar" | "data/UserChip" => {
                let name = non_empty_or(
                    prop_str(node, "name")
                        .or_else(|| prop_str(node, "label"))
                        .or_else(|| prop_str(node, "title"))
                        .as_deref()
                        .unwrap_or("User"),
                    "User",
                );
                Avatar::new(eid, name).into_any_element()
            }
            "basic/chip" => {
                Tag::new(eid, non_empty_or(&best_label(node), "Tag")).into_any_element()
            }
            "basic/badge" | "data/Badge" | "data/Tag" | "data/Chip" | "data/CountBadge"
            | "data/DotBadge" | "account/PlanBadge" => {
                if matches!(node.node_type.as_str(), "data/Tag" | "data/Chip") {
                    let rows: Vec<&[Value]> = node
                        .props
                        .get("tagRows")
                        .and_then(Value::as_array)
                        .filter(|rows| !rows.is_empty())
                        .map(|rows| {
                            rows.iter()
                                .filter_map(Value::as_array)
                                .map(Vec::as_slice)
                                .collect()
                        })
                        .unwrap_or_else(|| {
                            vec![
                                node.props
                                    .get("items")
                                    .and_then(Value::as_array)
                                    .map(Vec::as_slice)
                                    .unwrap_or(&[]),
                            ]
                        });
                    let removed = window.use_keyed_state(
                        (gpui::ElementId::from(eid.clone()), "removed-tags"),
                        cx,
                        |_, _| BTreeSet::<usize>::new(),
                    );
                    let mut tags = v_stack().gap_1();
                    let mut next_index = 0;
                    for row in rows {
                        let mut rendered_row = h_stack().flex_wrap().gap_1();
                        for item in row.iter().filter_map(Value::as_object) {
                            let ix = next_index;
                            next_index += 1;
                            if removed.read(cx).contains(&ix) {
                                continue;
                            }
                            let label = item.get("label").and_then(Value::as_str).unwrap_or("Tag");
                            let icon = item.get("icon").and_then(Value::as_str).unwrap_or("");
                            let value = item
                                .get("value")
                                .and_then(Value::as_str)
                                .unwrap_or(label)
                                .to_owned();
                            let mut tag = Tag::new(
                                SharedString::from(format!("{eid}-tag-{ix}")),
                                if icon.is_empty() {
                                    label.to_owned()
                                } else {
                                    format!("{icon} {label}")
                                },
                            )
                            .tone(data_tone(item.get("tone").and_then(Value::as_str)));
                            if item.get("removable").and_then(Value::as_bool) == Some(true)
                                && !disabled
                            {
                                let v = view.clone();
                                let key = state_key.clone();
                                let ntype = node.node_type.clone();
                                let removed = removed.clone();
                                tag = tag.on_remove(move |window, cx| {
                                    removed.update(cx, |removed, cx| {
                                        removed.insert(ix);
                                        cx.notify();
                                    });
                                    window.refresh();
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(
                                            &key,
                                            &ntype,
                                            "tag-remove",
                                            json!({"value": value}),
                                            cx,
                                        );
                                    });
                                });
                            }
                            rendered_row = rendered_row.child(
                                div()
                                    .debug_selector({
                                        let id = node.id.clone();
                                        move || format!("cat-tag-{id}-{ix}")
                                    })
                                    .child(tag),
                            );
                        }
                        tags = tags.child(rendered_row);
                    }
                    tags.into_any_element()
                } else if matches!(
                    node.node_type.as_str(),
                    "data/Badge" | "data/CountBadge" | "data/DotBadge"
                ) {
                    let mut badges = h_stack().flex_wrap().gap_1();
                    for item in node
                        .props
                        .get("items")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                    {
                        let label = item.get("label").and_then(Value::as_str).unwrap_or("Badge");
                        let mut badge = Badge::new(label)
                            .tone(data_tone(item.get("tone").and_then(Value::as_str)));
                        if item.get("dot").and_then(Value::as_bool) == Some(true) {
                            badge = badge.dot();
                        }
                        badges = badges.child(badge);
                    }
                    for item in node
                        .props
                        .get("counts")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                    {
                        let icon = item.get("icon").and_then(Value::as_str).unwrap_or("");
                        let count = item.get("count").and_then(Value::as_str).unwrap_or("");
                        let mut badge = Badge::new(format!("{icon}{count}"))
                            .tone(data_tone(item.get("tone").and_then(Value::as_str)));
                        if item.get("dot").and_then(Value::as_bool) == Some(true) {
                            badge = badge.dot();
                        }
                        badges = badges.child(badge);
                    }
                    badges.into_any_element()
                } else {
                    let label = non_empty_or(&best_label(node), "Badge");
                    let variant = prop_str(node, "variant")
                        .or_else(|| prop_str(node, "tone"))
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    let tone = match variant.as_str() {
                        "destructive" | "danger" | "error" => Tone::Danger,
                        "warning" => Tone::Warning,
                        "success" | "approved" => Tone::Success,
                        "secondary" | "outline" | "ghost" => Tone::Neutral,
                        _ => Tone::Info,
                    };
                    Badge::new(label).tone(tone).into_any_element()
                }
            }
            "basic/toast-stack" => {
                let mut col = v_stack().gap_2();
                for child in &node.children {
                    col = col.child(self.render_node(child, &eid, window, cx, view));
                }
                col.into_any_element()
            }
            "basic/button"
            | "buttons/Button"
            | "buttons/IconButton"
            | "buttons/Icon button"
            | "buttons/BackButton"
            | "buttons/CloseButton"
            | "buttons/CopyButton"
            | "buttons/MoreButton"
            | "buttons/ShareButton"
            | "buttons/SubmitButton" => {
                let grouped = node.props.get("groups").and_then(Value::as_array);
                let items = node.props.get("items").and_then(Value::as_array);
                if matches!(
                    node.node_type.as_str(),
                    "buttons/Button" | "buttons/Icon button" | "buttons/IconButton"
                ) && (grouped.is_some() || items.is_some())
                {
                    let groups: Vec<&Vec<Value>> = grouped
                        .into_iter()
                        .flatten()
                        .filter_map(|group| group.get("items").and_then(Value::as_array))
                        .collect();
                    let rows = if groups.is_empty() {
                        items.into_iter().collect()
                    } else {
                        groups
                    };
                    let mut specimens = v_stack().gap_2();
                    for (row_index, row) in rows.into_iter().enumerate() {
                        let mut row_el = h_stack().flex_wrap().gap_2();
                        for (item_index, item) in
                            row.iter().filter_map(Value::as_object).enumerate()
                        {
                            let label = item
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or("Action");
                            let value = item
                                .get("value")
                                .and_then(Value::as_str)
                                .unwrap_or(label)
                                .to_owned();
                            let variant = match item.get("buttonVariant").and_then(Value::as_str) {
                                Some("primary") => ButtonVariant::Primary,
                                Some("outline") => ButtonVariant::Outline,
                                Some("ghost") => ButtonVariant::Ghost,
                                Some("subtle") => ButtonVariant::Subtle,
                                Some("danger" | "destructive") => ButtonVariant::Danger,
                                Some("link") => ButtonVariant::Link,
                                _ => ButtonVariant::Secondary,
                            };
                            let v = view.clone();
                            let nid = node.id.clone();
                            let ntype = node.node_type.clone();
                            let mut button = Button::new(
                                SharedString::from(format!("{eid}-spec-{row_index}-{item_index}")),
                                label,
                            )
                            .variant(variant)
                            .disabled(
                                disabled
                                    || item.get("disabled").and_then(Value::as_bool) == Some(true),
                            )
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-btn-{id}-{row_index}-{item_index}")
                            });
                            if matches!(
                                node.node_type.as_str(),
                                "buttons/Icon button" | "buttons/IconButton"
                            ) {
                                let icon = item
                                    .get("icon")
                                    .and_then(Value::as_str)
                                    .and_then(|name| {
                                        IconName::ALL
                                            .iter()
                                            .copied()
                                            .find(|icon| icon.name() == name)
                                    })
                                    .unwrap_or(IconName::Circle);
                                button = button.icon(icon).size(
                                    match item.get("size").and_then(Value::as_str) {
                                        Some("icon-lg") => ControlSize::Lg,
                                        Some("icon-sm") => ControlSize::Sm,
                                        _ => ControlSize::Md,
                                    },
                                );
                            }
                            row_el = row_el.child(button.on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&nid, &ntype, "click", json!(value), cx)
                                });
                            }));
                        }
                        specimens = specimens.child(row_el);
                    }
                    return Some(specimens.into_any_element());
                }
                if matches!(
                    node.node_type.as_str(),
                    "buttons/CloseButton"
                        | "buttons/CopyButton"
                        | "buttons/MoreButton"
                        | "buttons/ShareButton"
                ) && items.is_some()
                {
                    let mut row = h_stack().flex_wrap().gap_2();
                    for (index, item) in items
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                        .enumerate()
                    {
                        let label = item
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Action");
                        let value = item
                            .get("value")
                            .cloned()
                            .unwrap_or_else(|| Value::String(label.to_owned()));
                        let clipboard_text = value.as_str().unwrap_or(label).to_owned();
                        let is_copy = node.node_type == "buttons/CopyButton";
                        let action = (if is_copy { "copy" } else { "click" }).to_owned();
                        let v = view.clone();
                        let nid = node.id.clone();
                        let ntype = node.node_type.clone();
                        row = row.child(Button::new(SharedString::from(format!("{eid}-item-{index}")), label)
                            .variant(ButtonVariant::Ghost)
                            .disabled(disabled || item.get("disabled").and_then(Value::as_bool) == Some(true))
                            .debug_selector({ let id = node.id.clone(); move || format!("cat-btn-{id}-{index}") })
                            .on_click(move |_, _, cx| {
                                if is_copy {
                                    cx.write_to_clipboard(ClipboardItem::new_string(clipboard_text.clone()));
                                }
                                let payload = json!({"action": action.clone(), "value": value.clone()});
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&nid, &ntype, "ely:action", payload, cx);
                                    if is_copy {
                                        this.trigger_event(
                                            &nid,
                                            &ntype,
                                            "ely:change",
                                            json!({"name": "copy", "value": value.clone(), "copied": true}),
                                            cx,
                                        );
                                    }
                                });
                            }));
                    }
                    return Some(row.into_any_element());
                }
                let label = non_empty_or(&best_label(node), "Action");
                let variant = match prop_str(node, "buttonVariant")
                    .or_else(|| prop_str(node, "variant"))
                    .as_deref()
                {
                    Some("primary") => ButtonVariant::Primary,
                    Some("outline") => ButtonVariant::Outline,
                    Some("ghost") => ButtonVariant::Ghost,
                    Some("destructive") => ButtonVariant::Danger,
                    _ => ButtonVariant::Secondary,
                };
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                let action_val = prop_str(node, "value")
                    .or_else(|| prop_str(node, "action"))
                    .unwrap_or_else(|| label.clone());
                Button::new(eid, label)
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-btn-{id}")
                    })
                    .variant(variant)
                    .size(match prop_str(node, "size").as_deref() {
                        Some("xs" | "sm") => ControlSize::Sm,
                        Some("lg") => ControlSize::Lg,
                        _ => ControlSize::Md,
                    })
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "click", json!(action_val), cx);
                            let button_type = this
                                .screen
                                .as_ref()
                                .and_then(|s| runtime::find_node(&s.root, &nid))
                                .and_then(|n| prop_str(n, "type"));
                            if button_type.as_deref() == Some("submit")
                                || ntype == "buttons/SubmitButton"
                            {
                                this.submit(&nid, cx);
                            } else if button_type.as_deref() == Some("reset") {
                                if let Some(form) = this
                                    .screen
                                    .as_ref()
                                    .and_then(|s| runtime::enclosing_form(&s.root, &nid))
                                    .cloned()
                                {
                                    this.seed_node_state(&form);
                                    for (key, input) in &this.inputs {
                                        if runtime::find_node(&form, key).is_some() {
                                            let text = this
                                                .values
                                                .get(key)
                                                .and_then(Value::as_str)
                                                .unwrap_or("")
                                                .to_owned();
                                            input.update(cx, |input, cx| input.set_text(text, cx));
                                        }
                                    }
                                }
                            }
                        });
                    })
                    .into_any_element()
            }
            "basic/pin-input" | "forms/PinInput" => {
                let count = node
                    .props
                    .get("items")
                    .and_then(Value::as_array)
                    .map_or(0, Vec::len);
                let len = if count == 0 && kind == "forms/PinInput" {
                    4
                } else {
                    count
                };
                let visible_label = prop_str(node, "label").filter(|label| !label.is_empty());
                let label = non_empty_or(visible_label.as_deref().unwrap_or_default(), "PIN");
                if len == 0 {
                    return Some(
                        div()
                            .id(eid)
                            .role(gpui::Role::Group)
                            .aria_label(label)
                            .children(visible_label.map(Label::new))
                            .into_any_element(),
                    );
                }
                let initial = prop_str(node, "value").unwrap_or_default();
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let pin = PinInput::new(eid, len)
                    .label(label)
                    .initial_value(initial)
                    .required(prop_bool(node, "required"))
                    .disabled(prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled"))
                    .on_change(move |code, _, cx| {
                        let val = code.to_string();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::String(val), cx);
                        });
                    })
                    .into_any_element();
                v_stack()
                    .gap(px(8.))
                    .min_w_0()
                    .max_w_full()
                    .children(visible_label.map(|label| {
                        div()
                            .debug_selector(|| "pin-visible-label".into())
                            .child(Label::new(label))
                    }))
                    .child(pin)
                    .into_any_element()
            }
            "basic/hotkey-input" | "forms/HotkeyInput" => {
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let initial = self
                    .values
                    .get(&state_key)
                    .or_else(|| node.props.get("value"))
                    .and_then(Value::as_str)
                    .and_then(|value| Keystroke::parse_with_os(value, cx.platform_info().os).ok());
                HotkeyInput::new(eid, initial)
                    .on_change(move |ks, _, cx| {
                        let val = ks.map(|k| format!("{k:?}")).unwrap_or_default();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::String(val), cx);
                        });
                    })
                    .into_any_element()
            }
            "basic/input"
            | "basic/clearable-input"
            | "basic/password-input"
            | "basic/textarea"
            | "forms/Input"
            | "forms/PasswordInput"
            | "forms/EmailInput"
            | "forms/UrlInput"
            | "forms/MaskedInput"
            | "forms/PhoneInput"
            | "forms/CodeInput"
            | "forms/JsonInput"
            | "forms/ExpressionInput"
            | "forms/RegexInput"
            | "forms/InlineEdit" => {
                self.render_text_input_node(node, &eid, &state_key, disabled, readonly, cx, view)
            }
            _ => return None,
        };
        Some(el)
    }
}
