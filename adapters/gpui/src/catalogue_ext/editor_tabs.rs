use ely_gpui_component::{
    navigation::{EditorTab, EditorTabs},
    primitives::IconName,
};
use gpui::{AnyElement, App, ElementId, IntoElement, SharedString, WeakEntity, Window};
use serde_json::{Value, json};

use crate::{
    catalogue::{CatalogueView, prop_bool, prop_str},
    dashboard::ScreenNode,
};

struct Draft {
    items: Vec<serde_json::Map<String, Value>>,
    selected: String,
    serial: Option<usize>,
}

fn emit(
    view: &WeakEntity<CatalogueView>,
    key: &str,
    component: &str,
    event: &str,
    value: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |this, cx| {
        this.trigger_event(key, component, event, value, cx)
    });
}

pub(crate) fn render(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    if kind != "navigation/EditorTabs" {
        return None;
    }
    let items = item_maps(node);
    let requested = selected_value(view_state, state_key)
        .or_else(|| prop_str(node, "value"))
        .filter(|value| !value.is_empty());
    let selected = requested
        .as_ref()
        .filter(|value| items.iter().any(|item| item_value(item) == **value))
        .cloned()
        .or_else(|| {
            requested
                .is_none()
                .then(|| {
                    items
                        .iter()
                        .find(|item| bool_at(item, "selected"))
                        .map(item_value)
                })
                .flatten()
        })
        .or_else(|| items.first().map(item_value))
        .unwrap_or_default();
    let draft = window.use_keyed_state(
        (ElementId::from(eid.clone()), "editor-draft"),
        cx,
        |_, _| Draft {
            serial: None,
            items,
            selected,
        },
    );
    let current = draft.read(cx);
    let tabs: Vec<_> = current
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| tab(item, i))
        .collect();
    let selected = current.selected.clone();
    let disabled = prop_bool(node, "disabled");
    let (select, close, add, pin, reorder) = (
        draft.clone(),
        draft.clone(),
        draft.clone(),
        draft.clone(),
        draft.clone(),
    );
    let (vs, vc, va, vp, vr) = (
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
    );
    let (ks, kc, ka, kp, kr) = (
        state_key.to_owned(),
        state_key.to_owned(),
        state_key.to_owned(),
        state_key.to_owned(),
        state_key.to_owned(),
    );
    let (ns, nc, na, np, nr) = (
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
        node.node_type.clone(),
    );
    Some(EditorTabs::new(ElementId::from(eid.clone()),tabs).selected(selected).disabled(disabled)
        .add_label(prop_str(node,"addLabel").filter(|s|!s.is_empty()).unwrap_or_else(||"New file".into()))
        .on_select(move |value,_,cx| {
            if disabled { return; }
            let value=value.to_string();
            let allowed=select.update(cx,|draft,cx| {
                if !draft.items.iter().any(|item| item_value(item)==value && !bool_at(item,"disabled")) { return false; }
                draft.selected=value.clone(); cx.notify(); true
            });
            if allowed { emit(&vs,&ks,&ns,"ely:change",json!({"name":"tab","value":value,"selected":true}),cx); }
        })
        .on_close(move |value,_,cx| {
            if disabled { return; }
            let value=value.to_string();
            let result=close.update(cx,|draft,cx| {
                let index=draft.items.iter().position(|item|item_value(item)==value && bool_at(item,"closable") && !bool_at(item,"disabled"))?;
                let was_selected=draft.selected==value;
                draft.items.remove(index);
                let next=if was_selected {
                    draft.items.get(index).or_else(||index.checked_sub(1).and_then(|i|draft.items.get(i)))
                        .filter(|item|!bool_at(item,"disabled")).map(item_value)
                } else {None};
                if was_selected {draft.selected=next.clone().unwrap_or_default();}
                cx.notify(); Some(next)
            });
            if let Some(next)=result {
                if let Some(next)=next {emit(&vc,&kc,&nc,"ely:change",json!({"name":"tab","value":next,"selected":true}),cx);}
                emit(&vc,&kc,&nc,"ely:change",json!({"name":"editor-tab","value":value,"closed":true}),cx);
            }
        })
        .on_add(move |_,cx| {
            if disabled {return;}
            let value=add.update(cx,|draft,cx| {
                let serial = draft.serial.unwrap_or(draft.items.len()) + 1;
                draft.serial = Some(serial);
                let value=format!("untitled-{serial}");
                let item=json!({"value":value,"label":format!("{value}.rs"),"closable":true,"icon":"file","content":"A new unsaved file."});
                draft.items.push(item.as_object().unwrap().clone());draft.selected=value.clone();cx.notify();value
            });
            emit(&va,&ka,&na,"ely:change",json!({"name":"tab","value":value,"selected":true}),cx);
            emit(&va,&ka,&na,"ely:change",json!({"name":"editor-tab","value":value,"added":true}),cx);
        })
        .on_pin(move |value,_,cx| {
            if disabled {return;}
            let value=value.to_string();
            let result=pin.update(cx,|draft,cx| {
                let item=draft.items.iter_mut().find(|item|item_value(item)==value && bool_at(item,"pinnable") && !bool_at(item,"disabled"))?;
                let pinned=!bool_at(item,"pinned");item.insert("pinned".into(),json!(pinned));
                let action=text_at(item,"pinAction").filter(|s|!s.is_empty()).unwrap_or_else(||"toggle-pin".into());
                cx.notify();Some((pinned,action))
            });
            if let Some((pinned,action))=result {
                emit(&vp,&kp,&np,"ely:change",json!({"name":"editor-tab","value":value,"pinned":pinned}),cx);
                emit(&vp,&kp,&np,"ely:action",json!({"action":action,"value":value}),cx);
            }
        })
        .on_reorder(move |from,to,_,cx| {
            if disabled {return;}
            let result=reorder.update(cx,|draft,cx| {
                if from>=draft.items.len() || to>=draft.items.len() || from==to || bool_at(&draft.items[from],"disabled") {return None;}
                let item=draft.items.remove(from);let value=item_value(&item);draft.items.insert(to,item);cx.notify();Some(value)
            });
            if let Some(value)=result {
                let direction=if to<from {"left"} else {"right"};
                emit(&vr,&kr,&nr,"ely:change",json!({"name":"editor-tab","value":value,"direction":direction}),cx);
                emit(&vr,&kr,&nr,"reorder",json!({"value":value,"direction":direction}),cx);
            }
        }).into_any_element())
}
fn item_maps(node: &ScreenNode) -> Vec<serde_json::Map<String, Value>> {
    ["items", "tabs"]
        .into_iter()
        .find_map(|key| node.props.get(key).and_then(Value::as_array))
        .into_iter()
        .flatten()
        .filter_map(|item| match item {
            Value::Object(item) => Some(item.clone()),
            Value::String(value) => Some(serde_json::Map::from_iter([
                ("value".into(), Value::String(value.clone())),
                ("label".into(), Value::String(value.clone())),
            ])),
            _ => None,
        })
        .collect()
}

fn tab(item: &serde_json::Map<String, Value>, index: usize) -> EditorTab {
    let value = {
        let value = item_value(item);
        if value.is_empty() {
            format!("item-{index}")
        } else {
            value
        }
    };
    let label = text_at(item, "label")
        .or_else(|| text_at(item, "title"))
        .unwrap_or_else(|| value.clone());
    let mut tab = EditorTab::new(value, label)
        .disabled(bool_at(item, "disabled"))
        .dirty(bool_at(item, "dirty"))
        .pinned(bool_at(item, "pinned"))
        .preview(bool_at(item, "preview"))
        .closable(bool_at(item, "closable"))
        .pinnable(bool_at(item, "pinnable"))
        .content(text_at(item, "content").filter(|text| !text.is_empty()).unwrap_or_else(|| "Editing this file.".into()));
    if let Some(icon) = icon(text_at(item, "icon").as_deref()) {
        tab = tab.icon(icon);
    }
    tab
}

fn selected_value(view: &CatalogueView, key: &str) -> Option<String> {
    view.values().get(key).and_then(|value| {
        value.as_str().map(ToOwned::to_owned).or_else(|| {
            value
                .get("value")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
    })
}

fn item_value(item: &serde_json::Map<String, Value>) -> String {
    text_at(item, "value")
        .or_else(|| text_at(item, "id"))
        .or_else(|| text_at(item, "label"))
        .unwrap_or_default()
}

fn text_at(item: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
    item.get(key).and_then(Value::as_str).map(ToOwned::to_owned)
}

fn bool_at(item: &serde_json::Map<String, Value>, key: &str) -> bool {
    item.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn icon(name: Option<&str>) -> Option<IconName> {
    let name = name?.trim().to_ascii_lowercase();
    IconName::ALL
        .iter()
        .copied()
        .find(|icon| icon.name() == name)
}
