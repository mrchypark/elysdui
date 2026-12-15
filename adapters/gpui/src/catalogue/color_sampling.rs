use super::*;
use ely_gpui_component::forms::EyeDropper;

fn color_value(color: Rgba) -> Option<String> {
    let channels = [color.r, color.g, color.b, color.a];
    if channels
        .iter()
        .any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))
    {
        return None;
    }
    let [r, g, b, a] = channels.map(|v| (v * 255.0).round() as u8);
    Some(if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    })
}

pub(super) fn render(
    state: &CatalogueView,
    node: &ScreenNode,
    eid: &SharedString,
    key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &gpui::WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_bool(node, "disabled")
        || prop_bool(node, "ariaDisabled")
        || prop_bool(node, "readonly");
    let current = state
        .values
        .get(key)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| prop_str(node, "value"))
        .unwrap_or_default();
    let label = prop_str(node, "actionLabel")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "Pick screen color".into());
    let initial: Rgba = parse_color_hsla(&current, Hsla::default()).into();
    let generation = state.generation;
    let version = state.render_versions.get(&node.id).copied();
    let (v, id, kind) = (view.clone(), key.to_owned(), node.node_type.clone());
    let mut picker = EyeDropper::new((gpui::ElementId::from(eid.clone()), "sample"))
        .label(label)
        .disabled(disabled)
        .on_pick(move |color, _, cx| {
            let Some(value) = color_value(color.into()) else {
                return;
            };
            let _ = v.update(cx, |state, cx| {
                if state.generation == generation
                    && state.render_versions.get(&id).copied() == version
                {
                    state.trigger_event(&id, &kind, "change", json!(value), cx);
                }
            });
        });
    let (requested_view, requested_id, requested_kind) =
        (view.clone(), key.to_owned(), node.node_type.clone());
    picker = picker.on_activate(move |_, cx| {
        let _ = requested_view.update(cx, |state, cx| {
            state.trigger_event(
                &requested_id,
                &requested_kind,
                "ely:action",
                json!({"action":"sample-color", "value":current}),
                cx,
            );
        });
    });
    if let Some(host) = state.color_picker.clone() {
        let (v, id, kind) = (view.clone(), key.to_owned(), node.node_type.clone());
        picker = picker.on_request_sample(move |window, cx| {
            let task = host(ColorPickerRequest { initial }, cx);
            let (v, id, kind) = (v.clone(), id.clone(), kind.clone());
            window
                .spawn(cx, async move |cx| {
                    let result = task.await;
                    let _ = cx.update(|_, cx| {
                        let _ = v.update(cx, |state, cx| {
                            if state.generation != generation
                                || state.render_versions.get(&id).copied() != version
                                || state.locked_keys.contains(&id)
                            {
                                return;
                            }
                            match result {
                                Ok(Some(color)) => match color_value(color) {
                                    Some(value) => {
                                        state.trigger_event(&id, &kind, "change", json!(value), cx)
                                    }
                                    None => {
                                        state.last_error = Some(
                                            "Native color picker returned invalid sRGB components."
                                                .into(),
                                        );
                                        cx.notify();
                                    }
                                },
                                Ok(None) => {}
                                Err(error) => {
                                    state.last_error = Some(error);
                                    cx.notify();
                                }
                            }
                        });
                    });
                })
                .detach();
        });
    }
    let mut body = v_stack().gap_2();
    let has_swatches = ["options", "swatches"].iter().any(|key| {
        node.props
            .get(*key)
            .and_then(Value::as_array)
            .is_some_and(|items| !items.is_empty())
    });
    if has_swatches {
        let mut swatches = node.clone();
        swatches.props.remove("caption");
        if let Some(element) = state.render_specific_node(
            "forms/ColorSwatch",
            &swatches,
            eid,
            key,
            "",
            window,
            cx,
            view,
        ) {
            body = body.child(element);
        }
    }
    let selector = format!("catalogue-eyedropper-{key}");
    body.child(picker.debug_selector(move || selector))
        .when_some(prop_str(node, "caption"), |body, caption| {
            body.child(Caption::new(caption))
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::color_value;
    use gpui::Rgba;

    #[test]
    fn native_color_serialization_preserves_alpha_and_rejects_invalid_values() {
        assert_eq!(
            color_value(Rgba {
                r: 1.,
                g: 0.,
                b: 0.,
                a: 1.
            }),
            Some("#ff0000".into())
        );
        assert_eq!(
            color_value(Rgba {
                r: 0.,
                g: 1.,
                b: 0.,
                a: 0.5
            }),
            Some("#00ff0080".into())
        );
        assert!(
            color_value(Rgba {
                r: f32::NAN,
                g: 0.,
                b: 0.,
                a: 1.
            })
            .is_none()
        );
    }
}
