//! Caller-supplied page entries retain their labels, gaps, values, and disabled state.
use crate::{
    catalogue::{CatalogueView, extract_item_objects, prop_bool, prop_f64, prop_str},
    dashboard::ScreenNode,
};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    forms::NumberInput,
    layout::{h_stack, v_stack},
    primitives::IconName,
    typography::Caption,
};
use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, WeakEntity, div,
};
use serde_json::{Value, json};

pub(crate) fn declared_pages(
    node: &ScreenNode,
    eid: &SharedString,
    key: &str,
    state: &CatalogueView,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let id = ElementId::from(eid.clone());
    let disabled = prop_bool(node, "disabled");
    let items = extract_item_objects(node);
    let selected = items
        .iter()
        .find(|item| item.get("selected").and_then(Value::as_bool) == Some(true))
        .and_then(|item| item.get("value"))
        .and_then(Value::as_str);
    let runtime = state.value(key).and_then(|v| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    });
    let page = runtime
        .clone()
        .or_else(|| prop_str(node, "page"))
        .or_else(|| selected.map(str::to_owned))
        .unwrap_or_else(|| "1".into());
    let total = prop_f64(node, "total").unwrap_or(1.).clamp(1., 10000.) as usize;
    let numeric = page
        .parse::<usize>()
        .ok()
        .filter(|page| (1..=total).contains(page));
    let configured_variant = match prop_str(node, "buttonVariant").as_deref() {
        Some("primary") => ButtonVariant::Primary,
        Some("outline") => ButtonVariant::Outline,
        Some("secondary") => ButtonVariant::Secondary,
        _ => ButtonVariant::Ghost,
    };
    let mut row = h_stack().gap_1().flex_wrap();
    let previous = prop_str(node, "previousPage")
        .unwrap_or_else(|| numeric.unwrap_or(1).saturating_sub(1).max(1).to_string());
    let next = prop_str(node, "nextPage").unwrap_or_else(|| {
        numeric
            .unwrap_or(1)
            .saturating_add(1)
            .min(total)
            .to_string()
    });
    let previous_disabled = disabled
        || prop_bool(node, "previousDisabled")
        || (node.props.get("previousPage").is_none() && numeric == Some(1));
    let next_disabled = disabled
        || prop_bool(node, "nextDisabled")
        || (node.props.get("nextPage").is_none() && numeric == Some(total));
    let previous_action = {
        let (view, key, kind) = (view.clone(), key.to_owned(), node.node_type.clone());
        move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut App| {
            let _ = view.update(cx, |v, cx| {
                v.trigger_event(&key, &kind, "change", json!(previous), cx)
            });
        }
    };
    row = row.child(
        IconButton::new((id.clone(), "previous"), IconName::ChevronLeft)
            .debug_selector(|| "declared-pagination-previous".into())
            .tooltip("Previous page")
            .disabled(previous_disabled)
            .on_click(previous_action),
    );
    let has_selected = items
        .iter()
        .any(|item| item.get("selected").and_then(Value::as_bool) == Some(true));
    for (index, item) in items.iter().enumerate() {
        if item.get("gap").and_then(Value::as_bool) == Some(true) {
            row = row.child(
                div()
                    .debug_selector(move || format!("declared-pagination-gap-{index}"))
                    .child("…"),
            );
            continue;
        }
        let value = item
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let label = item
            .get("label")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(&value)
            .to_owned();
        let current = if runtime.is_none() && has_selected {
            item.get("selected").and_then(Value::as_bool) == Some(true)
        } else {
            page == value
        };
        let blocked = disabled || item.get("disabled").and_then(Value::as_bool) == Some(true);
        let (view, key, kind) = (view.clone(), key.to_owned(), node.node_type.clone());
        row = row.child(
            Button::new((id.clone(), format!("page-{index}")), label)
                .debug_selector(move || format!("declared-pagination-page-{index}"))
                .variant(if current {
                    ButtonVariant::Secondary
                } else {
                    configured_variant
                })
                .disabled(blocked)
                .on_click(move |_, _, cx| {
                    let _ = view.update(cx, |v, cx| {
                        v.trigger_event(&key, &kind, "change", json!(value), cx)
                    });
                }),
        );
    }
    let (view_next, key_next, kind_next) = (view.clone(), key.to_owned(), node.node_type.clone());
    row = row.child(
        IconButton::new((id.clone(), "next"), IconName::ChevronRight)
            .debug_selector(|| "declared-pagination-next".into())
            .tooltip("Next page")
            .disabled(next_disabled)
            .on_click(move |_, _, cx| {
                let _ = view_next.update(cx, |v, cx| {
                    v.trigger_event(&key_next, &kind_next, "change", json!(next), cx)
                });
            }),
    );
    if prop_bool(node, "jump") {
        let (view, key, kind) = (view.clone(), key.to_owned(), node.node_type.clone());
        row = row.child(
            NumberInput::new((id.clone(), "jump"), numeric.unwrap_or(1) as f64)
                .label("Go to page")
                .range(1., total as f64)
                .disabled(disabled)
                .on_commit(move |next, _, cx| {
                    let _ = view.update(cx, |v, cx| {
                        v.trigger_event(
                            &key,
                            &kind,
                            "change",
                            json!((next as usize).to_string()),
                            cx,
                        )
                    });
                }),
        );
    }
    v_stack()
        .id(id)
        .role(gpui::Role::Navigation)
        .aria_label(prop_str(node, "label").unwrap_or_else(|| "Pagination".into()))
        .gap_2()
        .child(row)
        .child(Caption::new(format!("page {page} of {total}")))
        .into_any_element()
}

#[derive(Default)]
struct Loading {
    busy: bool,
    shown_at_start: usize,
    task: Option<gpui::Task<()>>,
}

pub(crate) fn more(
    node: &ScreenNode,
    eid: &SharedString,
    key: &str,
    state: &CatalogueView,
    window: &mut gpui::Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    use ely_gpui_component::navigation::LoadMore;
    let id = ElementId::from(eid.clone());
    let items = extract_item_objects(node);
    let total = items.len();
    let initial = prop_f64(node, "shown")
        .or_else(|| prop_f64(node, "value"))
        .unwrap_or(0.)
        .max(0.) as usize;
    let shown = state
        .value(key)
        .and_then(crate::catalogue::value_to_f64)
        .map(|n| n.max(0.) as usize)
        .unwrap_or(initial)
        .min(total);
    let page_size = prop_f64(node, "pageSize").filter(|n| *n > 0.).unwrap_or(5.) as usize;
    let loading = window.use_keyed_state((id.clone(), "pending"), cx, |_, _| Loading::default());
    if loading.read(cx).busy && loading.read(cx).shown_at_start != shown {
        loading.update(cx, |state, cx| {
            state.busy = false;
            state.task = None;
            cx.notify();
        });
    }
    let busy = loading.read(cx).busy;
    let mut body = v_stack().gap_2();
    for (index, item) in items.iter().take(shown).enumerate() {
        let label = item
            .get("label")
            .or_else(|| item.get("value"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        body = body.child(
            div()
                .debug_selector(move || format!("load-more-row-{index}"))
                .child(label.to_owned()),
        );
    }
    let delay = prop_f64(node, "demoDelay").unwrap_or(0.);
    // Browser timers use a signed 32-bit millisecond delay and run overflowed delays promptly.
    let delay_ms = if delay > i32::MAX as f64 {
        1
    } else if delay > 0. {
        delay as u64
    } else {
        250
    };
    let external = prop_str(node, "action").is_some_and(|action| !action.is_empty()) && delay <= 0.;
    let (view, key, kind) = (view.clone(), key.to_owned(), node.node_type.clone());
    let raw = node.props.get("value").cloned().unwrap_or(Value::Null);
    let mut control = LoadMore::new(id, busy)
        .disabled(prop_bool(node, "disabled"))
        .label(
            prop_str(node, "actionLabel")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Load more".into()),
        )
        .on_load(move |window, cx| {
            if loading.read(cx).busy {
                return;
            }
            loading.update(cx, |state, cx| {
                state.busy = true;
                state.shown_at_start = shown;
                cx.notify();
            });
            let _ = view.update(cx, |view, cx| {
                view.trigger_event(&key, &kind, "click", raw.clone(), cx)
            });
            if external {
                return;
            }
            let (weak, view, key, kind) =
                (loading.downgrade(), view.clone(), key.clone(), kind.clone());
            let task = window.spawn(cx, async move |cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(delay_ms))
                    .await;
                let _ = cx.update(|_, cx| {
                    if weak
                        .update(cx, |state, cx| {
                            state.busy = false;
                            state.task = None;
                            cx.notify();
                        })
                        .is_err()
                    {
                        return;
                    }
                    let _ = view.update(cx, |view, cx| {
                        view.trigger_event(
                            &key,
                            &kind,
                            "change",
                            json!(shown.saturating_add(page_size).min(total)),
                            cx,
                        )
                    });
                });
            });
            loading.update(cx, |state, _| state.task = Some(task));
        });
    if total > 0 {
        control = control.shown(shown, total);
    }
    body = body.child(control);
    if let Some(caption) = prop_str(node, "caption") {
        body = body.child(Caption::new(caption));
    }
    body.into_any_element()
}
