use ely_gpui_component::{
    lists::{
        DirEntry, DirectoryListing, DirectorySort, DirectorySortColumn, DirectorySortPolicy,
        GroupedList, List, ListItem, Outline, SelectableList,
    },
    typography::Label,
};
use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::*, px,
};
use jiff::Timestamp;
use serde_json::{Map, Value, json};

use super::{CatalogueEvent, CatalogueView, prop_bool, prop_str};
use crate::dashboard::ScreenNode;
use ely_gpui_component::theme::{ActiveTheme, TextSize};

#[derive(IntoElement)]
struct ListLeading {
    selector: SharedString,
    text: SharedString,
    avatar: bool,
}

impl ListLeading {
    fn new(eid: &SharedString, index: usize, text: impl Into<SharedString>, avatar: bool) -> Self {
        Self {
            selector: format!("list-leading-{eid}-{index}").into(),
            text: text.into(),
            avatar,
        }
    }
}

impl RenderOnce for ListLeading {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = &theme.colors;
        div()
            .debug_selector({
                let selector = self.selector;
                move || selector.to_string()
            })
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .min_w(px(20.))
            .text_size(theme.text_size(TextSize::Sm))
            .text_color(colors.fg_muted)
            .when(self.avatar, |leading| {
                leading
                    .w(px(24.))
                    .h(px(24.))
                    .text_size(px(10.))
                    .rounded_full()
                    .bg(colors.sunken)
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .child(self.text)
    }
}

/// Renders the five data-list contracts without losing their native structure or
/// GoHTMX event details.
pub(crate) fn render(
    kind: &str,
    node: &ScreenNode,
    eid: SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &gpui::WeakEntity<CatalogueView>,
) -> AnyElement {
    match kind {
        "lists/GroupedList" => grouped(node, eid, state_key, view_state, view),
        "lists/Outline" => outline(node, eid, state_key, view_state, view),
        "lists/DirectoryListing" => directory(node, eid, state_key, view_state, view),
        "lists/List" | "lists/SelectableList" => list(node, eid, state_key, view_state, view),
        _ => unreachable!("only list family contracts call this renderer"),
    }
}

impl CatalogueView {
    /// Unlike `trigger_event`, list controls already have a declared web detail
    /// object. Keep it intact for bindings such as `/values`, `/direction`, and
    /// `/headingId`.
    fn emit_list_detail(
        &mut self,
        node_id: &str,
        component_type: &str,
        event: &str,
        detail: Value,
        cx: &mut gpui::Context<Self>,
    ) {
        let key = self.control_key(node_id);
        let disabled = self
            .screen
            .as_ref()
            .and_then(|screen| {
                let node = crate::runtime::find_node(&screen.root, &key)?;
                Some(self.control_is_disabled(node, &key))
            })
            .unwrap_or(true);
        if disabled {
            return;
        }
        if matches!(event, "change" | "ely:change") {
            self.values.insert(
                key.clone(),
                detail.get("value").cloned().unwrap_or(Value::Null),
            );
            if let Some(values) = detail.get("values").and_then(Value::as_array) {
                self.list_selections.insert(
                    key.clone(),
                    values
                        .iter()
                        .filter_map(Value::as_str)
                        .map(SharedString::from)
                        .collect(),
                );
            }
        }
        self.push_event(CatalogueEvent {
            node_id: key.clone(),
            component_type: component_type.to_owned(),
            event: event.to_owned(),
            value: detail.clone(),
        });
        self.dispatch_actions(&key, event, &detail, cx);
        cx.notify();
    }
}

fn emit(
    view: &gpui::WeakEntity<CatalogueView>,
    state_key: &str,
    component_type: &str,
    event: &str,
    detail: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |view, cx| {
        view.emit_list_detail(state_key, component_type, event, detail, cx);
    });
}

fn object_items<'a>(
    node: &'a ScreenNode,
    field: &str,
) -> impl Iterator<Item = &'a Map<String, Value>> {
    node.props
        .get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
}

fn text(item: &Map<String, Value>, field: &str) -> Option<String> {
    item.get(field)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
}

fn value(item: &Map<String, Value>, index: usize) -> String {
    text(item, "value")
        .or_else(|| text(item, "label"))
        .unwrap_or_else(|| format!("item-{index}"))
}

fn selected(item: &Map<String, Value>) -> bool {
    item.get("selected")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || item
            .get("selected")
            .and_then(Value::as_str)
            .is_some_and(|value| !value.is_empty() && value != "false")
}

fn list_item(
    eid: &SharedString,
    index: usize,
    item: &Map<String, Value>,
    root_disabled: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> ListItem {
    let label = text(item, "label").unwrap_or_else(|| value(item, index));
    let mut row = ListItem::new(
        (gpui::ElementId::from(eid.clone()), format!("item-{index}")),
        label,
    )
    .wrap_text(true)
    .disabled(
        root_disabled
            || item
                .get("disabled")
                .and_then(Value::as_bool)
                .unwrap_or(false),
    )
    .selected(selected(item));
    let secondary = text(item, "description")
        .filter(|text| !text.is_empty())
        .or_else(|| text(item, "detail").filter(|text| !text.is_empty()));
    if let Some(description) = &secondary {
        row = row.description(description.clone());
    }
    if let Some(leading) = text(item, "leading") {
        row = row.leading(ListLeading::new(
            eid,
            index,
            leading,
            text(item, "leadingStyle").as_deref() == Some("avatar"),
        ));
    }
    if let Some(trailing) = text(item, "trailing") {
        row = row.trailing(trailing);
    }
    let spoken: Vec<_> = secondary
        .into_iter()
        .chain(text(item, "trailing"))
        .filter(|text| !text.is_empty())
        .collect();
    if !spoken.is_empty() {
        row = row.accessibility_description(spoken.join(" · "));
    }
    row.on_click(move |_, window, cx| on_click(window, cx))
}

fn list(
    node: &ScreenNode,
    eid: SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &gpui::WeakEntity<CatalogueView>,
) -> AnyElement {
    let root_disabled = view_state.control_is_disabled(node, state_key);
    let selectable = node.node_type == "lists/SelectableList" || prop_bool(node, "selectable");
    let items: Vec<_> = object_items(node, "items").collect();
    if items.is_empty() {
        return Label::new(prop_str(node, "empty").unwrap_or_default()).into_any_element();
    }
    if selectable {
        let mut list = SelectableList::new(eid.clone())
            .disabled(root_disabled)
            .label(prop_str(node, "label").unwrap_or_else(|| "Items".into()));
        if prop_bool(node, "multiple") || prop_str(node, "multiple").as_deref() == Some("true") {
            list = list.multiple();
        }
        let selected: Vec<_> = view_state
            .list_selections
            .get(state_key)
            .cloned()
            .unwrap_or_else(|| {
                items
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| selected(item))
                    .map(|(index, item)| SharedString::from(value(item, index)))
                    .collect()
            });
        let keys: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(index, item)| value(item, index))
            .collect();
        for (index, item) in items.iter().enumerate() {
            let key = keys[index].clone();
            let row = list_item(&eid, index, item, root_disabled, |_window, _cx| {});
            list = list.row(key, row);
        }
        let v = view.clone();
        let sk = state_key.to_owned();
        let ty = node.node_type.clone();
        return list
            .selected(selected)
            .on_change_detail(move |triggering, picked, _, cx| {
                let values: Vec<Value> = picked.iter().map(|value| json!(value)).collect();
                let value = triggering.map(|value| json!(value)).unwrap_or(Value::Null);
                emit(
                    &v,
                    &sk,
                    &ty,
                    "change",
                    json!({"value": value, "values": values}),
                    cx,
                );
            })
            .into_any_element();
    }

    let mut list = List::new();
    if prop_str(node, "listStyle").as_deref() == Some("divided") {
        list = list.divided();
    }
    for (index, item) in items.iter().enumerate() {
        let item_value = value(item, index);
        let v = view.clone();
        let sk = state_key.to_owned();
        let ty = node.node_type.clone();
        list = list.child(
            list_item(&eid, index, item, root_disabled, move |_, cx| {
                emit(
                    &v,
                    &sk,
                    &ty,
                    "change",
                    json!({"action": "activate-item", "value": item_value}),
                    cx,
                );
            })
            .tabbable(true),
        );
    }
    list.into_any_element()
}

fn grouped(
    node: &ScreenNode,
    eid: SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &gpui::WeakEntity<CatalogueView>,
) -> AnyElement {
    let root_disabled = view_state.control_is_disabled(node, state_key);
    let mut list = GroupedList::new(eid.clone());
    for (group_index, group) in object_items(node, "groups").enumerate() {
        let title = text(group, "label").unwrap_or_default();
        let group_eid: SharedString = format!("{eid}-group-{group_index}").into();
        let rows: Vec<_> = group
            .get("items")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_object)
            .enumerate()
            .map(|(index, item)| {
                let item_value = value(item, index);
                let v = view.clone();
                let sk = state_key.to_owned();
                let ty = node.node_type.clone();
                list_item(&group_eid, index, item, root_disabled, move |_, cx| {
                    emit(
                        &v,
                        &sk,
                        &ty,
                        "change",
                        json!({"action": "activate-item", "value": item_value}),
                        cx,
                    );
                })
                .tabbable(true)
                .into_any_element()
            })
            .collect();
        list = list.group(title, rows);
    }
    list.into_any_element()
}

fn outline(
    node: &ScreenNode,
    eid: SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &gpui::WeakEntity<CatalogueView>,
) -> AnyElement {
    let root_disabled = view_state.control_is_disabled(node, state_key);
    let items: Vec<_> = object_items(node, "items").collect();
    let current = view_state
        .list_selections
        .get(state_key)
        .and_then(|selected| selected.first())
        .cloned()
        .or_else(|| {
            items
                .iter()
                .enumerate()
                .find(|(_, item)| selected(item))
                .map(|(index, item)| SharedString::from(value(item, index)))
        });
    let mut outline = Outline::new(eid.clone()).disabled(root_disabled);
    for (index, item) in items.iter().enumerate() {
        let key = value(item, index);
        let label = text(item, "label").unwrap_or_else(|| key.clone());
        let title = text(item, "number")
            .filter(|number| !number.trim().is_empty())
            .map(|number| format!("{number} {label}"))
            .unwrap_or(label);
        outline = outline.item(key, title, outline_level(item));
    }
    if let Some(current) = current {
        outline = outline.current(current);
    }
    let v = view.clone();
    let sk = state_key.to_owned();
    let ty = node.node_type.clone();
    let outline = outline.on_select(move |heading, _, cx| {
        let value = heading.to_string();
        emit(
            &v,
            &sk,
            &ty,
            "change",
            json!({"value": value, "values": [heading]}),
            cx,
        );
        emit(
            &v,
            &sk,
            &ty,
            "ely:action",
            json!({"action": "select-heading", "headingId": heading}),
            cx,
        );
    });
    div()
        .id((gpui::ElementId::from(eid), "navigation"))
        .role(gpui::Role::Navigation)
        .w_full()
        .min_w_0()
        .when_some(
            prop_str(node, "label")
                .filter(|label| !label.is_empty())
                .or_else(|| prop_str(node, "title")),
            |nav, label| nav.aria_label(label),
        )
        .child(outline)
        .into_any_element()
}

fn directory(
    node: &ScreenNode,
    eid: SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    view: &gpui::WeakEntity<CatalogueView>,
) -> AnyElement {
    let root_disabled = view_state.control_is_disabled(node, state_key);
    let path: Vec<_> = object_items(node, "path")
        .enumerate()
        .map(|(index, part)| text(part, "label").unwrap_or_else(|| value(part, index)))
        .collect();
    let path_icons: Vec<Option<SharedString>> = object_items(node, "path")
        .map(|part| text(part, "icon").map(SharedString::from))
        .collect();
    let entries: Vec<_> = object_items(node, "items")
        .enumerate()
        .map(|(index, item)| directory_entry(item, index))
        .collect();
    let selected = object_items(node, "items")
        .enumerate()
        .find(|(_, item)| selected(item))
        .map(|(index, item)| value(item, index));
    let mut listing = DirectoryListing::new(eid, path, entries)
        // Even an all-None vector is significant: data-directory crumbs do
        // not inherit the FileExplorer hard-drive glyph.
        .path_icons(path_icons)
        .disabled(root_disabled)
        .open_on_click(true)
        .natural_name_sort(true)
        .sort(DirectorySort::Original)
        .sort_policy(DirectorySortPolicy::RestoreOriginal);
    if let Some(selected) = selected {
        listing = listing.selected(selected);
    }
    let open_view = view.clone();
    let open_key = state_key.to_owned();
    let open_ty = node.node_type.clone();
    let path_values: Vec<_> = object_items(node, "path")
        .enumerate()
        .map(|(index, part)| value(part, index))
        .collect();
    let climb_view = view.clone();
    let climb_key = state_key.to_owned();
    let climb_ty = node.node_type.clone();
    let sort_view = view.clone();
    let sort_key = state_key.to_owned();
    let sort_ty = node.node_type.clone();
    listing
        .on_open(move |entry, _, cx| {
            let key = entry.key().to_string();
            emit(
                &open_view,
                &open_key,
                &open_ty,
                "ely:action",
                json!({"action": "directory-open", "value": key.clone(), "folder": key}),
                cx,
            );
        })
        .on_climb(move |level, _, cx| {
            let value = path_values.get(level).cloned().unwrap_or_default();
            emit(
                &climb_view,
                &climb_key,
                &climb_ty,
                "ely:action",
                json!({"action": "directory-path", "value": value}),
                cx,
            );
        })
        .on_sort(move |column, sort, _, cx| {
            let value = match column {
                DirectorySortColumn::Name => "name",
                DirectorySortColumn::Size => "size",
                DirectorySortColumn::Modified => "modified",
            };
            let direction = match sort {
                DirectorySort::Original => "none",
                DirectorySort::Ascending(_) => "ascending",
                DirectorySort::Descending(_) => "descending",
            };
            emit(
                &sort_view,
                &sort_key,
                &sort_ty,
                "change",
                json!({"action": "directory-sort", "value": value, "direction": direction}),
                cx,
            );
        })
        .into_any_element()
}

fn directory_entry(item: &Map<String, Value>, index: usize) -> DirEntry {
    let label = text(item, "label").unwrap_or_else(|| value(item, index));
    let raw_key = value(item, index);
    let size_label = text(item, "size").unwrap_or_default();
    let size_sort_key = size_in_bytes(&size_label);
    let modified_label = text(item, "modified").unwrap_or_default();
    let age = age_in_seconds(&modified_label);
    let modified = age
        .and_then(|age| Timestamp::from_second(-age).ok())
        .unwrap_or(Timestamp::MIN);
    let entry = if item.get("folder").and_then(Value::as_bool).unwrap_or(false) {
        DirEntry::folder(label, modified)
            .value(raw_key)
            .size_label(size_label)
            .modified_label(modified_label)
    } else {
        DirEntry::file(label, size_sort_key, modified)
            .value(raw_key)
            .size_label(size_label)
            .modified_label(modified_label)
    }
    .size_sort_key(size_sort_key)
    .modified_sort_key(age.map(i64::saturating_neg).unwrap_or(i64::MIN));
    let icon = text(item, "icon")
        .filter(|icon| !icon.is_empty())
        .unwrap_or_else(|| {
            if item.get("folder").and_then(Value::as_bool).unwrap_or(false) {
                "▾"
            } else {
                "•"
            }
            .to_owned()
        });
    entry.icon_glyph(icon)
}

fn size_in_bytes(text: &str) -> u64 {
    let Some(start) = text.find(|ch: char| ch.is_ascii_digit() || ch == '.') else {
        return 0;
    };
    let rest = &text[start..];
    let end = rest
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.'))
        .unwrap_or(rest.len());
    let token = rest[..end].parse::<f64>().unwrap_or(-1.0);
    if token.is_sign_negative() || !token.is_finite() {
        return 0;
    }
    let unit = rest[end..].trim_start().to_ascii_uppercase();
    let scale = if unit.starts_with("GB") {
        1_073_741_824.0
    } else if unit.starts_with("MB") {
        1_048_576.0
    } else if unit.starts_with("KB") {
        1024.0
    } else {
        1.0
    };
    // Reserve zero for an unparseable label, below all valid byte counts.
    ((token * scale).clamp(0.0, (u64::MAX - 1) as f64) as u64).saturating_add(1)
}

fn age_in_seconds(text: &str) -> Option<i64> {
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut start = 0;
    while start < bytes.len() {
        if !bytes[start].is_ascii_digit() {
            start += 1;
            continue;
        }
        let mut end = start;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        let amount = lower[start..end].parse::<i64>().ok()?;
        let unit_start = lower[end..].trim_start_matches(char::is_whitespace);
        let scale = if unit_start.starts_with("second") {
            Some(1)
        } else if unit_start.starts_with("minute") {
            Some(60)
        } else if unit_start.starts_with("hour") {
            Some(3_600)
        } else if unit_start.starts_with("day") {
            Some(86_400)
        } else if unit_start.starts_with("week") {
            Some(604_800)
        } else if unit_start.starts_with("month") {
            Some(2_592_000)
        } else if unit_start.starts_with("year") {
            Some(31_536_000)
        } else {
            None
        };
        if let Some(scale) = scale {
            return Some(amount.saturating_mul(scale));
        }
        start = end;
    }
    None
}

fn outline_level(item: &Map<String, Value>) -> usize {
    match item.get("level").and_then(Value::as_u64) {
        Some(level @ 1..=6) => level as usize,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{age_in_seconds, directory_entry, outline_level, size_in_bytes};

    #[test]
    fn display_only_directory_metadata_uses_the_web_sort_scalars() {
        assert!(size_in_bytes("1.5 KB") > size_in_bytes("128 B"));
        assert!(age_in_seconds("3 hours ago") < age_in_seconds("1 day ago"));
        assert_eq!(age_in_seconds("2hours"), Some(7_200));
        assert_eq!(age_in_seconds("1.5hours"), Some(18_000));
        assert_eq!(age_in_seconds("yesterday"), None);
        assert_eq!(size_in_bytes("unavailable"), 0);
        assert_eq!(size_in_bytes("0 B"), 1);
        assert_eq!(size_in_bytes("1 KB of 2 GB"), 1025);
        assert_eq!(size_in_bytes("MB range: 128 B"), 129);
    }

    #[test]
    fn outline_levels_are_safe_for_native_indentation() {
        assert_eq!(outline_level(json!({"level": 0}).as_object().unwrap()), 1);
        assert_eq!(outline_level(json!({"level": 999}).as_object().unwrap()), 1);
        assert_eq!(outline_level(json!({"level": 6}).as_object().unwrap()), 6);
        assert_eq!(outline_level(json!({"level": -1}).as_object().unwrap()), 1);
    }

    #[test]
    fn unparseable_relative_dates_sort_before_recognized_display_dates() {
        let unknown = directory_entry(
            json!({"label":"unknown","size":"128 B","modified":"yesterday"})
                .as_object()
                .unwrap(),
            0,
        );
        let hours = directory_entry(
            json!({"label":"hours","size":"128 B","modified":"3 hours ago"})
                .as_object()
                .unwrap(),
            1,
        );
        let day = directory_entry(
            json!({"label":"day","size":"128 B","modified":"1 day ago"})
                .as_object()
                .unwrap(),
            2,
        );
        assert!(unknown.modified() < day.modified());
        assert!(day.modified() < hours.modified());
    }
}
