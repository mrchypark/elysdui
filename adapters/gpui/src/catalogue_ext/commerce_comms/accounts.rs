use super::*;

pub(super) fn render(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    if !matches!(
        kind,
        "account/AccountSwitcher"
            | "account/Paywall"
            | "account/UpgradePrompt"
            | "account/BillingHistory"
            | "account/LoginForm"
            | "account/MagicLinkForm"
            | "account/ProfileEditor"
            | "account/ApiKeyManager"
            | "account/ProfileCard"
            | "account/SessionList"
            | "account/SignupForm"
            | "account/TeamMemberTable"
            | "account/InvitationList"
            | "account/TwoFactorInput"
    ) {
        return None;
    }
    let eid = eid.clone();
    let state_key = state_key.to_owned();
    let nid = node.id.clone();
    let ntype = node.node_type.clone();

    let el: AnyElement = match kind {
        // ---- account ----
        "account/AccountSwitcher" => {
            let mut accounts: Vec<Account> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| Account {
                    key: obj_str(&item, &["value", "id", "key"])
                        .unwrap_or_else(|| format!("acc-{ix}"))
                        .into(),
                    name: obj_str(&item, &["label", "name", "title"])
                        .unwrap_or_else(|| "Account".into())
                        .into(),
                    email: obj_str(&item, &["text", "email"])
                        .unwrap_or_default()
                        .into(),
                    image: maybe_image(obj_str(&item, &["image", "url"]).as_deref()),
                })
                .collect();
            if accounts.is_empty() {
                accounts.push(Account {
                    key: "default".into(),
                    name: non_empty_or(&best_label(node), "Account").into(),
                    email: prop_str(node, "email").unwrap_or_default().into(),
                    image: None,
                });
            }
            let current = view_state
                .value(&state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_else(|| accounts[0].key.to_string());
            let (v, sk, nt) = (view.clone(), state_key.clone(), ntype.clone());
            let mut sw = AccountSwitcher::new(eid, accounts, current, move |key, _, cx| {
                emit_event(&v, &sk, &nt, "change", json!(key.to_string()), cx);
            });
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            if prop_str(node, "addAction").is_some() {
                sw = sw.on_add(move |_, cx| {
                    emit_event(&v2, &nid2, &nt2, "ely:action", json!("add-account"), cx);
                });
            }
            sw.into_any_element()
        }
        "account/Paywall" | "account/UpgradePrompt" => {
            let disabled = prop_disabled(node);
            let dismissed = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "upgrade-dismissed"),
                cx,
                |_, _| false,
            );
            if *dismissed.read(cx) {
                return Some(div().into_any_element());
            }
            let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
            let mut body = div()
                .id((gpui::ElementId::from(eid.clone()), "upgrade-prompt"))
                .debug_selector(|| "account-upgrade-prompt".into())
                .flex()
                .flex_col()
                .gap_3()
                .child(prop_str(node, "label").unwrap_or_else(|| "Upgrade".into()))
                .children(prop_str(node, "text").map(|text| div().child(text)));
            for benefit in node
                .props
                .get("benefits")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                body = body.child(format!("✓ {benefit}"));
            }
            body = body.child(
                div()
                    .debug_selector(|| "account-upgrade-action".into())
                    .child(
                        Button::new(
                            (gpui::ElementId::from(eid.clone()), "upgrade"),
                            prop_str(node, "actionLabel").unwrap_or_else(|| "Upgrade".into()),
                        )
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            if !disabled {
                                emit_event(
                                    &v,
                                    &nid,
                                    &nt,
                                    "ely:action",
                                    json!({"action":"upgrade"}),
                                    cx,
                                );
                            }
                        }),
                    ),
            );
            if let Some(label) = prop_str(node, "dismissLabel") {
                let dismissed = dismissed.clone();
                body = body.child(
                    Button::new((gpui::ElementId::from(eid.clone()), "dismiss"), label)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            if !disabled {
                                dismissed.update(cx, |dismissed, cx| {
                                    *dismissed = true;
                                    cx.notify();
                                });
                            }
                        }),
                );
            }
            body.into_any_element()
        }
        "account/BillingHistory" => {
            let disabled = prop_disabled(node);
            let currency = prop_str(node, "currency").unwrap_or_else(|| "USD".into());
            let invoices: Vec<Invoice> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    let state = match obj_str(&item, &["status", "state"])
                        .map(|s| s.to_ascii_lowercase())
                        .as_deref()
                    {
                        Some("due") => InvoiceState::Due,
                        Some("failed") => InvoiceState::Failed,
                        Some("refunded") => InvoiceState::Refunded,
                        _ => InvoiceState::Paid,
                    };
                    Invoice {
                        key: obj_str(&item, &["value", "id", "key"])
                            .unwrap_or_else(|| format!("inv-{ix}"))
                            .into(),
                        date: obj_str(&item, &["date", "time"]).unwrap_or_default().into(),
                        description: obj_str(&item, &["description", "text", "label"])
                            .unwrap_or_else(|| "Invoice".into())
                            .into(),
                        amount: parse_money(obj_str(&item, &["amount"]).as_deref()),
                        currency: currency.clone().into(),
                        state,
                        disabled: obj_bool(&item, "disabled"),
                    }
                })
                .collect();
            let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
            BillingHistory::new(eid, invoices)
                .disabled(disabled)
                .on_download(move |key, _, cx| {
                    emit_event(&v, &nid, &nt, "ely:action", json!(key.to_string()), cx);
                })
                .into_any_element()
        }
        "account/LoginForm" => {
            let disabled = prop_disabled(node);
            let (v, nid_s, nt) = (view.clone(), nid.clone(), ntype.clone());
            let mut form = LoginForm::new(eid.clone(), move |login, _, cx| {
                emit_event(
                    &v,
                    &nid_s,
                    &nt,
                    "ely:action",
                    json!({ "action": "login", "email": login.email.as_ref(), "remember": login.remember }),
                    cx,
                );
            })
            .disabled(disabled)
            .busy(prop_bool(node, "busy") || prop_bool(node, "loading"));
            if let Some(err) = prop_str(node, "error").filter(|s| !s.trim().is_empty()) {
                form = form.error(err);
            }
            if let Some(action) = prop_str(node, "forgotAction") {
                let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
                form = form.on_forgot(move |_, cx| {
                    emit_event(&v, &nid, &nt, "ely:action", json!(action), cx);
                });
            }
            if let Some(action) = prop_str(node, "otherAction") {
                let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
                form = form.on_sign_up(move |_, cx| {
                    emit_event(&v, &nid, &nt, "ely:action", json!(action), cx);
                });
            }
            let mut body = div().flex().flex_col().gap_2().child(form);
            for (ix, provider) in arr_objs(node, "providers").into_iter().enumerate() {
                let value =
                    obj_str(&provider, &["value"]).unwrap_or_else(|| format!("provider-{ix}"));
                let label = obj_str(&provider, &["label"]).unwrap_or_else(|| value.clone());
                let is_disabled = disabled || obj_bool(&provider, "disabled");
                let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
                body = body.child(
                    div()
                        .debug_selector({
                            let selector = format!("account-login-provider-{ix}");
                            move || selector
                        })
                        .child(
                            Button::new(
                                (gpui::ElementId::from(eid.clone()), format!("oauth-{ix}")),
                                label,
                            )
                            .variant(ButtonVariant::Outline)
                            .full_width()
                            .disabled(is_disabled)
                            .on_click(move |_, _, cx| {
                                if !is_disabled {
                                    emit_event(
                                        &v,
                                        &nid,
                                        &nt,
                                        "ely:action",
                                        json!({"action":"oauth", "value":value}),
                                        cx,
                                    );
                                }
                            }),
                        ),
                );
            }
            body.into_any_element()
        }
        "account/MagicLinkForm" => {
            let (v, nid_s, nt) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            MagicLinkForm::new(eid, move |email, _, cx| {
                emit_event(
                    &v,
                    &nid_s,
                    &nt,
                    "ely:action",
                    json!({ "action": "magic-link", "email": email.as_ref() }),
                    cx,
                );
            })
            .sent(prop_bool(node, "sent"))
            .busy(prop_bool(node, "busy") || prop_bool(node, "loading"))
            .on_other(move |_, cx| {
                emit_event(&v2, &nid2, &nt2, "ely:action", json!("other-email"), cx);
            })
            .into_any_element()
        }
        "account/ProfileEditor" => {
            let disabled = prop_disabled(node);
            let fields = arr_objs(node, "fields");
            let mut body = div()
                .id((gpui::ElementId::from(eid.clone()), "profile-editor"))
                .debug_selector(|| "account-profile-editor".into())
                .flex()
                .flex_col()
                .gap_4();
            if let Some(label) = prop_str(node, "editorLabel").filter(|label| !label.is_empty()) {
                body = body.child(div().child(label));
            }
            let (inputs, controls) = crate::catalogue_ext::account_fields::render(
                &eid,
                &fields,
                disabled,
                "account-profile-editor-field",
                &nid,
                &ntype,
                view,
                window,
                cx,
            );
            body = body.children(controls);
            let save_inputs = inputs.clone();
            let (v_save, nid_save, nt_save) = (view.clone(), nid.clone(), ntype.clone());
            let save_action = prop_str(node, "action").unwrap_or_else(|| "save-profile".into());
            let discard_inputs = inputs.clone();
            body.child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        div()
                            .debug_selector(|| "account-profile-editor-discard".into())
                            .child(
                                Button::new(
                                    (gpui::ElementId::from(eid.clone()), "profile-discard"),
                                    prop_str(node, "discardLabel")
                                        .unwrap_or_else(|| "Discard".into()),
                                )
                                .variant(ButtonVariant::Ghost)
                                .disabled(disabled)
                                .on_click(move |_, window, cx| {
                                    if disabled {
                                        return;
                                    }
                                    discard_inputs.reset(window, cx);
                                }),
                            ),
                    )
                    .child(
                        div()
                            .debug_selector(|| "account-profile-editor-save".into())
                            .child(
                                Button::new(
                                    (gpui::ElementId::from(eid.clone()), "profile-save"),
                                    prop_str(node, "actionLabel")
                                        .unwrap_or_else(|| "Save profile".into()),
                                )
                                .variant(ButtonVariant::Primary)
                                .disabled(disabled)
                                .on_click(move |_, window, cx| {
                                    if disabled {
                                        return;
                                    }
                                    let Some(mut payload) = save_inputs.submission(window, cx)
                                    else {
                                        return;
                                    };
                                    payload
                                        .as_object_mut()
                                        .unwrap()
                                        .insert("action".into(), json!(save_action));
                                    emit_event(
                                        &v_save,
                                        &nid_save,
                                        &nt_save,
                                        "ely:action",
                                        payload,
                                        cx,
                                    );
                                }),
                            ),
                    ),
            )
            .into_any_element()
        }
        "account/ApiKeyManager" => {
            let disabled = prop_disabled(node);
            let fields = {
                let api_fields = arr_objs(node, "apiKeyFields");
                if api_fields.is_empty() {
                    arr_objs(node, "fields")
                } else {
                    api_fields
                }
            };
            let mut body = div()
                .id((gpui::ElementId::from(eid.clone()), "api-key-manager"))
                .debug_selector(|| "account-api-key-manager".into())
                .flex()
                .flex_col()
                .gap_4();
            if let Some(label) = prop_str(node, "createLabel").filter(|label| !label.is_empty()) {
                body = body.child(div().child(label));
            }
            let (inputs, controls) = crate::catalogue_ext::account_fields::render(
                &eid,
                &fields,
                disabled,
                "account-api-key-field",
                &nid,
                &ntype,
                view,
                window,
                cx,
            );
            body = body.children(controls);
            let create_inputs = inputs.clone();
            let (v_create, nid_create, nt_create) = (view.clone(), nid.clone(), ntype.clone());
            let create_action = prop_str(node, "createAction")
                .or_else(|| prop_str(node, "action"))
                .unwrap_or_else(|| "create-api-key".into());
            body = body.child(
                div()
                    .debug_selector(|| "account-api-key-create".into())
                    .child(
                        Button::new(
                            (gpui::ElementId::from(eid.clone()), "api-key-create"),
                            prop_str(node, "createActionLabel")
                                .or_else(|| prop_str(node, "actionLabel"))
                                .unwrap_or_else(|| "Create key".into()),
                        )
                        .variant(ButtonVariant::Primary)
                        .disabled(disabled)
                        .on_click(move |_, window, cx| {
                            if disabled {
                                return;
                            }
                            let Some(mut payload) = create_inputs.submission(window, cx) else {
                                return;
                            };
                            payload
                                .as_object_mut()
                                .unwrap()
                                .insert("action".into(), json!(create_action));
                            emit_event(
                                &v_create,
                                &nid_create,
                                &nt_create,
                                "ely:action",
                                payload,
                                cx,
                            );
                        }),
                    ),
            );
            let secret_dismissed = window.use_keyed_state(
                (
                    gpui::ElementId::from(eid.clone()),
                    "api-key-secret-dismissed",
                ),
                cx,
                |_, _| false,
            );
            if let Some(secret) = prop_str(node, "secret").filter(|secret| !secret.is_empty())
                && !*secret_dismissed.read(cx)
            {
                let secret_copy = secret.clone();
                let dismiss_secret = secret_dismissed.clone();
                body =
                    body.child(
                        div()
                            .debug_selector(|| "account-api-key-secret".into())
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(secret)
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .debug_selector(|| "account-api-key-copy".into())
                                            .child(
                                                Button::new(
                                                    (
                                                        gpui::ElementId::from(eid.clone()),
                                                        "api-key-copy",
                                                    ),
                                                    "Copy",
                                                )
                                                .disabled(disabled)
                                                .on_click(move |_, _, cx| {
                                                    if !disabled {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                secret_copy.clone(),
                                                            ),
                                                        );
                                                    }
                                                }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .debug_selector(|| "account-api-key-done".into())
                                            .child(
                                                Button::new(
                                                    (
                                                        gpui::ElementId::from(eid.clone()),
                                                        "api-key-done",
                                                    ),
                                                    "Done",
                                                )
                                                .disabled(disabled)
                                                .on_click(move |_, _, cx| {
                                                    if !disabled {
                                                        dismiss_secret.update(
                                                            cx,
                                                            |dismissed, cx| {
                                                                *dismissed = true;
                                                                cx.notify();
                                                            },
                                                        );
                                                    }
                                                }),
                                            ),
                                    ),
                            ),
                    );
            }
            let keys = {
                let api_keys = arr_objs(node, "apiKeys");
                if api_keys.is_empty() {
                    extract_item_objects(node)
                } else {
                    api_keys
                }
            };
            if keys.is_empty() {
                body = body.child(
                    div()
                        .debug_selector(|| "account-api-key-empty".into())
                        .child(prop_str(node, "empty").unwrap_or_else(|| "No API keys.".into())),
                );
            }
            for (ix, key) in keys.into_iter().enumerate() {
                let value =
                    obj_str(&key, &["value", "id", "key"]).unwrap_or_else(|| format!("key-{ix}"));
                let action = "revoke-api-key";
                let (v_revoke, nid_revoke, nt_revoke) = (view.clone(), nid.clone(), ntype.clone());
                body = body.child(
                    div()
                        .debug_selector({
                            let selector = format!("account-api-key-row-{ix}");
                            move || selector
                        })
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    obj_str(&key, &["label", "name"])
                                        .unwrap_or_else(|| value.clone()),
                                )
                                .child(obj_str(&key, &["hint"]).unwrap_or_default())
                                .child(format!(
                                    "{} · {}",
                                    obj_str(&key, &["time", "created"]).unwrap_or_default(),
                                    obj_str(&key, &["text", "used"]).unwrap_or_default()
                                )),
                        )
                        .child(
                            div()
                                .debug_selector({
                                    let selector = format!("account-api-key-revoke-{ix}");
                                    move || selector
                                })
                                .child(
                                    Button::new(
                                        (
                                            gpui::ElementId::from(eid.clone()),
                                            format!("api-key-revoke-{ix}"),
                                        ),
                                        prop_str(node, "revokeLabel")
                                            .unwrap_or_else(|| "Revoke".into()),
                                    )
                                    .disabled(
                                        disabled
                                            || obj_bool(&key, "current")
                                            || obj_bool(&key, "disabled"),
                                    )
                                    .on_click(
                                        move |_, _, cx| {
                                            if !disabled {
                                                emit_event(
                                                    &v_revoke,
                                                    &nid_revoke,
                                                    &nt_revoke,
                                                    "ely:action",
                                                    json!({"action":action, "value":value}),
                                                    cx,
                                                );
                                            }
                                        },
                                    ),
                                ),
                        ),
                );
            }
            body.into_any_element()
        }
        "account/ProfileCard" => {
            let disabled = prop_disabled(node);
            let name = prop_str(node, "displayName")
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| non_empty_or(&best_title(node), "User"));
            let mut card = ProfileCard::new(gpui::ElementId::from(eid.clone()), name);
            if let Some(role) = prop_str(node, "role").filter(|s| !s.trim().is_empty()) {
                card = card.title(role);
            }
            if let Some(bio) = best_body(node).filter(|s| !s.trim().is_empty()) {
                card = card.bio(bio);
            }
            if let Some(p) = prop_str(node, "presence") {
                card = card.presence(parse_presence(Some(&p)));
            }
            if let Some(email) = prop_str(node, "email").filter(|s| !s.trim().is_empty()) {
                card = card.detail(IconName::Mail, email);
            }
            if let Some(loc) = prop_str(node, "location").filter(|s| !s.trim().is_empty()) {
                card = card.detail(IconName::MapPin, loc);
            }
            for (ix, ch) in extract_choices(node).into_iter().enumerate() {
                let action_disabled = disabled || ch.disabled;
                let (v, nid, nt, val) = (
                    view.clone(),
                    nid.clone(),
                    ntype.clone(),
                    ch.value.to_string(),
                );
                card = card.action(
                    Button::new(
                        (gpui::ElementId::from(eid.clone()), format!("act-{ix}")),
                        ch.label,
                    )
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .debug_selector(move || format!("account-profile-card-action-{ix}"))
                    .disabled(action_disabled)
                    .on_click(move |_, _, cx| {
                        emit_event(&v, &nid, &nt, "click", json!(val), cx);
                    }),
                );
            }
            card.into_any_element()
        }
        "account/SessionList" => {
            let disabled = prop_disabled(node);
            let mut seen_current = false;
            let sessions: Vec<Session> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    let device =
                        obj_str(&item, &["label", "device"]).unwrap_or_else(|| "Device".into());
                    let lower = device.to_ascii_lowercase();
                    let icon = if lower.contains("phone")
                        || lower.contains("ios")
                        || lower.contains("android")
                    {
                        IconName::Smartphone
                    } else {
                        IconName::Monitor
                    };
                    let is_curr = obj_bool(&item, "current") && !seen_current;
                    if is_curr {
                        seen_current = true;
                    }
                    Session {
                        key: obj_str(&item, &["value", "id", "key"])
                            .unwrap_or_else(|| format!("sess-{ix}"))
                            .into(),
                        icon,
                        device: device.into(),
                        client: obj_str(&item, &["text", "client"])
                            .unwrap_or_default()
                            .into(),
                        place: obj_str(&item, &["place", "location"])
                            .unwrap_or_default()
                            .into(),
                        seen: obj_str(&item, &["time", "seen"])
                            .unwrap_or_else(|| "Recently".into())
                            .into(),
                        current: is_curr,
                    }
                })
                .collect();
            let (v, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let mut list = SessionList::new(eid, sessions, move |key, _, cx| {
                emit_event(&v, &nid1, &nt1, "ely:action", json!(key.to_string()), cx);
            })
            .disabled(disabled);
            if prop_str(node, "othersAction").is_some() {
                let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
                list = list.on_sign_out_others(move |_, cx| {
                    emit_event(&v, &nid, &nt, "ely:action", json!("sign-out-others"), cx);
                });
            }
            list.into_any_element()
        }
        "account/SignupForm" => {
            let disabled = prop_disabled(node);
            let (v, nid_s, nt) = (view.clone(), nid.clone(), ntype.clone());
            let mut form = SignupForm::new(eid, move |signup, _, cx| {
                emit_event(
                    &v,
                    &nid_s,
                    &nt,
                    "ely:action",
                    json!({ "action": "signup", "name": signup.name.as_ref(), "email": signup.email.as_ref() }),
                    cx,
                );
            })
            .disabled(disabled)
            .busy(prop_bool(node, "busy") || prop_bool(node, "loading"));
            if let Some(terms) = prop_str(node, "termsLabel").filter(|s| !s.trim().is_empty()) {
                form = form.terms(terms);
            }
            if let Some(err) = prop_str(node, "error").filter(|s| !s.trim().is_empty()) {
                form = form.error(err);
            }
            if prop_str(node, "otherAction").is_some() {
                let (v, nid, nt) = (view.clone(), nid.clone(), ntype.clone());
                form = form.on_sign_in(move |_, cx| {
                    emit_event(&v, &nid, &nt, "ely:action", json!("sign-in"), cx);
                });
            }
            form.into_any_element()
        }
        "account/TeamMemberTable" => {
            let disabled = prop_disabled(node);
            let roles = extract_account_roles(node);
            let default_role = roles[0].key.clone();
            let members: Vec<AccountMember> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| AccountMember {
                    key: obj_str(&item, &["value", "id", "key"])
                        .unwrap_or_else(|| format!("mem-{ix}"))
                        .into(),
                    name: obj_str(&item, &["label", "name"])
                        .unwrap_or_else(|| "Member".into())
                        .into(),
                    email: obj_str(&item, &["email"]).unwrap_or_default().into(),
                    role: resolve_role_key(
                        &roles,
                        obj_str(&item, &["role", "text"]).as_deref(),
                        &default_role,
                    ),
                    seen: obj_str(&item, &["time", "seen"]).unwrap_or_default().into(),
                    image: maybe_image(obj_str(&item, &["image", "url"]).as_deref()),
                    owner: obj_bool(&item, "owner"),
                })
                .collect();
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            TeamMemberTable::new(
                eid,
                members,
                roles,
                move |member, role, _, cx| {
                    emit_event(
                        &v1,
                        &nid1,
                        &nt1,
                        "change",
                        json!({ "member": member.as_ref(), "role": role.as_ref() }),
                        cx,
                    );
                },
                move |member, _, cx| {
                    emit_event(
                        &v2,
                        &nid2,
                        &nt2,
                        "ely:action",
                        json!({ "remove": member.as_ref() }),
                        cx,
                    );
                },
            )
            .disabled(disabled)
            .into_any_element()
        }
        "account/InvitationList" => {
            let disabled = prop_disabled(node);
            let roles = extract_account_roles(node);
            let default_role = roles[0].key.clone();
            let invitations: Vec<Invitation> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| Invitation {
                    key: obj_str(&item, &["value", "id", "key"])
                        .unwrap_or_else(|| format!("inv-{ix}"))
                        .into(),
                    email: obj_str(&item, &["email"]).unwrap_or_default().into(),
                    role: resolve_role_key(
                        &roles,
                        obj_str(&item, &["role", "text"]).as_deref(),
                        &default_role,
                    ),
                    sent: obj_str(&item, &["time", "sent"]).unwrap_or_default().into(),
                    expired: obj_bool(&item, "expired"),
                })
                .collect();
            let (v1, nid1, nt1) = (view.clone(), nid.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            let (v3, nid3, nt3) = (view.clone(), nid.clone(), ntype.clone());
            InvitationList::new(
                eid,
                invitations,
                roles,
                move |email, role, _, cx| {
                    emit_event(
                        &v1,
                        &nid1,
                        &nt1,
                        "ely:action",
                        json!({ "action": "invite", "email": email.as_ref(), "role": role.as_ref() }),
                        cx,
                    );
                },
                move |key, _, cx| {
                    emit_event(
                        &v2,
                        &nid2,
                        &nt2,
                        "ely:action",
                        json!({ "action": "resend", "key": key.as_ref() }),
                        cx,
                    );
                },
                move |key, _, cx| {
                    emit_event(
                        &v3,
                        &nid3,
                        &nt3,
                        "ely:action",
                        json!({ "action": "revoke", "key": key.as_ref() }),
                        cx,
                    );
                },
            )
            .disabled(disabled)
            .into_any_element()
        }
        "account/TwoFactorInput" => {
            let disabled = prop_disabled(node);
            let (v1, sk, nt1) = (view.clone(), state_key.clone(), ntype.clone());
            let (v2, nid2, nt2) = (view.clone(), nid.clone(), ntype.clone());
            let failed = prop_f64(node, "failed")
                .filter(|v| v.is_finite() && *v >= 0.0)
                .map(|v| v as usize)
                .unwrap_or(0);
            TwoFactorInput::new(eid, move |code, _, cx| {
                emit_event(&v1, &sk, &nt1, "change", json!(code.to_string()), cx);
            })
            .failed(failed)
            .busy(prop_bool(node, "busy") || prop_bool(node, "loading"))
            .disabled(disabled)
            .on_recovery(move |_, cx| {
                emit_event(&v2, &nid2, &nt2, "ely:action", json!("recovery-code"), cx);
            })
            .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
