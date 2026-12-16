use super::*;

pub(super) fn render_theme_tooling(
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
        "theme/Series" => {
            let theme = cx.theme();
            let items = extract_item_objects(node);
            let mut row = h_stack().flex_wrap().gap_2();
            if items.is_empty() {
                for (ix, &color) in theme.colors.chart.iter().enumerate() {
                    row = row.child(
                        v_stack()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .size(px(36.))
                                    .rounded(theme.radius(Radius::Md))
                                    .bg(color)
                                    .border_1()
                                    .border_color(theme.colors.border),
                            )
                            .child(Caption::new(format!("{}", ix + 1))),
                    );
                }
            } else {
                for (ix, item) in items.iter().enumerate() {
                    let lbl = item
                        .get("label")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("{}", ix + 1));
                    let color = item
                        .get("color")
                        .and_then(Value::as_str)
                        .and_then(parse_hex_color)
                        .unwrap_or_else(|| theme.colors.chart[ix % theme.colors.chart.len()]);
                    row = row.child(
                        v_stack()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .size(px(36.))
                                    .rounded(theme.radius(Radius::Md))
                                    .bg(color)
                                    .border_1()
                                    .border_color(theme.colors.border),
                            )
                            .child(Caption::new(lbl)),
                    );
                }
            }
            row.into_any_element()
        }
        "theme/Shape" => {
            let theme = cx.theme();
            let colors = &theme.colors;
            let radii_row = h_stack().flex_wrap().gap_3().children(
                [
                    (Radius::Sm, "Sm"),
                    (Radius::Md, "Md"),
                    (Radius::Lg, "Lg"),
                    (Radius::Xl, "Xl"),
                ]
                .map(|(r, name)| {
                    v_stack()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .size(px(48.))
                                .rounded(theme.radius(r))
                                .bg(colors.sunken)
                                .border_1()
                                .border_color(colors.border_strong),
                        )
                        .child(Caption::new(name))
                }),
            );
            let elev_row = h_stack().flex_wrap().gap_4().children(
                [
                    (Elevation::Raised, "Raised"),
                    (Elevation::Floating, "Floating"),
                    (Elevation::Modal, "Modal"),
                ]
                .map(|(e, name)| {
                    v_stack()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .w(px(88.))
                                .h(px(48.))
                                .rounded(theme.radius(Radius::Lg))
                                .bg(colors.overlay)
                                .shadow(theme.elevation(e)),
                        )
                        .child(Caption::new(name))
                }),
            );
            v_stack()
                .gap_4()
                .child(radii_row)
                .child(elev_row)
                .into_any_element()
        }
        "theme/Syntax" => {
            let theme = cx.theme();
            let syntax = &theme.colors.syntax;
            let text = "fn answer() -> u32 { let x = 42; x } // truth";
            let color = |c: Hsla| HighlightStyle {
                color: Some(c),
                ..Default::default()
            };
            let spans = [
                (0..2, color(syntax.keyword)),
                (3..9, color(syntax.function)),
                (9..11, color(syntax.punctuation)),
                (12..14, color(syntax.operator)),
                (15..18, color(syntax.type_name)),
                (19..20, color(syntax.punctuation)),
                (21..24, color(syntax.keyword)),
                (25..26, color(syntax.variable)),
                (27..28, color(syntax.operator)),
                (29..31, color(syntax.number)),
                (31..32, color(syntax.punctuation)),
                (35..36, color(syntax.punctuation)),
                (
                    37..45,
                    HighlightStyle {
                        color: Some(syntax.comment),
                        font_style: Some(FontStyle::Italic),
                        ..Default::default()
                    },
                ),
            ];
            div()
                .px_4()
                .py_3()
                .rounded(theme.radius(Radius::Lg))
                .bg(theme.colors.sunken)
                .font_family(theme.mono_family.clone())
                .text_size(theme.text_size(TextSize::Base))
                .text_color(theme.colors.fg)
                .child(StyledText::new(text).with_highlights(spans))
                .into_any_element()
        }
        "theme/ThemeEditor" => {
            let disabled = prop_disabled(node);
            let rtl = prop_bool(node, "rtl");
            let seed = theme_editor_seed(node, ThemeDraft::of(cx.theme()));
            let form_state = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "theme-form"),
                cx,
                |_, _| seed.clone(),
            );
            let form = form_state.read(cx).clone();
            let token_input =
                theme_tokens_input(eid, &form_state, disabled, &sk, &ntype, view, window, cx);
            let st = form_state.clone();
            let v = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let editor = ThemeEditor::new(
                gpui::ElementId::from(eid.clone()),
                form.draft,
                move |next, _, cx| {
                    st.update(cx, |state, cx| {
                        state.draft = next.clone();
                        cx.notify();
                    });
                    let tokens = st.read(cx).tokens.clone();
                    emit_event(
                        &v,
                        &sk1,
                        &nt1,
                        "change",
                        theme_draft_value(next, &tokens),
                        cx,
                    );
                },
            )
            .disabled(disabled)
            .rtl(rtl);
            let mut custom_colors = v_stack().gap_2();
            for (index, color) in form.custom_colors.into_iter().enumerate() {
                let state = form_state.clone();
                let field = token_input.clone();
                let color_token = color.token.clone();
                let color_view = view.clone();
                let color_key = sk.clone();
                let color_type = ntype.clone();
                custom_colors = custom_colors.child(
                    div()
                        .debug_selector({
                            let token = color_token.clone();
                            move || format!("theme-custom-color-{token}")
                        })
                        .flex()
                        .when(rtl, |row| row.flex_row_reverse())
                        .items_center()
                        .gap_2()
                        .child(color.label)
                        .child(
                            ColorPicker::new(
                                gpui::ElementId::from(SharedString::from(format!(
                                    "{eid}-theme-custom-color-{index}"
                                ))),
                                color.color,
                            )
                            .opaque()
                            .disabled(disabled)
                            .on_change(move |next, _, cx| {
                                let hex = theme_hex(next);
                                let form = state.update(cx, |form, cx| {
                                    if let Some(color) = form
                                        .custom_colors
                                        .iter_mut()
                                        .find(|color| color.token == color_token)
                                    {
                                        color.color = next;
                                    }
                                    form.tokens =
                                        replace_theme_token(&form.tokens, &color_token, &hex);
                                    cx.notify();
                                    form.clone()
                                });
                                if field.read(cx).text() != form.tokens {
                                    field.update(cx, |field, cx| {
                                        field.set_text(form.tokens.clone(), cx)
                                    });
                                }
                                emit_event(
                                    &color_view,
                                    &color_key,
                                    &color_type,
                                    "change",
                                    theme_draft_value(&form.draft, &form.tokens),
                                    cx,
                                );
                            }),
                        ),
                );
            }
            let action = prop_str(node, "action").unwrap_or_else(|| "apply-theme".into());
            let restore_action =
                prop_str(node, "restoreAction").unwrap_or_else(|| "restore-theme".into());
            let apply_label = prop_str(node, "actionLabel").unwrap_or_else(|| "Apply theme".into());
            let apply_state = form_state.clone();
            let apply_view = view.clone();
            let apply_key = sk.clone();
            let apply_type = ntype.clone();
            let compact_form =
                cx.theme().touch_mode && window.viewport_size().width < window.rem_size() * 37.5;
            let apply = Button::new(
                SharedString::from(format!("{eid}-theme-apply")),
                apply_label,
            )
            .debug_selector(|| "theme-editor-apply".into())
            .primary()
            .when(compact_form, |button| button.full_width())
            .disabled(disabled)
            .on_click(move |_, _, cx| {
                let form = apply_state.read(cx).clone();
                let form_data = theme_form_data(&form);
                let values = theme_form_values(&form_data);
                emit_event(
                    &apply_view,
                    &apply_key,
                    &apply_type,
                    "ely:action",
                    json!({"action": action, "formData": form_data, "values": values, "submitter": ""}),
                    cx,
                );
            });
            let restore_state = form_state.clone();
            let restore_view = view.clone();
            let restore_key = sk.clone();
            let restore_type = ntype.clone();
            let restore = Button::new(
                SharedString::from(format!("{eid}-theme-restore")),
                "Back to Ely’s theme",
            )
            .debug_selector(|| "theme-editor-restore".into())
            .variant(ButtonVariant::Ghost)
            .when(compact_form, |button| button.full_width())
            .disabled(disabled)
            .on_click(move |_, _, cx| {
                let form = restore_state.read(cx).clone();
                let form_data = theme_form_data(&form);
                let values = theme_form_values(&form_data);
                emit_event(
                    &restore_view,
                    &restore_key,
                    &restore_type,
                    "ely:action",
                    json!({"action": restore_action, "formData": form_data, "values": values, "submitter": ""}),
                    cx,
                );
            });
            let footer = h_stack()
                .gap_2()
                .when(compact_form, |footer| {
                    footer
                        .flex_col()
                        .items_stretch()
                        .gap(cx.theme().touch_spacing())
                })
                .when(rtl && !compact_form, |footer| footer.flex_row_reverse())
                .child(apply)
                .child(restore);
            let layout = v_stack()
                .gap_4()
                .when(cx.theme().touch_mode, |layout| {
                    layout.gap(cx.theme().touch_spacing() * 2.)
                })
                .child(editor)
                .when(!form_state.read(cx).custom_colors.is_empty(), |layout| {
                    layout.child(custom_colors)
                })
                .child(
                    div()
                        .debug_selector(|| "theme-editor-tokens".into())
                        .text_left()
                        .child(Input::new(&token_input)),
                )
                .child(footer);
            if rtl {
                div().w_full().text_right().child(layout).into_any_element()
            } else {
                layout.into_any_element()
            }
        }
        "theme/ThemeImporter" => {
            let disabled = prop_disabled(node);
            if ntype == "theme/SyntaxThemes" {
                let sel_state = window.use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "syn"),
                    cx,
                    |_, _| "Ely".to_owned(),
                );
                let sel = sel_state.read(cx).clone();
                let st = sel_state.clone();
                let v = view.clone();
                let sk1 = sk.clone();
                let nt1 = ntype.clone();
                SyntaxThemePicker::new(
                    gpui::ElementId::from(eid.clone()),
                    syntax_themes(),
                    sel,
                    move |name, _, cx| {
                        st.update(cx, |s, cx| {
                            *s = name.to_owned();
                            cx.notify();
                        });
                        emit_event(&v, &sk1, &nt1, "change", json!(name), cx);
                    },
                )
                .into_any_element()
            } else {
                let v = view.clone();
                let id = nid.clone();
                let nt = ntype.clone();
                ThemeImporter::new(gpui::ElementId::from(eid.clone()), move |theme, _, cx| {
                    if disabled {
                        return;
                    }
                    emit_event(
                        &v,
                        &id,
                        &nt,
                        "ely:action",
                        json!({"name": theme.name, "dark": theme.mode == Mode::Dark}),
                        cx,
                    );
                })
                .disabled(disabled)
                .into_any_element()
            }
        }
        "tooling/A11yChecker" => A11yChecker::new().into_any_element(),
        "tooling/DesignTokenViewer" => DesignTokenViewer::new().into_any_element(),
        "tooling/EventLogger" => {
            let content =
                prop_str(node, "content").unwrap_or_else(|| "Move, press, or type here".into());
            let label = best_label(node);
            let label = if label.trim().is_empty() {
                prop_str(node, "placeholder").unwrap_or_default()
            } else {
                label
            };
            let label = if label.trim().is_empty() {
                "Event target".to_owned()
            } else {
                label
            };
            let value = prop_str(node, "value").unwrap_or_default();
            let placeholder = prop_str(node, "placeholder").unwrap_or_default();
            let input = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "ev-in"),
                cx,
                |window, cx| {
                    let mut input = TextInput::new(window, cx)
                        .label(label.clone())
                        .placeholder(placeholder.clone());
                    if !value.is_empty() {
                        input.set_text(value.clone(), cx);
                    }
                    input.set_disabled(disabled, cx);
                    input
                },
            );
            let theme = cx.theme();
            EventLogger::new(eid.clone())
                .child(
                    div()
                        .p_3()
                        .rounded(theme.radius(Radius::Md))
                        .border_1()
                        .border_color(theme.colors.border)
                        .bg(theme.colors.surface)
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(Caption::new(content))
                        .child(Input::new(&input)),
                )
                .into_any_element()
        }
        "tooling/FPSMeter" => {
            let measuring = window.use_keyed_state(
                (gpui::ElementId::from(eid.clone()), "fps-on"),
                cx,
                |_, _| prop_bool(node, "measuring"),
            );
            let on = *measuring.read(cx);
            let st = measuring.clone();
            let v = view.clone();
            let sk1 = sk.clone();
            let nt1 = ntype.clone();
            let mut row = h_stack().flex_wrap().gap_3().child(
                Switch::new(SharedString::from(format!("{eid}-sw")), on)
                    .label(non_empty_or(&best_label(node), "Measure"))
                    .disabled(disabled)
                    .on_change(move |next, _, cx| {
                        st.update(cx, |m, cx| {
                            *m = next;
                            cx.notify();
                        });
                        emit_event(&v, &sk1, &nt1, "change", json!(next), cx);
                    }),
            );
            if on {
                row = row.child(FpsMeter::new(eid.clone()));
            }
            row.into_any_element()
        }
        "tooling/RenderCounter" => {
            let items = extract_item_objects(node);
            if items.is_empty() {
                let lbl = non_empty_or(&best_label(node), "Renders");
                RenderCounter::new(gpui::ElementId::from(eid.clone()), lbl).into_any_element()
            } else {
                let mut row = h_stack().flex_wrap().gap_3();
                for (ix, item) in items.iter().enumerate() {
                    let lbl = item.get("label").and_then(Value::as_str).unwrap_or("View");
                    row = row.child(RenderCounter::new(
                        SharedString::from(format!("{eid}-rc-{ix}")),
                        lbl.to_owned(),
                    ));
                }
                row.into_any_element()
            }
        }
        _ => return None,
    };
    Some(el)
}
