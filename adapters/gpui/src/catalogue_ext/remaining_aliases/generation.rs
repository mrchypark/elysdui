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
        "generative/DatasetViewer" | "generative/ImageGenerationPanel"
    ) {
        return None;
    }
    let disabled = prop_disabled(node);
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();
    let id = gpui::ElementId::from(eid.clone());

    let el: AnyElement = match kind {
        // ---------------- generative ----------------
        "generative/DatasetViewer" => {
            let items = extract_item_objects(node);
            let mut used_keys = BTreeSet::new();
            let mut details = BTreeMap::<SharedString, (String, String, String)>::new();
            let cols = vec![
                Column::new("prompt", "Prompt"),
                Column::new("answer", "Answer"),
                Column::new("split", "Split"),
                Column::new("tokens", "Tokens").end(),
            ];
            let rows: Vec<Row> = items
                .iter()
                .enumerate()
                .map(|(ix, it)| {
                    let sample = obj_str(it, &["value"]).unwrap_or_default();
                    let stem = if sample.is_empty() {
                        format!("sample-{ix}")
                    } else {
                        sample.clone()
                    };
                    let mut key = stem.clone();
                    let mut suffix = 2usize;
                    while !used_keys.insert(key.clone()) {
                        key = format!("{stem}-{suffix}");
                        suffix += 1;
                    }
                    let prompt = obj_str(it, &["label"]).unwrap_or_default();
                    let answer = obj_str(it, &["content"]).unwrap_or_default();
                    let split = obj_str(it, &["status"]).unwrap_or_default();
                    let tokens = obj_str(it, &["tokens"]).unwrap_or_default();
                    let token_cell = Cell::IntegerText {
                        value: it.get("tokens").and_then(Value::as_i64).unwrap_or(0),
                        text: tokens.clone().into(),
                    };
                    details.insert(key.clone().into(), (sample, prompt.clone(), answer.clone()));
                    Row::new(
                        key,
                        vec![
                            Cell::Text(prompt.into()),
                            Cell::Text(answer.into()),
                            Cell::Tag(split.into(), Tone::Neutral),
                            token_cell,
                        ],
                    )
                })
                .collect();
            let dataset_disabled = view_state.control_is_disabled(node, state_key);
            let page_size = prop_f64(node, "pageSize")
                .filter(|value| value.is_finite())
                .map(|value| value.floor())
                .filter(|value| *value != 0.)
                .map(|value| {
                    if value.is_sign_negative() {
                        1
                    } else {
                        (value.min(usize::MAX as f64) as usize).max(1)
                    }
                })
                .unwrap_or(5);
            let state = window.use_keyed_state(
                SharedString::from(format!("{eid}-dataset-viewer-ui")),
                cx,
                |_, _| DatasetViewerUiState::default(),
            );
            let state_snapshot = state.read(cx).clone();
            let label = prop_str(node, "label").unwrap_or_default();
            let placeholder =
                prop_str(node, "placeholder").unwrap_or_else(|| "Filter training samples".into());
            let filter = held_dataset_viewer_filter(
                SharedString::from(format!("{eid}-dataset-viewer-filter")),
                &label,
                &placeholder,
                dataset_disabled,
                state_key,
                window,
                cx,
                view,
            );
            let query = filter.read(cx).text().to_owned();
            let detail_records = Rc::new(details);
            let drawn_details = detail_records.clone();
            let detail_id = id.clone();
            let mut table = DataTable::new((id.clone(), "dataset-table"), cols)
                .rows(rows)
                .query(query)
                .sorts(state_snapshot.sorts.iter().map(|(column, rising)| SortKey {
                    column: column.clone(),
                    rising: *rising,
                }))
                .paged(page_size)
                .disabled(dataset_disabled)
                .detail(move |key, window, cx| {
                    let (_, prompt, answer) = drawn_details.get(key).cloned().unwrap_or_default();
                    let rem = window.rem_size();
                    let inset = cx
                        .theme()
                        .touch_minimum(cx.theme().control_height(ControlSize::Md).to_pixels(rem))
                        + rems(0.75).to_pixels(rem)
                        + px(24.);
                    let width = (window.viewport_size().width - inset).max(px(1.));
                    let prompt_selector = key.clone();
                    let answer_selector = key.clone();
                    v_stack()
                        .w(width)
                        .max_w_full()
                        .min_w_0()
                        .text_size(cx.theme().text_size(TextSize::Sm))
                        .gap_1()
                        .child(div().font_weight(gpui::FontWeight::MEDIUM).child("Prompt"))
                        .child(
                            div()
                                .id((detail_id.clone(), format!("prompt-{key}")))
                                .max_w_full()
                                .whitespace_normal()
                                .debug_selector(move || format!("dataset-prompt-{prompt_selector}"))
                                .role(Role::Label)
                                .aria_label(format!("Full prompt: {prompt}"))
                                .child(prompt),
                        )
                        .child(div().font_weight(gpui::FontWeight::MEDIUM).child("Answer"))
                        .child(
                            div()
                                .id((detail_id.clone(), format!("answer-{key}")))
                                .max_w_full()
                                .whitespace_normal()
                                .debug_selector(move || format!("dataset-answer-{answer_selector}"))
                                .role(Role::Label)
                                .aria_label(format!("Full answer: {answer}"))
                                .child(answer),
                        )
                        .into_any_element()
                });
            let (sort_owner, sort_state, sort_node, sort_type) = (
                view.clone(),
                state.clone(),
                state_key.to_owned(),
                ntype.clone(),
            );
            table = table.on_sort_request(move |key, join, _, cx| {
                let key = key.clone();
                let _ = sort_owner.update(cx, |view, cx| {
                    if !dataset_viewer_enabled(view, &sort_node) {
                        return;
                    }
                    let sorts = sort_state.read(cx).sorts.clone();
                    let next = next_dataset_sorts(&sorts, &key, join);
                    sort_state.update(cx, |state, cx| {
                        state.sorts = next.clone();
                        cx.notify();
                    });
                    emit_dataset_viewer_change(
                        view,
                        &sort_node,
                        &sort_type,
                        json!({"sorts": next.into_iter().map(|(key, rising)| json!({"key": key, "direction": if rising { 1 } else { -1 }})).collect::<Vec<_>>() }),
                        cx,
                    );
                });
            });
            let (page_owner, page_node, page_type) =
                (view.clone(), state_key.to_owned(), ntype.clone());
            table = table.on_page_change(move |page, _, _, cx| {
                let _ = page_owner.update(cx, |view, cx| {
                    emit_dataset_viewer_change(
                        view,
                        &page_node,
                        &page_type,
                        json!({"page": page}),
                        cx,
                    );
                });
            });
            let (detail_owner, detail_node, detail_type, detail_records) = (
                view.clone(),
                state_key.to_owned(),
                ntype.clone(),
                detail_records.clone(),
            );
            table = table.on_detail_change(move |key, open, _, cx| {
                let key = key.clone();
                let _ = detail_owner.update(cx, |view, cx| {
                    let sample = detail_records
                        .get(&key)
                        .map(|(sample, _, _)| sample.clone())
                        .unwrap_or_default();
                    emit_dataset_viewer_change(
                        view,
                        &detail_node,
                        &detail_type,
                        json!({"sample": sample, "open": open}),
                        cx,
                    );
                });
            });
            let mut root = v_stack().w_full().gap_2();
            if !prop_bool(node, "hideHeader") {
                if let Some(title) = prop_str(node, "title").filter(|value| !value.is_empty()) {
                    root = root.child(
                        div()
                            .id((id.clone(), "title"))
                            .debug_selector(|| "dataset-viewer-title".into())
                            .role(Role::Heading)
                            .aria_label(title.clone())
                            .text_size(cx.theme().text_size(TextSize::Base))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .min_w_0()
                            .max_w_full()
                            .whitespace_normal()
                            .child(title),
                    );
                }
                if let Some(description) =
                    prop_str(node, "description").filter(|value| !value.is_empty())
                {
                    root = root.child(
                        div()
                            .id((id.clone(), "description"))
                            .role(Role::Label)
                            .aria_label(description.clone())
                            .text_size(cx.theme().text_size(TextSize::Sm))
                            .text_color(cx.theme().colors.fg_muted)
                            .min_w_0()
                            .max_w_full()
                            .whitespace_normal()
                            .child(description),
                    );
                }
            }
            if !prop_bool(node, "hideFilter") {
                root = root.child(
                    h_stack()
                        .w_full()
                        .min_w_0()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .min_w_0()
                                .max_w_full()
                                .whitespace_normal()
                                .text_size(cx.theme().text_size(TextSize::Sm))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .child(label),
                        )
                        .child(
                            div()
                                .w(rems(14.))
                                .max_w_full()
                                .min_w_0()
                                .debug_selector(|| "dataset-viewer-filter".into())
                                .child(Input::new(&filter)),
                        )
                        .debug_selector(|| "dataset-viewer-filter-row".into()),
                );
            }
            root.child(
                div()
                    .id((id.clone(), "dataset-table-scroll"))
                    .debug_selector(|| "dataset-viewer-table-scroll".into())
                    .w_full()
                    .min_w_0()
                    .overflow_x_scroll()
                    .child(table),
            )
            .into_any_element()
        }

        "generative/ImageGenerationPanel" => {
            let prompt_key = sk.clone();
            let seed_key = format!("{sk}:seed");
            let negative_key = format!("{sk}:negativePrompt");
            let style_key = format!("{sk}:style");
            let ratio_key = format!("{sk}:aspectRatio");
            let prompt_in = held_input(
                SharedString::from(format!("{eid}-gen-prompt")),
                &prop_str(node, "value").unwrap_or_default(),
                "Describe an image",
                Some((2, 4)),
                disabled,
                view_state,
                &sk,
                &ntype,
                window,
                cx,
                view,
            );
            let seed_in = held_input(
                SharedString::from(format!("{eid}-gen-seed")),
                &prop_str(node, "seed").unwrap_or_default(),
                "Seed",
                None,
                disabled,
                view_state,
                &seed_key,
                &ntype,
                window,
                cx,
                view,
            );
            let actions_blocked = disabled;
            let rtl = prop_bool(node, "rtl");
            let option_objects = arr_objs(node, "options");
            let presets: Vec<StylePreset> = option_objects
                .iter()
                .map(|o| StylePreset {
                    key: obj_str(o, &["value"]).unwrap_or_default().into(),
                    name: obj_str(&o, &["label"])
                        .unwrap_or_else(|| "Style".into())
                        .into(),
                    picture: obj_str(&o, &["url"]).map(Into::into),
                })
                .collect();
            let selected_style = view_state
                .value(&style_key)
                .and_then(Value::as_str)
                .filter(|style| !style.is_empty())
                .map(SharedString::from)
                .or_else(|| {
                    prop_str(node, "style")
                        .filter(|style| !style.is_empty())
                        .map(Into::into)
                })
                .or_else(|| {
                    option_objects
                        .iter()
                        .find(|option| obj_bool(option, "selected"))
                        .and_then(|option| obj_str(option, &["value"]))
                        .map(Into::into)
                })
                .unwrap_or_default();
            let disabled_style_indices: Vec<usize> = option_objects
                .iter()
                .enumerate()
                .filter_map(|(index, option)| obj_bool(option, "disabled").then_some(index))
                .collect();
            let initial_negative: Vec<SharedString> = view_state
                .value(&negative_key)
                .and_then(Value::as_array)
                .map(|values| {
                    values
                        .iter()
                        .filter_map(Value::as_str)
                        .map(SharedString::from)
                        .collect()
                })
                .unwrap_or_else(|| {
                    prop_str(node, "negativePrompt")
                        .unwrap_or_default()
                        .split(',')
                        .map(str::trim)
                        .filter(|tag| !tag.is_empty())
                        .map(SharedString::from)
                        .collect()
                });
            let raw_ratios = arr_objs(node, "ratios");
            let ratios: Vec<AspectRatioOption> = raw_ratios
                .iter()
                .map(|ratio| {
                    let value = obj_str(ratio, &["value"]).unwrap_or_default();
                    let shape = value
                        .split_once(':')
                        .and_then(|(width, height)| {
                            Some((
                                width.trim().parse::<u32>().ok()?,
                                height.trim().parse::<u32>().ok()?,
                            ))
                        })
                        .filter(|(width, height)| *width > 0 && *height > 0);
                    AspectRatioOption {
                        label: obj_str(ratio, &["label"])
                            .unwrap_or_else(|| value.clone())
                            .into(),
                        value: value.into(),
                        shape,
                    }
                })
                .collect();
            let selected_ratio = view_state
                .value(&ratio_key)
                .and_then(Value::as_str)
                .map(SharedString::from)
                .or_else(|| prop_str(node, "aspectRatio").map(Into::into))
                .unwrap_or_default();
            let v1 = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let v2 = view.clone();
            let sk2 = ratio_key.clone();
            let nt2 = ntype.clone();
            let v3 = view.clone();
            let sk3 = style_key.clone();
            let nt3 = ntype.clone();
            let v4 = view.clone();
            let sk4 = prompt_key.clone();
            let nt4 = ntype.clone();
            let v5 = view.clone();
            let sk5 = negative_key.clone();
            let nt5 = ntype.clone();
            let ratio_control = if raw_ratios.is_empty() {
                let ratio_in = held_input(
                    SharedString::from(format!("{eid}-gen-ratio")),
                    selected_ratio.as_ref(),
                    "Aspect ratio",
                    None,
                    disabled,
                    view_state,
                    &ratio_key,
                    &ntype,
                    window,
                    cx,
                    view,
                );
                Input::new(&ratio_in).into_any_element()
            } else if ratios.is_empty() {
                Label::new("No aspect ratio choices").into_any_element()
            } else {
                let picker =
                    AspectRatioPicker::choices((id.clone(), "ratio"), ratios, selected_ratio)
                        .disabled(actions_blocked)
                        .rtl(rtl)
                        .on_choice(move |value, _, cx| {
                            emit_event(&v2, &sk2, &nt2, "change", json!(value.to_string()), cx);
                        });
                picker.into_any_element()
            };
            let enhance_action =
                prop_str(node, "enhanceAction").unwrap_or_else(|| "enhance-prompt".into());
            let generate_action = prop_str(node, "action").unwrap_or_else(|| "generate".into());
            let required = prop_bool(node, "required");
            let prompt_empty = prompt_in.read(cx).text().trim().is_empty();
            let suggestion_prop = prop_str(node, "suggestion")
                .filter(|suggestion| !suggestion.is_empty())
                .map(SharedString::from);
            let seen_suggestion =
                window.use_keyed_state((id.clone(), "gen-suggestion-prop"), cx, |_, _| {
                    suggestion_prop.clone()
                });
            let offered_suggestion =
                window.use_keyed_state((id.clone(), "gen-suggestion-offer"), cx, |_, _| {
                    suggestion_prop.clone()
                });
            if seen_suggestion.read(cx).as_ref() != suggestion_prop.as_ref() {
                seen_suggestion.update(cx, |seen, _| *seen = suggestion_prop.clone());
                offered_suggestion.update(cx, |offered, _| *offered = suggestion_prop.clone());
            }
            let mut enhancer = PromptEnhancer::new((id.clone(), "enh"), &prompt_in)
                .enhancing(prop_str(node, "enhancing").as_deref() == Some("true"));
            if let Some(suggestion) = offered_suggestion.read(cx).clone() {
                enhancer = enhancer.suggestion(suggestion);
            }
            let form_prompt = prompt_in.clone();
            let form_seed = seed_in.clone();
            let submit_node = node.clone();
            let submit_seed_key = seed_key.clone();
            let dismiss_suggestion = offered_suggestion.clone();
            let refresh_suggestion = view.clone();
            let mut panel = v_stack().gap_3();
            if !prop_bool(node, "hideHeader") {
                if let Some(title) = prop_str(node, "title").filter(|title| !title.is_empty()) {
                    panel = panel.child(
                        div()
                            .id((id.clone(), "header-title"))
                            .role(Role::Heading)
                            .aria_label(title.clone())
                            .child(Title::new(title)),
                    );
                }
                if let Some(description) =
                    prop_str(node, "description").filter(|description| !description.is_empty())
                {
                    panel = panel.child(
                        div()
                            .id((id.clone(), "header-description"))
                            .role(Role::Label)
                            .aria_label(description.clone())
                            .child(Paragraph::new(description)),
                    );
                }
            }
            let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
            direction
                .align(
                    panel
                        .child(Label::new("Prompt"))
                        .child(
                            enhancer
                                .on_enhance(move |p, _, cx| {
                                    emit_event(
                                        &v1,
                                        &sk1,
                                        &nt1,
                                        "ely:action",
                                        json!({"action": enhance_action, "value": p}),
                                        cx,
                                    );
                                })
                                .on_resolve(move |_, _, cx| {
                                    dismiss_suggestion.update(cx, |offered, cx| {
                                        *offered = None;
                                        cx.notify();
                                    });
                                    let _ = refresh_suggestion.update(cx, |_, cx| cx.notify());
                                }),
                        )
                        .child(Label::new("Shape"))
                        .child(ratio_control)
                        .when(!presets.is_empty(), |panel| {
                            panel.child(Label::new("Style")).child(
                                StylePresetPicker::new(
                                    (id.clone(), "style"),
                                    presets,
                                    selected_style,
                                )
                                .disabled(actions_blocked)
                                .disabled_indices(disabled_style_indices)
                                .rtl(rtl)
                                .on_select(move |k, _, cx| {
                                    emit_event(&v3, &sk3, &nt3, "change", json!(k.to_string()), cx);
                                }),
                            )
                        })
                        .child(Label::new("Leave out"))
                        .child(
                            TagInput::new((id.clone(), "negative"), initial_negative)
                                .placeholder("A word, then Enter")
                                .disabled(disabled)
                                .rtl(rtl)
                                .on_change(move |tags, _, cx| {
                                    let tags: Vec<String> =
                                        tags.iter().map(ToString::to_string).collect();
                                    emit_event(&v5, &sk5, &nt5, "change", json!(tags), cx);
                                }),
                        )
                        .child(Label::new("Seed"))
                        .child(
                            v_stack()
                                .gap_2()
                                .child(SeedInput::new((id.clone(), "seed"), &seed_in).rtl(rtl))
                                .child(
                                    Button::new(
                                        (id, "go"),
                                        prop_str(node, "actionLabel")
                                            .unwrap_or_else(|| "Generate".into()),
                                    )
                                    .primary()
                                    .full_width()
                                    .debug_selector(|| "generative-generate".into())
                                    .disabled(actions_blocked || (required && prompt_empty))
                                    .on_click(
                                        move |_, _, cx| {
                                            if actions_blocked || (required && prompt_empty) {
                                                return;
                                            }
                                            let prompt = form_prompt.read(cx).text().to_owned();
                                            let seed = form_seed.read(cx).text().to_owned();
                                            let _ = v4.update(cx, |view, cx| {
                                                let mut current = view.values().clone();
                                                current.insert(sk4.clone(), json!(prompt));
                                                current
                                                    .insert(submit_seed_key.clone(), json!(seed));
                                                let form_data =
                                                    crate::runtime::successful_controls(
                                                        &submit_node,
                                                        &current,
                                                    )
                                                    .into_iter()
                                                    .map(|(name, values)| {
                                                        (
                                                            name,
                                                            values
                                                                .into_iter()
                                                                .next()
                                                                .unwrap_or(Value::Null),
                                                        )
                                                    })
                                                    .collect::<Map<String, Value>>();
                                                view.trigger_event(
                                                    &sk4,
                                                    &nt4,
                                                    "ely:action",
                                                    json!({
                                                        "action": generate_action,
                                                        "formData": form_data
                                                    }),
                                                    cx,
                                                );
                                            });
                                        },
                                    ),
                                ),
                        ),
                )
                .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
