use super::*;
use ely_gpui_component::forms::{NumberInput, Select};

fn finite(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(value_to_f64)
        .filter(|value| value.is_finite())
}

fn changed(
    view: &gpui::WeakEntity<CatalogueView>,
    key: &str,
    kind: &str,
    field: Option<&str>,
    value: Value,
    initial: &Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |state, cx| {
        let value = match field {
            Some(field) => {
                let mut fields = state
                    .value(key)
                    .and_then(Value::as_object)
                    .cloned()
                    .or_else(|| initial.as_object().cloned())
                    .unwrap_or_default();
                fields.insert(field.to_owned(), value);
                Value::Object(fields)
            }
            None => value,
        };
        state.trigger_event(key, kind, "change", value, cx);
    });
}

pub(super) fn render(
    state: &CatalogueView,
    node: &ScreenNode,
    eid: &SharedString,
    key: &str,
    _window: &mut Window,
    _cx: &mut App,
    view: &gpui::WeakEntity<CatalogueView>,
) -> AnyElement {
    let blocked =
        prop_disabled(node) || prop_bool(node, "readonly") || state.locked_keys.contains(key);
    let mut body = div().flex().flex_wrap().gap_2().min_w_0();
    let parts = node.props.get("durationParts").and_then(Value::as_array);
    if let Some(parts) = parts.filter(|parts| !parts.is_empty()) {
        let mut initial = serde_json::Map::new();
        let mut fields = Vec::new();
        for (index, part) in parts.iter().enumerate() {
            let Some(name) = part
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
            else {
                return Label::new("A duration part requires a name.").into_any_element();
            };
            if initial.contains_key(name) {
                return Label::new("Duration part names must be unique.").into_any_element();
            }
            let max = finite(part.get("max")).unwrap_or(f64::MAX).max(0.0);
            let value = finite(state.value(key).and_then(|value| value.get(name)))
                .or_else(|| finite(part.get("value")))
                .unwrap_or(0.0)
                .clamp(0.0, max);
            initial.insert(name.to_owned(), json!(value));
            fields.push((
                index,
                name.to_owned(),
                part.get("label")
                    .and_then(Value::as_str)
                    .unwrap_or(name)
                    .to_owned(),
                value,
                max,
            ));
        }
        let initial = Value::Object(initial);
        for (index, name, label, value, max) in fields {
            let (v, k, kind, seed) = (
                view.clone(),
                key.to_owned(),
                node.node_type.clone(),
                initial.clone(),
            );
            let id: SharedString = format!("{eid}-duration-{index}").into();
            let control = NumberInput::new(id.clone(), value)
                .range(0.0, max)
                .step(1.0)
                .precision(0)
                .disabled(blocked)
                .on_change(move |value, _, cx| {
                    changed(&v, &k, &kind, Some(&name), json!(value), &seed, cx)
                });
            body = body.child(
                div()
                    .flex_1()
                    .flex_basis(gpui::rems(6.))
                    .min_w_0()
                    .max_w_full()
                    .child(FormField::new(id, label).child(control)),
            );
        }
    } else {
        let mut unit_node = node.clone();
        if let Some(options) = node
            .props
            .get("unitsOptions")
            .and_then(Value::as_array)
            .filter(|options| !options.is_empty())
        {
            unit_node
                .props
                .insert("options".into(), Value::Array(options.clone()));
        }
        let choices = extract_choices(&unit_node);
        let composite = !choices.is_empty();
        let value = finite(state.value(key).and_then(|value| value.get("value")))
            .or_else(|| finite(state.value(key)))
            .or_else(|| finite(node.props.get("value")))
            .unwrap_or(0.0);
        let max = prop_f64(node, "max")
            .filter(|max| max.is_finite())
            .unwrap_or(f64::MAX)
            .max(0.0);
        let value = value.clamp(0.0, max);
        let unit = state
            .value(key)
            .and_then(|value| value.get("unit"))
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .or_else(|| prop_str(node, "unit"))
            .or_else(|| choices.first().map(|choice| choice.value.to_string()))
            .unwrap_or_default();
        let seed = json!({"value": value, "unit": unit});
        let (v, k, kind, initial) = (
            view.clone(),
            key.to_owned(),
            node.node_type.clone(),
            seed.clone(),
        );
        let number = NumberInput::new((gpui::ElementId::from(eid.clone()), "amount"), value)
            .range(0.0, max)
            .step(1.0)
            .precision(0)
            .disabled(blocked)
            .on_change(move |value, _, cx| {
                changed(
                    &v,
                    &k,
                    &kind,
                    composite.then_some("value"),
                    json!(value),
                    &initial,
                    cx,
                )
            });
        body = body.child(
            div()
                .flex_1()
                .flex_basis(gpui::rems(6.))
                .min_w_0()
                .max_w_full()
                .child(number),
        );
        if composite {
            let (v, k, kind) = (view.clone(), key.to_owned(), node.node_type.clone());
            let unit = Select::new((gpui::ElementId::from(eid.clone()), "unit"), choices)
                .selected(unit)
                .disabled(blocked)
                .on_change(move |unit, _, cx| {
                    changed(
                        &v,
                        &k,
                        &kind,
                        Some("unit"),
                        json!(unit.to_string()),
                        &seed,
                        cx,
                    )
                });
            body = body.child(
                div()
                    .flex_1()
                    .flex_basis(gpui::rems(6.))
                    .min_w_0()
                    .max_w_full()
                    .child(unit),
            );
        }
    }
    let visible_label = prop_str(node, "label")
        .filter(|label| !label.trim().is_empty())
        .unwrap_or_else(|| "Duration".to_owned());
    FormField::new(eid.clone(), visible_label)
        .child(body)
        .into_any_element()
}
