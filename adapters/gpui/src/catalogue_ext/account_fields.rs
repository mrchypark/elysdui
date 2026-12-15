use std::{cell::Cell, collections::BTreeMap, rc::Rc};

use ely_gpui_component::forms::{
    Checkbox, Choice, FormError, FormField, Input, InputEvent, MultiSelect, Radio, Select,
    TextInput,
};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, Entity, IntoElement, ParentElement, SharedString, Styled, Subscription,
    WeakEntity, Window, div,
};
use serde_json::{Map, Value, json};

use crate::{catalogue::CatalogueView, dashboard::ScreenNode, input_settings, runtime};

#[derive(Clone)]
struct ChangeTarget {
    view: WeakEntity<CatalogueView>,
    state_key: String,
    node_type: String,
}

impl ChangeTarget {
    fn emit(
        &self,
        name: &str,
        value: Value,
        checked: Option<bool>,
        field_type: &str,
        cx: &mut App,
    ) {
        let mut detail = Map::from_iter([
            ("name".into(), Value::String(name.to_owned())),
            ("value".into(), value),
            ("type".into(), Value::String(field_type.to_owned())),
        ]);
        if let Some(checked) = checked {
            detail.insert("checked".into(), Value::Bool(checked));
        }
        let _ = self.view.update(cx, |view, cx| {
            view.trigger_event(
                &self.state_key,
                &self.node_type,
                "ely:change",
                Value::Object(detail),
                cx,
            );
        });
    }
}

#[derive(Clone)]
enum Control {
    Text(Entity<TextInput>),
    Choice(Entity<Value>),
}

#[derive(Clone)]
struct Field {
    node: ScreenNode,
    initial: Value,
    control: Control,
}

impl Field {
    fn value(&self, cx: &App) -> Value {
        match &self.control {
            Control::Text(input) => json!(input.read(cx).text()),
            Control::Choice(value) => value.read(cx).clone(),
        }
    }
}

#[derive(Clone)]
pub(super) struct AccountFields {
    fields: Vec<Field>,
    error: Entity<Option<String>>,
    _subscriptions: Rc<Vec<Subscription>>,
    resetting: Rc<Cell<bool>>,
}

impl AccountFields {
    pub(super) fn show_error(&self, message: impl Into<String>, window: &mut Window, cx: &mut App) {
        self.error.update(cx, |error, cx| {
            *error = Some(message.into());
            cx.notify();
        });
        window.refresh();
    }

    pub(super) fn reset(&self, window: &mut Window, cx: &mut App) {
        self.resetting.set(true);
        for field in &self.fields {
            match &field.control {
                Control::Text(input) => input.update(cx, |input, cx| {
                    input.set_text(field.initial.as_str().unwrap_or_default(), cx)
                }),
                Control::Choice(value) => value.update(cx, |value, cx| {
                    *value = field.initial.clone();
                    cx.notify();
                }),
            }
        }
        // TextInput::set_text queues Changed notifications. Keep the guard set until
        // those notifications have drained, so a user-triggered discard is silent.
        let resetting = self.resetting.clone();
        window.defer(cx, move |_, _| resetting.set(false));
        self.error.update(cx, |error, cx| {
            *error = None;
            cx.notify();
        });
        window.refresh();
    }

    pub(super) fn submission(&self, window: &mut Window, cx: &mut App) -> Option<Value> {
        let root: ScreenNode = serde_json::from_value(json!({
            "id":"account-fields", "type":"layout/Stack",
            "children":self.fields.iter().map(|field| field.node.clone()).collect::<Vec<_>>()
        }))
        .expect("internal account controls");
        let values: BTreeMap<_, _> = self
            .fields
            .iter()
            .map(|field| (field.node.id.clone(), field.value(cx)))
            .collect();
        if let Err(failure) = runtime::validate_form(&root, &values) {
            self.error.update(cx, |error, cx| {
                *error = Some(failure.message);
                cx.notify();
            });
            window.refresh();
            return None;
        }
        self.error.update(cx, |error, cx| {
            *error = None;
            cx.notify();
        });
        let successful = runtime::successful_controls(&root, &values);
        let form_data: Map<_, _> = successful
            .into_iter()
            .map(|(name, mut values)| {
                let value = if values.len() == 1 {
                    values.remove(0)
                } else {
                    Value::Array(values)
                };
                (name, value)
            })
            .collect();
        let ordered: Vec<_> = self
            .fields
            .iter()
            .flat_map(|field| runtime::successful_controls(&field.node, &values))
            .flat_map(|(name, values)| {
                values
                    .into_iter()
                    .map(move |value| json!({"name":name,"value":value}))
            })
            .collect();
        window.refresh();
        Some(json!({"formData":form_data,"values":ordered}))
    }
}

pub(super) fn render(
    eid: &SharedString,
    definitions: &[Map<String, Value>],
    disabled: bool,
    selector: &str,
    state_key: &str,
    node_type: &str,
    view: &WeakEntity<CatalogueView>,
    window: &mut Window,
    cx: &mut App,
) -> (AccountFields, Vec<AnyElement>) {
    let error = window.use_keyed_state(
        (gpui::ElementId::from(eid.clone()), "account-validation"),
        cx,
        |_, _| None::<String>,
    );
    let radio_groups: std::rc::Rc<std::cell::RefCell<BTreeMap<String, Vec<Entity<Value>>>>> =
        Default::default();
    let target = ChangeTarget {
        view: view.clone(),
        state_key: state_key.to_owned(),
        node_type: node_type.to_owned(),
    };
    let resetting = Rc::new(Cell::new(false));
    let mut subscriptions = Vec::new();
    let mut fields = Vec::new();
    let mut elements = Vec::new();
    for (index, props) in definitions.iter().enumerate() {
        let text = |key: &str| {
            props
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let flag = |key: &str| props.get(key).and_then(Value::as_bool) == Some(true);
        let kind = text("type");
        let mut props = props.clone();
        props.insert("disabled".into(), json!(disabled || flag("disabled")));
        let id = format!("{eid}-account-field-{index}");
        let component = match kind.as_str() {
            "select" if flag("multiple") => "forms/MultiSelect",
            "select" => "forms/Select",
            "checkbox" => "forms/Checkbox",
            "radio" => "forms/Input",
            _ => "forms/Input",
        };
        let node: ScreenNode =
            serde_json::from_value(json!({"id":id,"type":component,"props":props})).unwrap();
        let name = text("name");
        let readonly = flag("readonly");
        let inert = disabled || flag("disabled") || readonly;
        let label = text("label");
        let label = if label.is_empty() {
            text("name")
        } else {
            label
        };
        let choices: Vec<_> = node
            .props
            .get("options")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_object)
            .map(|option| {
                let value = option
                    .get("value")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let label = option.get("label").and_then(Value::as_str).unwrap_or(value);
                let mut choice = Choice::new(value.to_owned(), label.to_owned());
                if option.get("disabled").and_then(Value::as_bool) == Some(true) {
                    choice = choice.disabled();
                }
                choice
            })
            .collect();
        let mut initial = node
            .props
            .get("value")
            .cloned()
            .unwrap_or_else(|| json!(""));
        if matches!(kind.as_str(), "checkbox" | "radio") {
            initial = json!(flag("checked"));
        } else if kind == "select" {
            let selected: Vec<_> = node
                .props
                .get("options")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|option| option.get("selected").and_then(Value::as_bool) == Some(true))
                .filter_map(|option| option.get("value").and_then(Value::as_str))
                .map(ToOwned::to_owned)
                .collect();
            if flag("multiple") {
                initial = json!(selected);
            } else if initial.as_str().unwrap_or_default().is_empty() {
                initial = json!(
                    selected
                        .first()
                        .cloned()
                        .or_else(|| choices
                            .iter()
                            .find(|choice| !choice.disabled)
                            .map(|choice| choice.value.to_string()))
                        .unwrap_or_default()
                );
            }
        }
        let (control, element): (Control, AnyElement) =
            if matches!(kind.as_str(), "select" | "checkbox" | "radio") {
                let seed = initial.clone();
                let state = window.use_keyed_state(
                    (
                        gpui::ElementId::from(eid.clone()),
                        SharedString::from(format!("account-value-{index}")),
                    ),
                    cx,
                    move |_, _| seed,
                );
                let changed = state.clone();
                let element = if kind == "radio" {
                    let group = if text("name").is_empty() {
                        id.clone()
                    } else {
                        text("name")
                    };
                    radio_groups
                        .borrow_mut()
                        .entry(group.clone())
                        .or_default()
                        .push(state.clone());
                    let peers = radio_groups.clone();
                    let target = target.clone();
                    let name = name.clone();
                    let submitted_value = node
                        .props
                        .get("value")
                        .cloned()
                        .unwrap_or_else(|| json!("on"));
                    Radio::new(
                        SharedString::from(id.clone()),
                        state.read(cx).as_bool().unwrap_or(false),
                    )
                    .label(label.clone())
                    .disabled(inert)
                    .on_select(move |window, cx| {
                        for peer in &peers.borrow()[&group] {
                            peer.update(cx, |value, cx| {
                                *value = json!(false);
                                cx.notify();
                            });
                        }
                        changed.update(cx, |value, cx| {
                            *value = json!(true);
                            cx.notify();
                        });
                        target.emit(&name, submitted_value.clone(), Some(true), "radio", cx);
                        window.refresh();
                    })
                    .into_any_element()
                } else if kind == "checkbox" {
                    let target = target.clone();
                    let name = name.clone();
                    let submitted_value = node
                        .props
                        .get("value")
                        .cloned()
                        .unwrap_or_else(|| json!("on"));
                    Checkbox::new(
                        SharedString::from(id.clone()),
                        state.read(cx).as_bool().unwrap_or(false),
                    )
                    .label(label.clone())
                    .disabled(inert)
                    .on_change(move |value, window, cx| {
                        changed.update(cx, |state, cx| {
                            *state = json!(value);
                            cx.notify();
                        });
                        target.emit(&name, submitted_value.clone(), Some(value), "checkbox", cx);
                        window.refresh();
                    })
                    .into_any_element()
                } else if flag("multiple") {
                    let target = target.clone();
                    let name = name.clone();
                    let selected: Vec<_> = state
                        .read(cx)
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect();
                    MultiSelect::new(SharedString::from(id.clone()), choices.clone())
                        .selected(selected)
                        .disabled(inert || choices.is_empty())
                        .on_change(move |values, window, cx| {
                            let selected =
                                values.first().map(ToString::to_string).unwrap_or_default();
                            changed.update(cx, |state, cx| {
                                *state = json!(
                                    values.iter().map(ToString::to_string).collect::<Vec<_>>()
                                );
                                cx.notify();
                            });
                            target.emit(&name, json!(selected), None, "select-multiple", cx);
                            window.refresh();
                        })
                        .into_any_element()
                } else {
                    let target = target.clone();
                    let name = name.clone();
                    Select::new(SharedString::from(id.clone()), choices.clone())
                        .label(label.clone())
                        .selected(state.read(cx).as_str().unwrap_or_default().to_owned())
                        .disabled(inert || choices.is_empty())
                        .on_change(move |value, window, cx| {
                            let selected = value.to_string();
                            changed.update(cx, |state, cx| {
                                *state = json!(selected);
                                cx.notify();
                            });
                            target.emit(&name, json!(selected), None, "select-one", cx);
                            window.refresh();
                        })
                        .into_any_element()
                };
                (Control::Choice(state), element)
            } else {
                let seed = initial.as_str().unwrap_or_default().to_owned();
                let placeholder = text("placeholder");
                let field_label = label.clone();
                let configuration = input_settings::configuration(&node);
                let multiline = kind == "textarea";
                let rows = node
                    .props
                    .get("rows")
                    .and_then(|value| {
                        value
                            .as_u64()
                            .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
                    })
                    .unwrap_or(2)
                    .clamp(1, 100) as usize;
                let password = kind == "password";
                let input = window.use_keyed_state(
                    (
                        gpui::ElementId::from(eid.clone()),
                        SharedString::from(format!("account-text-{index}")),
                    ),
                    cx,
                    move |window, cx| {
                        let mut input = TextInput::new(window, cx)
                            .label(field_label)
                            .placeholder(placeholder)
                            .input_configuration(configuration);
                        if multiline {
                            input = input.multi_line(rows, rows.max(6));
                        }
                        if password {
                            input = input.masked();
                        }
                        input.set_text(seed, cx);
                        input
                    },
                );
                input.update(cx, |input, cx| {
                    input.set_disabled(disabled || flag("disabled"), cx);
                    input.set_read_only(readonly, cx);
                    input.set_label(label.clone(), cx);
                });
                if !readonly && !disabled && !flag("disabled") {
                    let target = target.clone();
                    let name = name.clone();
                    let field_type = if kind.is_empty() {
                        "text".to_owned()
                    } else {
                        kind.clone()
                    };
                    let resetting = resetting.clone();
                    let subscription =
                        cx.subscribe(&input, move |input, event: &InputEvent, cx| {
                            if *event == InputEvent::Changed && !resetting.get() {
                                target.emit(
                                    &name,
                                    json!(input.read(cx).text()),
                                    Some(false),
                                    &field_type,
                                    cx,
                                );
                            }
                        });
                    subscriptions.push(subscription);
                }
                let element = Input::new(&input).into_any_element();
                (Control::Text(input), element)
            };
        let mut field = FormField::new(
            SharedString::from(format!("{id}-label")),
            if matches!(kind.as_str(), "checkbox" | "radio") {
                String::new()
            } else {
                label
            },
        );
        if flag("required") {
            field = field.required();
        }
        if let Some(description) = node.props.get("description").and_then(Value::as_str) {
            field = field.description(description.to_owned());
        }
        let field_selector = format!("{selector}-{index}");
        if kind != "hidden" {
            elements.push(
                field
                    .child(div().debug_selector(move || field_selector).child(element))
                    .into_any_element(),
            );
        }
        fields.push(Field {
            node,
            initial,
            control,
        });
    }
    if let Some(message) = error.read(cx).clone() {
        elements.push(
            div()
                .debug_selector(|| "account-editor-validation-error".into())
                .child(FormError::new(
                    (gpui::ElementId::from(eid.clone()), "validation-error"),
                    message,
                ))
                .into_any_element(),
        );
    }
    (
        AccountFields {
            fields,
            error,
            _subscriptions: Rc::new(subscriptions),
            resetting,
        },
        elements,
    )
}
