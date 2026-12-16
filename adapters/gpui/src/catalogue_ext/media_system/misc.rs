use super::*;

pub(super) fn render_misc(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    _view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    let disabled = prop_disabled(node);
    let nid = node.id.clone();
    let ntype = node.node_type.clone();
    let sk = state_key.to_owned();

    let el: AnyElement = match kind {
        "misc/Captcha" => {
            let url = prop_str(node, "url").unwrap_or_default();
            let ratio = parse_ratio(node, 3.0);
            let init_state = match prop_str(node, "state").as_deref() {
                Some("checking") => CaptchaState::Checking,
                Some("wrong") => CaptchaState::Wrong,
                Some("passed") => CaptchaState::Passed,
                _ => CaptchaState::Asking,
            };
            let cap_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "captcha"),
                cx,
                |_, _| init_state,
            );
            let v = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let st1 = cap_state.clone();
            let mut cap = Captcha::new(
                gpui::ElementId::from(eid.clone()),
                img_source(&url),
                ratio,
                move |ans, _, cx| {
                    st1.update(cx, |s, cx| {
                        *s = CaptchaState::Checking;
                        cx.notify();
                    });
                    emit_event(&v, &sk1, &nt1, "change", json!(ans.as_ref()), cx);
                },
            )
            .state(*cap_state.read(cx))
            .disabled(disabled);
            let v2 = view.clone();
            let id2 = nid.clone();
            let nt2 = ntype.clone();
            let st2 = cap_state.clone();
            cap = cap.on_refresh(move |_, cx| {
                st2.update(cx, |s, cx| {
                    *s = CaptchaState::Asking;
                    cx.notify();
                });
                emit_event(&v2, &id2, &nt2, "ely:action", json!("refresh"), cx);
            });
            cap.into_any_element()
        }
        "misc/ExportDialog" => {
            let open_state =
                window.use_keyed_state((gpui::ElementId::from(eid.clone()), "open"), cx, |_, _| {
                    prop_bool(node, "open")
                });
            let is_open = *open_state.read(cx);
            let title = non_empty_or(&best_title(node), &ntype);
            let btn_label = prop_str(node, "actionLabel").unwrap_or_else(|| match ntype.as_str() {
                "misc/CSVImporter" | "misc/ImportDialog" => "Import".into(),
                _ => "Export".into(),
            });
            let st_open = open_state.clone();
            let trigger = Button::new(SharedString::from(format!("{eid}-open")), btn_label)
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .disabled(disabled)
                .on_click(move |_, _, cx| {
                    st_open.update(cx, |o, cx| {
                        *o = true;
                        cx.notify();
                    });
                });
            if !is_open {
                trigger.into_any_element()
            } else if ntype == "misc/CSVImporter" || ntype == "misc/ImportDialog" {
                let mut fields: Vec<ImportField> = parse_json_array(node, "fields")
                    .into_iter()
                    .map(|f| {
                        let name = f.get("label").and_then(Value::as_str).unwrap_or("Field");
                        let req = f.get("required").and_then(Value::as_bool).unwrap_or(false);
                        let field = ImportField::new(name.to_owned());
                        if req { field.required() } else { field }
                    })
                    .collect();
                if fields.is_empty() {
                    fields.push(ImportField::new("Name").required());
                }
                let st_ok = open_state.clone();
                let st_cancel = open_state.clone();
                let v1 = view.clone();
                let id1 = nid.clone();
                let nt1 = ntype.clone();
                let v2 = view.clone();
                let id2 = nid.clone();
                let nt2 = ntype.clone();
                if ntype == "misc/CSVImporter" {
                    let csv =
                        prop_str(node, "csv").unwrap_or_else(|| "Name,Team\nAda,Engines\n".into());
                    v_stack()
                        .gap_2()
                        .child(trigger)
                        .child(CsvImporter::new(
                            gpui::ElementId::from(eid.clone()),
                            title,
                            csv,
                            fields,
                            move |rows, _, cx| {
                                st_ok.update(cx, |o, cx| {
                                    *o = false;
                                    cx.notify();
                                });
                                emit_event(
                                    &v1,
                                    &id1,
                                    &nt1,
                                    "ely:action",
                                    json!({"imported": rows.len()}),
                                    cx,
                                );
                            },
                            move |_, cx| {
                                st_cancel.update(cx, |o, cx| {
                                    *o = false;
                                    cx.notify();
                                });
                                emit_event(&v2, &id2, &nt2, "ely:action", json!("cancel"), cx);
                            },
                        ))
                        .into_any_element()
                } else {
                    let mut cols: Vec<String> = parse_json_array(node, "headers")
                        .into_iter()
                        .filter_map(|v| v.as_str().map(ToOwned::to_owned))
                        .collect();
                    if cols.is_empty() {
                        cols = vec!["Name".into(), "Team".into()];
                    }
                    v_stack()
                        .gap_2()
                        .child(trigger)
                        .child(ImportDialog::new(
                            gpui::ElementId::from(eid.clone()),
                            title,
                            cols,
                            fields,
                            move |map, _, cx| {
                                st_ok.update(cx, |o, cx| {
                                    *o = false;
                                    cx.notify();
                                });
                                emit_event(
                                    &v1,
                                    &id1,
                                    &nt1,
                                    "ely:action",
                                    json!({"mapped": map.len()}),
                                    cx,
                                );
                            },
                            move |_, cx| {
                                st_cancel.update(cx, |o, cx| {
                                    *o = false;
                                    cx.notify();
                                });
                                emit_event(&v2, &id2, &nt2, "ely:action", json!("cancel"), cx);
                            },
                        ))
                        .into_any_element()
                }
            } else {
                let mut formats: Vec<ExportFormat> = parse_json_array(node, "options")
                    .into_iter()
                    .filter_map(|opt| match opt.get("value").and_then(Value::as_str) {
                        Some("pdf") => Some(ExportFormat::Pdf),
                        Some("png") => Some(ExportFormat::Png),
                        Some("csv") => Some(ExportFormat::Csv),
                        Some("json") => Some(ExportFormat::Json),
                        _ => None,
                    })
                    .collect();
                if formats.is_empty() {
                    formats = vec![
                        ExportFormat::Pdf,
                        ExportFormat::Png,
                        ExportFormat::Csv,
                        ExportFormat::Json,
                    ];
                }
                let st_ok = open_state.clone();
                let st_cancel = open_state.clone();
                let v1 = view.clone();
                let id1 = nid.clone();
                let nt1 = ntype.clone();
                let v2 = view.clone();
                let id2 = nid.clone();
                let nt2 = ntype.clone();
                v_stack()
                    .gap_2()
                    .child(trigger)
                    .child(ExportDialog::new(
                        gpui::ElementId::from(eid.clone()),
                        title,
                        formats,
                        move |fmt, _, cx| {
                            st_ok.update(cx, |o, cx| {
                                *o = false;
                                cx.notify();
                            });
                            emit_event(&v1, &id1, &nt1, "ely:action", json!(fmt.extension()), cx);
                        },
                        move |_, cx| {
                            st_cancel.update(cx, |o, cx| {
                                *o = false;
                                cx.notify();
                            });
                            emit_event(&v2, &id2, &nt2, "ely:action", json!("cancel"), cx);
                        },
                    ))
                    .into_any_element()
            }
        }
        "misc/IframeEmbed" => {
            let url = prop_str(node, "url")
                .filter(|u| !u.is_empty())
                .unwrap_or_else(|| "https://example.com".into());
            IframeEmbed::new(
                gpui::ElementId::from(eid.clone()),
                url,
                parse_ratio(node, 16.0 / 9.0),
            )
            .disabled(disabled)
            .into_any_element()
        }
        "misc/LicenseViewer" => {
            let mut packages: Vec<Package> = extract_item_objects(node)
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    Package::new(
                        item.get("label")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .unwrap_or_else(|| format!("package-{ix}")),
                        item.get("version")
                            .and_then(Value::as_str)
                            .unwrap_or("1.0.0")
                            .to_owned(),
                        item.get("license")
                            .and_then(Value::as_str)
                            .unwrap_or("MIT")
                            .to_owned(),
                        item.get("content")
                            .and_then(Value::as_str)
                            .unwrap_or("MIT License")
                            .to_owned(),
                    )
                })
                .collect();
            if packages.is_empty() {
                packages.push(Package::new(
                    "ely-gpui-component",
                    "0.1.0",
                    "MIT",
                    "MIT License",
                ));
            }
            LicenseViewer::new(gpui::ElementId::from(eid.clone()), packages)
                .disabled(disabled)
                .into_any_element()
        }
        "misc/QRCodeScanner" => {
            let ratio = parse_ratio(node, 4.0 / 3.0);
            let v = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let scanner = QrCodeScanner::new(
                gpui::ElementId::from(eid.clone()),
                ratio,
                move |code, _, cx| {
                    emit_event(&v, &sk1, &nt1, "change", json!(code.as_ref()), cx);
                },
            );
            if let Some(res) = prop_str(node, "result").or_else(|| prop_str(node, "value"))
                && !res.is_empty()
            {
                v_stack()
                    .gap_2()
                    .child(scanner)
                    .child(Caption::new(res))
                    .into_any_element()
            } else {
                scanner.into_any_element()
            }
        }
        "misc/Quiz" => {
            if prop_str(node, "mode").as_deref() == Some("flashcards") {
                let mut cards: Vec<(String, String)> = extract_item_objects(node)
                    .into_iter()
                    .map(|item| {
                        (
                            item.get("label")
                                .and_then(Value::as_str)
                                .unwrap_or("Front")
                                .to_owned(),
                            item.get("content")
                                .and_then(Value::as_str)
                                .unwrap_or("Back")
                                .to_owned(),
                        )
                    })
                    .collect();
                if cards.is_empty() {
                    cards.push(("Question".into(), "Answer".into()));
                }
                Flashcards::new(gpui::ElementId::from(eid.clone()), cards)
                    .disabled(disabled)
                    .into_any_element()
            } else {
                let mut questions: Vec<QuizQuestion> = parse_json_array(node, "questions")
                    .into_iter()
                    .map(|q| {
                        let prompt = q
                            .get("label")
                            .or_else(|| q.get("prompt"))
                            .and_then(Value::as_str)
                            .unwrap_or("Question")
                            .to_owned();
                        let opts_arr = q.get("options").and_then(Value::as_array);
                        let mut options: Vec<String> = Vec::new();
                        let mut vals: Vec<String> = Vec::new();
                        if let Some(arr) = opts_arr {
                            for (ix, o) in arr.iter().enumerate() {
                                if let Some(s) = o.as_str() {
                                    options.push(s.to_owned());
                                    vals.push(ix.to_string());
                                } else if let Some(obj) = o.as_object() {
                                    let lbl = obj
                                        .get("label")
                                        .and_then(Value::as_str)
                                        .unwrap_or("Option");
                                    let val = obj
                                        .get("value")
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                        .unwrap_or_else(|| ix.to_string());
                                    options.push(lbl.to_owned());
                                    vals.push(val);
                                }
                            }
                        }
                        while options.len() < 2 {
                            let ix = options.len();
                            options.push(format!("Option {}", ix + 1));
                            vals.push(ix.to_string());
                        }
                        let right = q
                            .get("correctValue")
                            .and_then(Value::as_str)
                            .and_then(|cv| {
                                vals.iter()
                                    .position(|v| v == cv)
                                    .or_else(|| cv.parse::<usize>().ok())
                            })
                            .unwrap_or(0)
                            .min(options.len() - 1);
                        QuizQuestion::new(prompt, options, right)
                    })
                    .collect();
                if questions.is_empty() {
                    questions.push(QuizQuestion::new(
                        non_empty_or(&best_label(node), "Question"),
                        ["Yes", "No"],
                        0,
                    ));
                }
                let v = view.clone();
                let id = nid.clone();
                let nt = ntype.clone();
                Quiz::new(gpui::ElementId::from(eid.clone()), questions)
                    .disabled(disabled)
                    .on_score(move |right, total, _, cx| {
                        emit_event(
                            &v,
                            &id,
                            &nt,
                            "change",
                            json!({"right": right, "total": total}),
                            cx,
                        );
                    })
                    .into_any_element()
            }
        }
        "misc/UnitConverter" => {
            let Some(config) = ConversionState::new(node) else {
                return Some(
                    Label::new("Invalid conversion categories, units, or rates.")
                        .into_any_element(),
                );
            };
            let state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "conversion"),
                cx,
                |_, _| config.clone(),
            );
            state.update(cx, |state, _| {
                state.sync(config);
            });
            let initial = prop_str(node, "value").unwrap_or_else(|| "1".into());
            let event_state = state.clone();
            let (v, key, nt) = (view.clone(), sk.clone(), ntype.clone());
            let held = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "conversion-input"),
                cx,
                |window, cx| {
                    let input = cx.new(|cx| {
                        let mut input = TextInput::new(window, cx).label("Value");
                        input.set_text(initial.clone(), cx);
                        input
                    });
                    let subscription =
                        cx.subscribe(&input, move |_, input, event: &InputEvent, cx| {
                            if *event == InputEvent::Changed {
                                let state = event_state.read(cx);
                                let payload = state.payload(input.read(cx).text());
                                emit_event(&v, &key, &nt, "change", payload, cx);
                            }
                        });
                    ConversionInput {
                        input,
                        initial: initial.clone(),
                        _subscription: subscription,
                    }
                },
            );
            let input = held.read(cx).input.clone();
            let reset = held.read(cx).initial != initial;
            if reset {
                held.update(cx, |held, _| held.initial = initial.clone());
            }
            input.update(cx, |input, cx| {
                if input.is_disabled() != disabled {
                    input.set_disabled(disabled, cx);
                }
                if reset {
                    input.set_text(initial, cx);
                }
            });
            let selected = state.read(cx).selected.clone();
            let units = state.read(cx).units().to_vec();
            let result =
                conversion_value(input.read(cx).text(), &selected.from, &selected.to, &units);
            let (category_state, category_input) = (state.clone(), input.clone());
            let (v, key, nt) = (view.clone(), sk.clone(), ntype.clone());
            let category_select = Select::new(
                SharedString::from(format!("{eid}-category")),
                state.read(cx).categories.iter().map(|category| {
                    conversion_choice(node, "category", &category.key, &category.label)
                }),
            )
            .label("Category")
            .selected(selected.category.clone())
            .disabled(disabled)
            .on_change(move |next: &SharedString, _, cx| {
                let payload = category_state.update(cx, |state, cx| {
                    state.select_category(next);
                    cx.notify();
                    state.payload(category_input.read(cx).text())
                });
                emit_event(&v, &key, &nt, "change", payload, cx);
            });
            let mut selectors = h_stack().gap_2();
            for (side, selected) in [("from", selected.from.clone()), ("to", selected.to.clone())] {
                let (state, input) = (state.clone(), input.clone());
                let (v, key, nt) = (view.clone(), sk.clone(), ntype.clone());
                selectors = selectors.child(
                    Select::new(
                        SharedString::from(format!("{eid}-{side}")),
                        units
                            .iter()
                            .map(|unit| conversion_choice(node, side, &unit.key, &unit.label)),
                    )
                    .label(if side == "from" { "From" } else { "To" })
                    .selected(selected)
                    .disabled(disabled || units.is_empty())
                    .on_change(move |next: &SharedString, _, cx| {
                        let payload = state.update(cx, |state, cx| {
                            if side == "from" {
                                state.selected.from = next.to_string();
                            } else {
                                state.selected.to = next.to_string();
                            }
                            cx.notify();
                            state.payload(input.read(cx).text())
                        });
                        emit_event(&v, &key, &nt, "change", payload, cx);
                    }),
                );
            }
            let (v, key, nt) = (view.clone(), sk.clone(), ntype.clone());
            let swap_input = input.clone();
            v_stack()
                .gap_2()
                .child(
                    div()
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("unit-converter-{id}-category")
                        })
                        .child(category_select),
                )
                .child(
                    div()
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("unit-converter-{id}-input")
                        })
                        .child(Input::new(&input)),
                )
                .child(selectors)
                .child(
                    Button::new(SharedString::from(format!("{eid}-swap")), "Swap units")
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("unit-converter-{id}-swap")
                        })
                        .disabled(disabled || units.is_empty())
                        .on_click(move |_, _, cx| {
                            let payload = state.update(cx, |state, cx| {
                                state.swap();
                                cx.notify();
                                state.payload(swap_input.read(cx).text())
                            });
                            emit_event(&v, &key, &nt, "change", payload, cx);
                        }),
                )
                .child(Label::new(conversion_output(
                    result,
                    units
                        .iter()
                        .find(|unit| unit.key == selected.to)
                        .map(|unit| unit.symbol.as_str())
                        .unwrap_or(""),
                )))
                .into_any_element()
        }
        "misc/WebView" => {
            let src = if let Some(url) = prop_str(node, "url").filter(|u| !u.is_empty()) {
                WebSource::Url(url.into())
            } else {
                let html = prop_str(node, "html")
                    .or_else(|| best_body(node))
                    .unwrap_or_else(|| "<html><body><p>Preview</p></body></html>".into());
                WebSource::Html(html.into())
            };
            div()
                .w_full()
                .h(px(220.))
                .child(WebView::new(gpui::ElementId::from(eid.clone()), src))
                .into_any_element()
        }
        _ => return None,
    };
    Some(el)
}
