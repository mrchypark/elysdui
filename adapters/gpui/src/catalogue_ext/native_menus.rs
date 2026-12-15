use std::collections::{BTreeMap, BTreeSet};

use ely_gpui_component::{
    buttons::ButtonVariant,
    layout::v_stack,
    menus::{ContextMenu, DropdownMenu, Menu, MenuItem, MenuSelection, OverflowMenu, SplitButton},
    primitives::IconName,
    typography::Label,
};
use gpui::{AnyElement, App, ElementId, IntoElement, ParentElement, SharedString, WeakEntity, Window, point, px};
use serde_json::{Map, Value, json};

use crate::{
    catalogue::{CatalogueView, best_label, best_title, non_empty_or, prop_bool, prop_str},
    dashboard::ScreenNode,
};

fn icon(name: Option<&str>) -> Option<IconName> {
    let name = name?.trim().to_ascii_lowercase();
    IconName::ALL.iter().copied().find(|icon| icon.name() == name)
}

fn variant(raw: Option<&str>) -> ButtonVariant {
    match raw.map(str::trim) {
        Some("primary") => ButtonVariant::Primary,
        Some("outline") => ButtonVariant::Outline,
        Some("ghost") => ButtonVariant::Ghost,
        Some("danger" | "destructive") => ButtonVariant::Danger,
        _ => ButtonVariant::Secondary,
    }
}

fn payload(action: Option<&Value>, value: Option<&Value>, href: Option<&Value>) -> Value {
    match (action, value) {
        (Some(action), Some(value)) => json!({"action": action, "value": value}),
        (Some(action), None) => json!({"action": action}),
        (None, Some(value)) => value.clone(),
        (None, None) => href.cloned().unwrap_or(Value::Null),
    }
}

fn label(item: &Map<String, Value>) -> Option<String> {
    item.get("label")
        .or_else(|| item.get("title"))
        .or_else(|| item.get("value"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .filter(|text| !text.is_empty())
}

#[derive(Clone, Copy, PartialEq)]
enum RootKind { Plain, Check, Radio }

fn root_kind(node_type: &str) -> RootKind {
    match node_type {
        "menus/CheckboxMenuItem" => RootKind::Check,
        "menus/RadioMenuItem" => RootKind::Radio,
        _ => RootKind::Plain,
    }
}

fn item_kind(item: &Map<String, Value>, root: RootKind, depth: usize) -> Option<bool> {
    if item.get("items").and_then(Value::as_array).is_some() { return None; }
    let radio = item.get("radio").and_then(Value::as_bool);
    let check = item.get("checkbox").and_then(Value::as_bool);
    if radio == Some(true) || (depth == 0 && root == RootKind::Radio && radio.is_none() && check != Some(true)) {
        Some(true)
    } else if check == Some(true) || (depth == 0 && root == RootKind::Check) || (depth == 0 && root == RootKind::Radio && radio == Some(false)) {
        Some(false)
    } else { None }
}

fn selection_key(item: &Map<String, Value>, path: &str, key: String, kind: Option<bool>) -> String {
    if kind == Some(true) {
        format!("{path}/@{}:{key}", item.get("group").and_then(Value::as_str).unwrap_or("default"))
    } else { key }
}

fn item_identity(item: &Map<String, Value>, index: usize) -> String {
    let identity = item.get("value").or_else(|| item.get("action")).or_else(|| item.get("label"))
        .and_then(Value::as_str).filter(|value| !value.is_empty())
        .map(|value| value.replace('/', "//"))
        .unwrap_or_else(|| format!("#{index}"));
    identity
}

fn seed_items(raw: &[Value], root: RootKind, depth: usize, path: &str, seed: &mut BTreeSet<String>) {
    let mut occurrences = BTreeMap::new();
    for (ix, item) in raw.iter().filter_map(Value::as_object).enumerate() {
        let identity = item_identity(item, ix);
        let occurrence = occurrences.entry(identity.clone()).or_insert(0usize);
        let key = format!("{path}/{identity}#{}", *occurrence);
        *occurrence += 1;
        if let Some(children) = item.get("items").and_then(Value::as_array) {
            seed_items(children, root, depth + 1, &key, seed);
        } else {
            let kind = item_kind(item, root, depth);
            if kind.is_some() && item.get("selected").and_then(Value::as_bool) == Some(true) {
                seed.insert(selection_key(item, path, key, kind));
            }
        }
    }
}

pub(crate) fn parse_menu_items(
    raw: &[Value],
    root_disabled: bool,
    view: &WeakEntity<CatalogueView>,
    state_key: &str,
    node_type: &str,
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> Menu {
    let root = root_kind(node_type);
    let mut seed = BTreeSet::new();
    seed_items(raw, root, 0, "root", &mut seed);
    let selection = MenuSelection::seeded((id.clone(), "selection"), seed, window, cx);
    parse_items(raw, root_disabled, view, state_key, node_type, &selection, root, 0, "root", cx)
}

fn parse_items(
    raw: &[Value], root_disabled: bool, view: &WeakEntity<CatalogueView>, state_key: &str,
    node_type: &str, selection: &MenuSelection, root: RootKind, depth: usize, path: &str, cx: &App,
) -> Menu {
    let mut menu = Menu::new();
    let mut occurrences = BTreeMap::new();
    for (ix, item) in raw.iter().filter_map(Value::as_object).enumerate() {
        if item.get("separator").and_then(Value::as_bool) == Some(true) {
            menu = menu.separator();
            continue;
        }
        if let Some(heading) = item.get("heading").and_then(Value::as_str).filter(|text| !text.is_empty()) {
            menu = menu.heading(heading);
            continue;
        }
        let Some(label) = label(item) else {
            continue;
        };
        let disabled = root_disabled || item.get("disabled").and_then(Value::as_bool) == Some(true);
        let identity = item_identity(item, ix);
        let occurrence = occurrences.entry(identity.clone()).or_insert(0usize);
        let key = format!("{path}/{identity}#{}", *occurrence);
        *occurrence += 1;
        let kind = item_kind(item, root, depth);
        let selection_key = selection_key(item, path, key.clone(), kind);
        let children = item.get("items").and_then(Value::as_array);
        let mut entry = if let Some(children) = children {
            MenuItem::submenu(
                label,
                parse_items(children, disabled, view, state_key, node_type, selection, root, depth + 1, &key, cx),
            )
        } else if kind == Some(true) {
            MenuItem::radio(label, selection.contains(&selection_key, cx))
        } else if kind == Some(false) {
            MenuItem::check(label, selection.contains(&selection_key, cx))
        } else {
            MenuItem::new(label)
        };
        if let Some(icon) = icon(item.get("icon").and_then(Value::as_str)) {
            entry = entry.icon(icon);
        }
        if let Some(shortcut) = item.get("shortcut").and_then(Value::as_str).filter(|text| !text.is_empty()) {
            entry = entry.keys(shortcut);
        }
        let value = payload(item.get("action"), item.get("value"), item.get("href"));
        let scope = format!("{path}/@{}:", item.get("group").and_then(Value::as_str).unwrap_or("default"));
        let view = view.clone();
        let selection = selection.clone();
        let state_key = state_key.to_owned();
        let node_type = node_type.to_owned();
        entry = entry.disabled(disabled).on_click(move |_, cx| {
            match kind {
                Some(true) => selection.select(&scope, selection_key.clone(), cx),
                Some(false) => selection.toggle(selection_key.clone(), cx),
                None => {}
            }
            let _ = view.update(cx, |this, cx| {
                this.trigger_event(&state_key, &node_type, "change", value.clone(), cx);
            });
        });
        menu = menu.item(entry);
    }
    menu
}

fn items(node: &ScreenNode) -> &[Value] {
    node.props.get("items").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

fn context_request(node: &ScreenNode) -> Option<(u64, gpui::Point<gpui::Pixels>)> {
    if prop_str(node, "contextMode").as_deref() != Some("manual") {
        return None;
    }
    let request = node.props.get("contextRequest")?.as_object()?;
    let number = request.get("number")?.as_str()?;
    if number.is_empty() || (number.len() > 1 && number.starts_with('0')) || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let number = number.parse::<u64>().ok()?;
    let x = request.get("x")?.as_f64()?;
    let y = request.get("y")?.as_f64()?;
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    Some((number, point(px(x as f32), px(y as f32))))
}

fn root_action(node: &ScreenNode) -> Option<Value> {
    (node.props.contains_key("action") || node.props.contains_key("value"))
        .then(|| payload(node.props.get("action"), node.props.get("value"), node.props.get("href")))
}

fn emit_root_action(
    view: &WeakEntity<CatalogueView>,
    state_key: &str,
    node_type: &str,
    value: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |this, cx| this.trigger_event(state_key, node_type, "ely:action", value, cx));
}

pub(crate) fn render(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    _view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");
    let selection_id = ElementId::from(eid.clone());
    let menu = parse_menu_items(items(node), disabled, view, state_key, &node.node_type, &selection_id, window, cx);
    let title = non_empty_or(&best_label(node), &non_empty_or(&best_title(node), "Menu"));
    let id = eid.clone();
    let render_root = |value: Option<Value>| {
        let view = view.clone();
        let state_key = state_key.to_owned();
        let node_type = node.node_type.clone();
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
            if let Some(value) = value.clone() {
                emit_root_action(&view, &state_key, &node_type, value, cx);
            }
        }
    };
    match kind {
        "basic/menu" | "menus/Menu" | "menus/MenuItemShortcut" | "menus/SubMenu" => {
            let host = DropdownMenu::new(id, title, menu)
                .disabled(disabled)
                .variant(variant(prop_str(node, "buttonVariant").as_deref()))
                .prefer_above(kind == "basic/menu" && prop_str(node, "placement").as_deref() == Some("top"));
            let host = if kind == "menus/Menu" {
                if let Some(icon) = icon(prop_str(node, "icon").as_deref()) { host.icon(icon) } else { host }
            } else { host };
            Some(host.into_any_element())
        }
        "menus/OverflowMenu" => Some(
            OverflowMenu::new(id, menu)
                .disabled(disabled)
                .into_any_element(),
        ),
        "menus/DropdownMenu" | "menus/SplitButton" => {
            let host = prop_str(node, "host").unwrap_or_default();
            if kind == "menus/DropdownMenu" && host == "dropdown" {
                let host = DropdownMenu::new(id, title, menu)
                    .disabled(disabled)
                    .variant(variant(prop_str(node, "buttonVariant").as_deref()));
                let host = if let Some(icon) = icon(prop_str(node, "icon").as_deref()) { host.icon(icon) } else { host };
                return Some(host.into_any_element());
            }
            if kind == "menus/DropdownMenu" && host == "overflow" {
                return Some(OverflowMenu::new(id, menu).disabled(disabled).into_any_element());
            }
            Some(SplitButton::new(id, prop_str(node, "actionLabel").unwrap_or(title), menu)
                .disabled(disabled)
                .variant(variant(prop_str(node, "buttonVariant").as_deref()))
                .on_click(render_root(root_action(node)))
                .into_any_element())
        }
        "menus/ContextMenu" => {
            let content = prop_str(node, "content").unwrap_or_else(|| title.clone());
            let mut host = ContextMenu::new(id, menu).disabled(disabled);
            if prop_str(node, "contextMode").as_deref() == Some("manual") {
                host = host.manual(context_request(node));
            }
            Some(host.child(v_stack().child(Label::new(content))).into_any_element())
        }
        _ => None,
    }
}
