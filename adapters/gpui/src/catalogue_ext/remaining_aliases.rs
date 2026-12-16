use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    rc::Rc,
    time::Duration,
};

use ely_gpui_component::{
    account::{Standing, Subscription, SubscriptionCard},
    agent::HumanInputRequest,
    buttons::{
        Button, ButtonGroup, ButtonVariant, CopyButton, SegmentedControl, ToggleGroup, ToggleItem,
    },
    canvas::{Edge, Node, NodeGraph, Port, Viewport},
    charts::{BarChart, LIMIT as CHART_LIMIT, LineChart, Series as ChartSeries},
    chat::{
        Parameter, ParameterPanel, ProjectKnowledgePanel, SuggestionChips, SystemPromptEditor,
        TokenCounter,
    },
    collab::{Comment, CommentThread, Peer, Reaction, Thread},
    data_display::{
        Activity, ActivityFeed, Avatar, Badge, Barcode, Change, Changelog, CountBadge, Meter,
        Release, Tag, Tone, UsageBar,
    },
    debug::{Flamegraph, HexViewer, ProfileFrame, Span as DebugSpan, TimelineProfiler},
    devtools::{Outcome, PlanStep, QueryHistory, QueryPlanViewer, QueryRun},
    documents::{
        BlockData, BlockEditor, BlockKind, Chapter, EpubReader, Favorite, Favorites, ZenMode,
    },
    editor::CodeEditor,
    feedback::{EmptyState, Notification, ResultView},
    files::FileItem,
    finance::{DrawingToolbar, IndicatorSelector, Overlay, Study, TickerTape, Tool as FinanceTool},
    forms::{
        Calendar, Cascade, Cascader, Choice, DropZone, FileInput, Form, FormField, InlineEdit,
        Input, InputEvent, Knob, ListInput, NumberInput, RelativeDatePicker, RelativeRange, Select,
        Switch, TagInput, TextInput, UnitInput,
    },
    generative::{
        AspectRatioOption, AspectRatioPicker, PromptEnhancer, SeedInput, StylePreset,
        StylePresetPicker,
    },
    git::{Commit, CommitList, DiffLayout, DiffViewer, lanes},
    i18n::{Direction, LOCALES, Locale, SkipLink},
    interaction::ScrollSync,
    layout::{
        Card, CardHeader, Container, Dock, DockPanel, DockSide, Fieldset, Sidebar, SimpleGrid,
        SplitPane, Well, ZStack, h_stack, resize_handle, v_stack,
    },
    lists::{DirEntry, ListItem, SortableList, Tree, TreeNode, VirtualList},
    maps::{LatLon, MapMarker, MapView, MapViewport},
    media::{ModelViewer, Orbit, Scrubber},
    menus::{ContextMenu, DropdownMenu, Menu, MenuItem},
    misc::CookieBanner,
    motion::{ProgressBar, Pulse},
    navigation::{GoToLine, NavGroup, NavItem, NavigationMenu, TabOverflowMenu},
    onboarding::{FeatureHighlight, Hotspot},
    overlays::{HoverCard, Popover},
    primitives::{Icon, IconName, Measure, Pressable, TooltipTrigger},
    project::{Priority, Status, Task, TaskList},
    settings::{KeyboardShortcutsList, Shortcut},
    shell::{ResizeBorder, TabBar, TitleBar, WindowControls, WindowTab, drag_region},
    tables::{Cell, Column, DataTable, FilterRule, Row, SortKey, TableToolbar, Test as TableTest},
    terminal::{CommandBlock, CommandState},
    theme::{
        ActiveTheme, AvatarSize, ContainerSize, ControlSize, Density, IconSize, Platform, Radius,
        TextSize,
    },
    tooling::{Knob as PlayKnob, Playground},
    typography::{
        Caption, Code, CopyableText, Ellipsis, EllipsisTooltip, Heading, KbdCombo, Label, Latex,
        Paragraph, Subtitle, Title,
    },
};
use gpui::{
    AnyElement, App, Axis, ElementId, Hsla, ImageSource, InteractiveElement, IntoElement,
    ParentElement, Rgba, Role, SharedString, SharedUri, StatefulInteractiveElement, Styled,
    Subscription as GpuiSub, WeakEntity, Window, canvas, div, fill, point, prelude::*, px, rems,
    size,
};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde_json::{Map, Value, json};

use crate::{
    catalogue::{
        CatalogueEvent, CatalogueView, accepted_file, best_body, best_label, best_title,
        extract_choices, extract_item_objects, non_empty_or, parse_tree_nodes, prop_bool,
        prop_disabled, prop_f64, prop_str, value_to_f64,
    },
    dashboard::ScreenNode,
    runtime,
};

struct HeldInput {
    entity: gpui::Entity<TextInput>,
    _sub: GpuiSub,
}

fn emit_event(
    view: &WeakEntity<CatalogueView>,
    state_key: &str,
    node_type: &str,
    event: &str,
    value: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |this, cx| {
        this.trigger_event(state_key, node_type, event, value, cx);
    });
}

fn resolved_locale(
    view_state: &CatalogueView,
    state_key: &str,
    node: &ScreenNode,
) -> (Locale, Option<String>) {
    let requested = view_state
        .value(state_key)
        .and_then(|value| {
            value
                .as_str()
                .or_else(|| value.get("locale").and_then(Value::as_str))
        })
        .map(ToOwned::to_owned)
        .or_else(|| prop_str(node, "locale"))
        .unwrap_or_else(|| "en-US".into());
    let locale = LOCALES
        .iter()
        .copied()
        .find(|locale| locale.tag == requested)
        .unwrap_or(LOCALES[0]);
    let fallback = (locale.tag != requested).then_some(requested);
    (locale, fallback)
}

fn i18n_catalogs(node: &ScreenNode) -> Result<BTreeMap<String, BTreeMap<String, String>>, String> {
    let raw = prop_str(node, "catalogs")
        .ok_or_else(|| "Catalogs are required for MessageItems.".to_owned())?;
    let catalogs: BTreeMap<String, BTreeMap<String, String>> =
        serde_json::from_str(&raw).map_err(|_| "Invalid catalogs JSON.".to_owned())?;
    let Some(first) = catalogs.values().next() else {
        return Err("Catalogs must contain at least one locale.".into());
    };
    let keys: BTreeSet<_> = first.keys().collect();
    if catalogs
        .values()
        .any(|catalog| catalog.keys().collect::<BTreeSet<_>>() != keys)
    {
        return Err("Catalogs must contain the same message keys.".into());
    }
    Ok(catalogs)
}

fn i18n_argument(value: &Value, locale_tag: &str) -> Result<String, String> {
    match value {
        Value::String(value) => Ok(value.clone()),
        Value::Number(value) => Ok(value.to_string()),
        Value::Bool(value) => Ok(value.to_string()),
        Value::Object(value) if value.contains_key("number") => {
            let number = value
                .get("number")
                .and_then(|value| match value {
                    Value::Number(value) => Some(value.to_string()),
                    Value::String(value) => Some(value.clone()),
                    _ => None,
                })
                .ok_or_else(|| "Invalid numeric argument.".to_owned())?;
            let decimals = value.get("decimals").and_then(value_to_f64).unwrap_or(0.);
            if !(0. ..=20.).contains(&decimals) || decimals.fract() != 0. {
                return Err("Invalid numeric argument decimals.".into());
            }
            crate::catalogue_ext::intl_format::format_message_number(
                &number,
                locale_tag,
                decimals as i64,
            )
            .map_err(|error| error.to_string())
        }
        Value::Object(value) if value.contains_key("date") => {
            let date = value
                .get("date")
                .and_then(Value::as_str)
                .ok_or_else(|| "Invalid date argument.".to_owned())?;
            crate::catalogue_ext::intl_format::format_message_date(
                date,
                locale_tag,
                value.get("timeZone").and_then(Value::as_str),
            )
            .map_err(|error| error.to_string())
        }
        _ => Err("Invalid message argument.".into()),
    }
}

fn i18n_message(
    template: &str,
    args: &Map<String, Value>,
    locale_tag: &str,
) -> Result<String, String> {
    let mut message = String::new();
    let mut remaining = template;
    while let Some(open) = remaining.find('{') {
        message.push_str(&remaining[..open]);
        let after_open = &remaining[open + 1..];
        let Some(close) = after_open.find('}') else {
            return Err("Unclosed message argument.".into());
        };
        let name = &after_open[..close];
        let value = args
            .get(name)
            .ok_or_else(|| format!("Missing argument: {name}"))?;
        message.push_str(&i18n_argument(value, locale_tag)?);
        remaining = &after_open[close + 1..];
    }
    message.push_str(remaining);
    Ok(message)
}

fn i18n_messages(node: &ScreenNode, locale_tag: &str) -> Result<Vec<String>, String> {
    let items = arr_objs(node, "messageItems");
    if items.is_empty() {
        return Ok(node
            .props
            .get("messages")
            .and_then(Value::as_array)
            .map(|messages| {
                messages
                    .iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect()
            })
            .unwrap_or_default());
    }
    let catalogs = i18n_catalogs(node)?;
    let catalog = catalogs
        .get(locale_tag)
        .ok_or_else(|| format!("No catalog for {locale_tag}."))?;
    items
        .iter()
        .map(|item| {
            let key =
                obj_str(item, &["key"]).ok_or_else(|| "Message key is required.".to_owned())?;
            let template = catalog
                .get(&key)
                .ok_or_else(|| format!("Missing message: {key}"))?;
            let args = item
                .get("args")
                .and_then(Value::as_str)
                .map(|raw| {
                    serde_json::from_str::<Map<String, Value>>(raw)
                        .map_err(|_| "Invalid message arguments JSON.".to_owned())
                })
                .transpose()?
                .unwrap_or_default();
            i18n_message(template, &args, locale_tag)
        })
        .collect()
}

struct I18nPresentation {
    messages: Vec<String>,
    number: String,
    date: String,
}

fn i18n_number_prop(node: &ScreenNode, key: &str) -> Option<String> {
    match node.props.get(key) {
        Some(Value::Number(value)) => Some(value.to_string()),
        Some(Value::String(value)) => Some(value.trim().to_owned()),
        _ => None,
    }
}

fn i18n_presentation(node: &ScreenNode, locale_tag: &str) -> Result<I18nPresentation, String> {
    crate::catalogue_ext::intl_format::validate_locale(locale_tag)
        .map_err(|error| error.to_string())?;
    let messages = i18n_messages(node, locale_tag)?;
    let decimals = match node.props.get("decimals") {
        Some(Value::String(value)) if value.trim().is_empty() => 0,
        Some(_) => i18n_number_prop(node, "decimals")
            .and_then(|value| value.parse::<i64>().ok())
            .ok_or_else(|| "Invalid decimal count.".to_owned())?,
        None => 2,
    };
    if !(0..=20).contains(&decimals) {
        return Err("Invalid decimal count.".into());
    }
    let value = i18n_number_prop(node, "value").ok_or_else(|| "Invalid number.".to_owned())?;
    let number =
        crate::catalogue_ext::intl_format::format_locale_number(&value, locale_tag, decimals)
            .map_err(|error| error.to_string())?;
    let date = match prop_str(node, "date") {
        Some(raw) => crate::catalogue_ext::intl_format::format_locale_date(
            &raw,
            locale_tag,
            prop_str(node, "timeZone").as_deref(),
        )
        .map_err(|error| error.to_string())?,
        None => String::new(),
    };
    Ok(I18nPresentation {
        messages,
        number,
        date,
    })
}

fn i18n_direction(locale_tag: &str, force_rtl: bool) -> Direction {
    if force_rtl {
        Direction::Rtl
    } else {
        crate::catalogue_ext::intl_format::is_rtl(locale_tag)
            .map(|rtl| if rtl { Direction::Rtl } else { Direction::Ltr })
            .unwrap_or(Direction::Ltr)
    }
}

fn i18n_requested_locale(view_state: &CatalogueView, state_key: &str, node: &ScreenNode) -> String {
    view_state
        .value(state_key)
        .and_then(|value| {
            value
                .as_str()
                .or_else(|| value.get("locale").and_then(Value::as_str))
        })
        .map(ToOwned::to_owned)
        .or_else(|| prop_str(node, "locale"))
        .filter(|locale| !locale.is_empty())
        .unwrap_or_else(|| "en-US".into())
}

fn i18n_force_rtl(node: &ScreenNode) -> bool {
    prop_str(node, "rtl").as_deref() == Some("true")
}

fn held_input(
    key: impl Into<SharedString>,
    initial: &str,
    placeholder: &str,
    multiline_rows: Option<(usize, usize)>,
    disabled: bool,
    view_state: &CatalogueView,
    state_key: &str,
    node_type: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> gpui::Entity<TextInput> {
    let initial_text = view_state
        .value(state_key)
        .and_then(Value::as_str)
        .unwrap_or(initial)
        .to_owned();
    let ph = placeholder.to_owned();
    let v = view.clone();
    let sk = state_key.to_owned();
    let nt = node_type.to_owned();
    let held = window.use_keyed_state(key.into(), cx, |window, cx| {
        let entity = cx.new(|cx| {
            let mut ti = TextInput::new(window, cx).placeholder(ph.clone());
            if let Some((min_r, max_r)) = multiline_rows {
                ti = ti.multi_line(min_r.max(1), max_r.max(min_r).max(1));
            }
            if !initial_text.is_empty() {
                ti.set_text(initial_text.clone(), cx);
            }
            ti.set_disabled(disabled, cx);
            ti
        });
        let _sub = cx.subscribe(&entity, move |_, input, event: &InputEvent, cx| {
            if *event == InputEvent::Changed {
                let text = input.read(cx).text().to_owned();
                emit_event(&v, &sk, &nt, "change", Value::String(text), cx);
            }
        });
        HeldInput { entity, _sub }
    });
    let entity = held.read(cx).entity.clone();
    if entity.read(cx).is_disabled() != disabled {
        entity.update(cx, |ti, cx| {
            ti.set_disabled(disabled, cx);
        });
    }
    entity
}

fn held_table_search(
    key: impl Into<SharedString>,
    initial: &str,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> gpui::Entity<TextInput> {
    let key = key.into();
    let initial = initial.to_owned();
    let state_key = key.to_string();
    let owner = view.clone();
    let held = window.use_keyed_state(key, cx, |window, cx| {
        let entity = cx.new(|cx| {
            let mut input = TextInput::new(window, cx).placeholder("Search");
            if !initial.is_empty() {
                input.set_text(initial.clone(), cx);
            }
            input.set_disabled(disabled, cx);
            input
        });
        let _sub = cx.subscribe(&entity, move |_, input, event: &InputEvent, cx| {
            if *event == InputEvent::Changed {
                let text = input.read(cx).text().to_owned();
                let _ = owner.update(cx, |this, cx| {
                    this.set_value(state_key.clone(), Value::String(text), cx);
                });
            }
        });
        HeldInput { entity, _sub }
    });
    let entity = held.read(cx).entity.clone();
    if entity.read(cx).is_disabled() != disabled {
        entity.update(cx, |input, cx| input.set_disabled(disabled, cx));
    }
    entity
}

#[derive(Clone, Default)]
struct DatasetViewerUiState {
    sorts: Vec<(SharedString, bool)>,
}

fn dataset_viewer_enabled(view: &CatalogueView, node_id: &str) -> bool {
    view.screen()
        .and_then(|screen| runtime::find_node(&screen.root, node_id))
        .is_some_and(|node| {
            node.node_type == "generative/DatasetViewer" && !view.control_is_disabled(node, node_id)
        })
}

fn emit_dataset_viewer_change(
    view: &mut CatalogueView,
    node_id: &str,
    component_type: &str,
    detail: Value,
    cx: &mut gpui::Context<CatalogueView>,
) {
    if !dataset_viewer_enabled(view, node_id) {
        return;
    }
    view.push_event(CatalogueEvent {
        node_id: node_id.to_owned(),
        component_type: component_type.to_owned(),
        event: "ely:change".into(),
        value: detail.clone(),
    });
    view.dispatch_actions(node_id, "ely:change", &detail, cx);
    cx.notify();
}

fn held_dataset_viewer_filter(
    key: impl Into<SharedString>,
    label: &str,
    placeholder: &str,
    disabled: bool,
    state_key: &str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> gpui::Entity<TextInput> {
    let key = key.into();
    let label = label.to_owned();
    let placeholder = placeholder.to_owned();
    let state_key = state_key.to_owned();
    let owner = view.clone();
    let held = window.use_keyed_state(key, cx, |window, cx| {
        let entity = cx.new(|cx| {
            let mut input = TextInput::new(window, cx)
                .label(label.clone())
                .placeholder(placeholder.clone());
            input.set_disabled(disabled, cx);
            input
        });
        let subscription = cx.subscribe(&entity, move |_, _, event: &InputEvent, cx| {
            if *event == InputEvent::Changed {
                let _ = owner.update(cx, |view, cx| {
                    if dataset_viewer_enabled(view, &state_key) {
                        // The primary filter is local-only, but changes page zero on redraw.
                        cx.notify();
                    }
                });
            }
        });
        HeldInput {
            entity,
            _sub: subscription,
        }
    });
    let entity = held.read(cx).entity.clone();
    if entity.read(cx).is_disabled() != disabled {
        entity.update(cx, |input, cx| input.set_disabled(disabled, cx));
    }
    entity
}

fn next_dataset_sorts(
    sorts: &[(SharedString, bool)],
    key: &SharedString,
    join: bool,
) -> Vec<(SharedString, bool)> {
    let previous = sorts.iter().position(|(known, _)| known == key);
    let next = previous.and_then(|index| match sorts[index].1 {
        true => Some(false),
        false => None,
    });
    let mut result: Vec<_> = if join {
        sorts
            .iter()
            .filter(|(known, _)| known != key)
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    if previous.is_none() {
        result.push((key.clone(), true));
    } else if let Some(rising) = next {
        let index = if join {
            previous.unwrap().min(result.len())
        } else {
            0
        };
        result.insert(index, (key.clone(), rising));
    }
    result
}

fn obj_str(obj: &serde_json::Map<String, Value>, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| match obj.get(*k) {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    })
}

fn obj_bool(obj: &serde_json::Map<String, Value>, key: &str) -> bool {
    obj.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn obj_f64(obj: &serde_json::Map<String, Value>, key: &str) -> Option<f64> {
    obj.get(key).and_then(value_to_f64)
}

fn component_date(raw: &str, prefix: &str) -> String {
    let value = raw.trim();
    let date = value.strip_prefix(prefix).unwrap_or(value).trim();
    date.strip_suffix('.').unwrap_or(date).trim().to_owned()
}

fn sub_agent_label(item: &serde_json::Map<String, Value>) -> String {
    obj_str(item, &["label", "title"]).unwrap_or_else(|| "Agent".into())
}

fn sub_agent_nodes(items: &[Value]) -> (Vec<TreeNode>, Vec<String>) {
    fn build(items: &[Value], open: &mut Vec<String>) -> Vec<TreeNode> {
        items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let item = item.as_object()?;
                let key =
                    obj_str(item, &["value", "id"]).unwrap_or_else(|| format!("agent-{index}"));
                let children = item
                    .get("children")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let status = obj_str(item, &["status"]);
                let progress = obj_f64(item, "progress").filter(|value| value.is_finite());
                let mut node = TreeNode::new(key.clone(), sub_agent_label(item));
                if let Some(note) = match (status.as_deref(), progress) {
                    (Some(status), Some(progress)) => Some(format!("{status} · {progress:.0}%")),
                    (Some(status), None) => Some(status.to_owned()),
                    (None, Some(progress)) => Some(format!("{progress:.0}%")),
                    (None, None) => None,
                } {
                    node = node.note(note);
                }
                if status.is_some_and(|status| status.eq_ignore_ascii_case("failed")) {
                    node = node.tone(Tone::Danger);
                }
                if obj_bool(item, "open") {
                    open.push(key);
                }
                if children.is_empty() {
                    Some(node)
                } else {
                    Some(node.children(build(children, open)))
                }
            })
            .collect()
    }

    let mut open = Vec::new();
    let nodes = build(items, &mut open);
    (nodes, open)
}

fn arr_objs(node: &ScreenNode, key: &str) -> Vec<serde_json::Map<String, Value>> {
    node.props
        .get(key)
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|v| v.as_object().cloned()).collect())
        .unwrap_or_default()
}

fn eval_number(text: &str) -> Option<f64> {
    let value = text.trim();
    let value = ["ms", "%", "s"]
        .into_iter()
        .find_map(|suffix| value.strip_suffix(suffix))
        .unwrap_or(value)
        .trim();
    (!value.is_empty())
        .then(|| value.replace(',', ""))
        .and_then(|value| value.parse::<f64>().ok())
}

fn eval_score(text: &str) -> Option<f32> {
    let number = eval_number(text)?;
    let share = if text.trim_end().ends_with('%') {
        number / 100.0
    } else {
        number
    };
    (0.0..=1.0).contains(&share).then_some(share as f32)
}

fn eval_text_width(text: &str, window: &Window) -> gpui::Pixels {
    let style = window.text_style();
    let size = style.font_size.to_pixels(window.rem_size());
    window
        .text_system()
        .shape_line(
            SharedString::from(text.to_owned()),
            size,
            &[style.to_run(text.len())],
            None,
        )
        .width
}

fn render_eval_result_table(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    disabled: bool,
    view: &WeakEntity<CatalogueView>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let columns: Vec<(String, String)> = arr_objs(node, "columns")
        .into_iter()
        .enumerate()
        .map(|(index, column)| {
            let key = obj_str(&column, &["value", "key"]).unwrap_or_else(|| format!("col-{index}"));
            let title = obj_str(&column, &["label", "title"]).unwrap_or_else(|| key.clone());
            (key, title)
        })
        .collect();
    let rows: Vec<Vec<String>> = arr_objs(node, "rows")
        .into_iter()
        .map(|row| {
            row.get("cells")
                .and_then(Value::as_array)
                .map(|cells| {
                    cells
                        .iter()
                        .map(|cell| match cell {
                            Value::String(text) => text.clone(),
                            Value::Number(number) => number.to_string(),
                            _ => String::new(),
                        })
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect();
    let title = prop_str(node, "title").unwrap_or_else(|| "Evaluation results".into());
    let (sort_column, descending) = view_state
        .value(state_key)
        .and_then(Value::as_object)
        .filter(|value| value.get("name").and_then(Value::as_str) == Some("eval-sort"))
        .and_then(|value| {
            Some((
                value.get("column")?.as_str()?.to_owned(),
                value.get("direction").and_then(Value::as_str) == Some("descending"),
            ))
        })
        .unwrap_or_default();
    let sort_index = columns.iter().position(|(key, _)| *key == sort_column);
    let mut ordered: Vec<usize> = (0..rows.len()).collect();
    if let Some(column) = sort_index {
        ordered.sort_by(|left, right| {
            let left = rows[*left]
                .get(column)
                .map(String::as_str)
                .unwrap_or_default();
            let right = rows[*right]
                .get(column)
                .map(String::as_str)
                .unwrap_or_default();
            let comparison = match (eval_number(left), eval_number(right)) {
                (Some(left), Some(right)) => left.total_cmp(&right),
                _ => left.to_lowercase().cmp(&right.to_lowercase()),
            };
            if descending {
                comparison.reverse()
            } else {
                comparison
            }
        });
    }
    let column_widths: Vec<_> = columns
        .iter()
        .enumerate()
        .map(|(index, (column, label))| {
            let rems = match column.as_str() {
                "case" => 10.,
                "result" => 6.,
                "score" => 8.,
                "tokens" => 7.,
                "time" => 6.,
                _ => 6.,
            };
            let scaled = window.rem_size() * rems;
            let widest_text = std::iter::once(label.as_str())
                .chain(
                    rows.iter()
                        .filter_map(|row| row.get(index).map(String::as_str)),
                )
                .fold(px(0.), |widest, text| {
                    widest.max(eval_text_width(text, window))
                });
            let chrome = if column == "score" {
                window.rem_size() + px(48.)
            } else {
                window.rem_size()
            };
            scaled.max(px(104.)).max(widest_text + chrome).ceil()
        })
        .collect();
    let table_width = column_widths
        .iter()
        .fold(px(0.), |width, column| width + *column);
    let table_id = gpui::ElementId::from(eid.clone());
    let mut table = div()
        .id((table_id.clone(), "eval-result-table"))
        .debug_selector(|| "eval-result-table".into())
        .role(Role::Table)
        .aria_label(title.clone())
        .aria_row_count(rows.len() + 1)
        .aria_column_count(columns.len())
        .flex()
        .flex_col()
        .min_w(table_width + px(2.))
        .border_1()
        .border_color(cx.theme().colors.border);
    let mut header = div()
        .id((table_id.clone(), "eval-result-table-header"))
        .role(Role::Row)
        .aria_row_index(1)
        .flex()
        .min_w(table_width)
        .border_b_1()
        .border_color(cx.theme().colors.border);
    for (index, (column, label)) in columns.iter().enumerate() {
        let duplicate_column = columns.iter().filter(|(key, _)| key == column).count() > 1;
        let next_descending = *column == sort_column && !descending;
        let direction = if next_descending {
            "descending"
        } else {
            "ascending"
        };
        let (event_view, event_key, event_type, event_column, event_direction) = (
            view.clone(),
            state_key.to_owned(),
            node.node_type.clone(),
            column.clone(),
            direction.to_owned(),
        );
        let sort_button = Button::new((table_id.clone(), format!("sort-{index}")), label.clone())
            .variant(ButtonVariant::Ghost)
            .disabled(disabled)
            .on_click(move |_, _, cx| {
                if disabled {
                    return;
                }
                emit_event(
                    &event_view,
                    &event_key,
                    &event_type,
                    "ely:change",
                    json!({
                        "name": "eval-sort",
                        "value": event_column.clone(),
                        "column": event_column.clone(),
                        "direction": event_direction.clone(),
                    }),
                    cx,
                );
                emit_event(
                    &event_view,
                    &event_key,
                    &event_type,
                    "ely:action",
                    json!({
                        "action": "sort-evaluations",
                        "column": event_column.clone(),
                        "direction": event_direction.clone(),
                    }),
                    cx,
                );
            });
        header = header.child(
            div()
                .id((table_id.clone(), format!("header-{index}")))
                .debug_selector({
                    let selector = if duplicate_column {
                        format!("eval-result-table-sort-{column}-{index}")
                    } else {
                        format!("eval-result-table-sort-{column}")
                    };
                    move || selector
                })
                .role(Role::ColumnHeader)
                .aria_column_index(index + 1)
                .flex_1()
                .min_w(column_widths[index])
                .px_2()
                .py_1()
                .child(sort_button),
        );
    }
    table = table.child(header);
    for (position, row_index) in ordered.into_iter().enumerate() {
        let row = &rows[row_index];
        let mut rendered = div()
            .id((table_id.clone(), format!("row-{row_index}")))
            .debug_selector(move || format!("eval-result-table-row-{row_index}"))
            .role(Role::Row)
            .aria_row_index(position + 2)
            .flex()
            .min_w(table_width)
            .border_b_1()
            .border_color(cx.theme().colors.border);
        for (column_index, (column, _)) in columns.iter().enumerate() {
            let duplicate_column = columns.iter().filter(|(key, _)| key == column).count() > 1;
            let value = row.get(column_index).cloned().unwrap_or_default();
            let content: AnyElement =
                if column == "result" && value == "Pass" {
                    div()
                        .debug_selector({
                            let selector =
                                format!("eval-result-table-value-{row_index}-{column_index}");
                            move || selector
                        })
                        .whitespace_nowrap()
                        .child(
                            Tag::new(
                                (
                                    table_id.clone(),
                                    format!("result-{row_index}-{column_index}"),
                                ),
                                value,
                            )
                            .tone(Tone::Success),
                        )
                        .into_any_element()
                } else if column == "result" && value == "Fail" {
                    div()
                        .debug_selector({
                            let selector =
                                format!("eval-result-table-value-{row_index}-{column_index}");
                            move || selector
                        })
                        .whitespace_nowrap()
                        .child(
                            Tag::new(
                                (
                                    table_id.clone(),
                                    format!("result-{row_index}-{column_index}"),
                                ),
                                value,
                            )
                            .tone(Tone::Danger),
                        )
                        .into_any_element()
                } else if column == "score" {
                    let mut score = div()
                        .debug_selector({
                            let selector =
                                format!("eval-result-table-score-{row_index}-{column_index}");
                            move || selector
                        })
                        .flex()
                        .items_center()
                        .gap_2()
                        .min_w_0();
                    if let Some(share) = eval_score(&value) {
                        score = score.child(
                        div()
                            .debug_selector({
                                let selector = format!(
                                    "eval-result-table-score-progress-{row_index}-{column_index}"
                                );
                                move || selector
                            })
                            .flex_1()
                            .min_w(px(48.))
                            .child(ProgressBar::new(
                                (table_id.clone(), format!("score-{row_index}-{column_index}")),
                                share,
                            )),
                    );
                    }
                    score
                        .child(
                            div()
                                .debug_selector({
                                    let selector = format!(
                                        "eval-result-table-score-label-{row_index}-{column_index}"
                                    );
                                    move || selector
                                })
                                .flex_none()
                                .whitespace_nowrap()
                                .child(value),
                        )
                        .into_any_element()
                } else {
                    div()
                        .debug_selector({
                            let selector =
                                format!("eval-result-table-value-{row_index}-{column_index}");
                            move || selector
                        })
                        .whitespace_nowrap()
                        .child(value)
                        .into_any_element()
                };
            rendered = rendered.child(
                div()
                    .id((table_id.clone(), format!("cell-{row_index}-{column_index}")))
                    .debug_selector({
                        let selector = if duplicate_column {
                            format!("eval-result-table-cell-{row_index}-{column}-{column_index}")
                        } else {
                            format!("eval-result-table-cell-{row_index}-{column}")
                        };
                        move || selector
                    })
                    .role(Role::Cell)
                    .aria_column_index(column_index + 1)
                    .flex_1()
                    .min_w(column_widths[column_index])
                    .px_2()
                    .py_2()
                    .child(content),
            );
        }
        table = table.child(rendered);
    }
    let mut root = div().flex().flex_col().gap_2();
    if !prop_bool(node, "hideHeading") {
        root = root.child(
            div()
                .debug_selector(|| "eval-result-table-heading".into())
                .child(Heading::new(2, title)),
        );
    }
    root.child(
        div()
            .id((table_id, "eval-result-table-scroll"))
            .debug_selector(|| "eval-result-table-scroll".into())
            .w_full()
            .overflow_x_scroll()
            .child(table),
    )
    .into_any_element()
}

fn icon_by_name(name: Option<&str>, fallback: IconName) -> IconName {
    let Some(raw) = name else {
        return fallback;
    };
    let key = raw.trim().to_ascii_lowercase();
    IconName::ALL
        .iter()
        .copied()
        .find(|icon| icon.name() == key)
        .unwrap_or(fallback)
}

fn button_variant(raw: Option<&str>) -> ButtonVariant {
    match raw.map(str::trim).unwrap_or("") {
        "primary" => ButtonVariant::Primary,
        "outline" => ButtonVariant::Outline,
        "ghost" => ButtonVariant::Ghost,
        "danger" | "destructive" => ButtonVariant::Danger,
        _ => ButtonVariant::Secondary,
    }
}

fn parse_hsla(raw: &str, fallback: Hsla) -> Hsla {
    let digits = raw.trim().trim_start_matches('#');
    let expanded: String = match digits.len() {
        3 | 4 => digits.chars().flat_map(|c| [c, c]).collect(),
        6 | 8 => digits.to_owned(),
        _ => return fallback,
    };
    let Ok(val) = u32::from_str_radix(&expanded, 16) else {
        return fallback;
    };
    let rgba = if expanded.len() == 8 {
        val
    } else {
        (val << 8) | 0xff
    };
    Rgba {
        r: ((rgba >> 24) & 0xff) as f32 / 255.0,
        g: ((rgba >> 16) & 0xff) as f32 / 255.0,
        b: ((rgba >> 8) & 0xff) as f32 / 255.0,
        a: (rgba & 0xff) as f32 / 255.0,
    }
    .into()
}

fn finite_or(v: f64, fallback: f64) -> f64 {
    if v.is_finite() { v } else { fallback }
}

fn clamp_share(v: f64) -> f32 {
    if !v.is_finite() {
        return 0.0;
    }
    if v > 1.0 {
        (v / 100.0).clamp(0.0, 1.0) as f32
    } else {
        v.clamp(0.0, 1.0) as f32
    }
}

fn parse_ts(raw: Option<&str>) -> Timestamp {
    raw.and_then(|s| s.trim().parse::<Timestamp>().ok())
        .unwrap_or(Timestamp::UNIX_EPOCH)
}

fn parse_date(raw: Option<&str>) -> Option<Date> {
    let s = raw?.trim();
    let date_part = s.split(['T', ' ']).next().unwrap_or(s);
    let mut parts = date_part.split('-');
    let y = parts.next()?.parse::<i16>().ok()?.clamp(-9998, 9998);
    let m = parts.next()?.parse::<i8>().ok()?.clamp(1, 12);
    let d = parts.next()?.parse::<i8>().ok()?.clamp(1, 31);
    Date::new(y, m, d).ok()
}

fn payment_submission_error(submission: &Value, now: Date) -> Option<&'static str> {
    let Some(values) = submission.get("formData").and_then(Value::as_object) else {
        return Some("Enter a card number that passes its check.");
    };
    let field = |name| values.get(name).and_then(Value::as_str).unwrap_or_default();
    let card: String = field("card_number")
        .chars()
        .filter(|character| !character.is_whitespace() && *character != '-')
        .collect();
    let amex = card.starts_with("34") || card.starts_with("37");
    let expected_card_length = if amex { 15 } else { 16 };
    if card.len() != expected_card_length
        || !card.bytes().all(|character| character.is_ascii_digit())
    {
        return Some("Enter a card number that passes its check.");
    }
    let luhn_sum: u32 = card
        .bytes()
        .rev()
        .enumerate()
        .map(|(index, digit)| {
            let mut digit = u32::from(digit - b'0');
            if index % 2 == 1 {
                digit *= 2;
                if digit > 9 {
                    digit -= 9;
                }
            }
            digit
        })
        .sum();
    if luhn_sum % 10 != 0 {
        return Some("Enter a card number that passes its check.");
    }

    let expiry = field("expiry").trim();
    let Some((month, year)) = expiry.split_once('/') else {
        return Some("Enter a current or future month as MM/YY.");
    };
    let Ok(month) = month.trim().parse::<i8>() else {
        return Some("Enter a current or future month as MM/YY.");
    };
    let year = year.trim();
    if year.len() != 2 || !year.bytes().all(|character| character.is_ascii_digit()) {
        return Some("Enter a current or future month as MM/YY.");
    }
    let Ok(year) = year.parse::<i16>() else {
        return Some("Enter a current or future month as MM/YY.");
    };
    let year = 2000 + year;
    if !(1..=12).contains(&month) || (year, month) < (now.year(), now.month()) {
        return Some("Enter a current or future month as MM/YY.");
    }

    let cvc = field("cvc");
    let expected_cvc_length = if amex { 4 } else { 3 };
    if cvc.len() != expected_cvc_length || !cvc.bytes().all(|character| character.is_ascii_digit())
    {
        return Some("Enter the full security code.");
    }
    if field("name").trim().is_empty() {
        return Some("Enter the name on the card.");
    }
    None
}

fn payment_now(raw: Option<&str>) -> Date {
    parse_date(raw).unwrap_or_else(|| jiff::Zoned::now().date())
}

fn parse_bytes(raw: &str) -> u64 {
    let trimmed = raw.trim();
    if let Ok(n) = trimmed.parse::<u64>() {
        return n.max(1);
    }
    let lower = trimmed.to_ascii_lowercase();
    let num_part: String = lower
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let base = num_part
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(1.0);
    let mult = if lower.contains("gb") {
        1_000_000_000.0
    } else if lower.contains("mb") {
        1_000_000.0
    } else if lower.contains("kb") {
        1_000.0
    } else {
        1.0
    };
    (base * mult).max(1.0) as u64
}

fn img_source(raw: &str) -> ImageSource {
    if raw.starts_with("http://") || raw.starts_with("https://") {
        SharedUri::from(raw.to_owned()).into()
    } else {
        PathBuf::from(raw).into()
    }
}

fn json_to_cell(v: &Value) -> Cell {
    match v {
        Value::Null => Cell::Empty,
        Value::String(s) => Cell::Text(s.clone().into()),
        Value::Number(n) => n
            .as_f64()
            .filter(|f| f.is_finite())
            .map(Cell::Number)
            .unwrap_or_else(|| Cell::Text(n.to_string().into())),
        Value::Bool(b) => Cell::Tag(
            if *b { "true" } else { "false" }.into(),
            if *b { Tone::Success } else { Tone::Neutral },
        ),
        Value::Object(map) => Cell::Text(
            obj_str(map, &["label", "text", "value"])
                .unwrap_or_default()
                .into(),
        ),
        Value::Array(arr) => Cell::Text(format!("{} items", arr.len()).into()),
    }
}

fn spark_values(value: &Value) -> Option<Vec<f32>> {
    let values: Vec<f32> = value
        .as_str()?
        .split_whitespace()
        .filter_map(|point| point.rsplit_once(',').map(|(_, y)| y))
        .filter_map(|y| y.parse::<f32>().ok())
        .filter(|value| value.is_finite())
        .collect();
    (!values.is_empty()).then_some(values)
}

fn quota_share(value: &Value) -> Option<f32> {
    let quota = match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.parse::<f64>().ok(),
        _ => None,
    }?;
    (quota.is_finite() && quota != 0.0).then_some((quota / 100.0) as f32)
}

fn table_row_cells(row: &Value, col_count: usize) -> Vec<Cell> {
    let mut cells: Vec<Cell> = if let Some(list) = row.as_array() {
        list.iter().map(json_to_cell).collect()
    } else if let Some(list) = row.get("cells").and_then(Value::as_array) {
        list.iter().map(json_to_cell).collect()
    } else {
        vec![json_to_cell(row)]
    };
    cells.resize(col_count, Cell::Empty);
    if let Some(values) = row.get("trend").and_then(spark_values)
        && let Some(cell) = cells.get_mut(5)
    {
        *cell = Cell::Spark(values);
    }
    if let Some(share) = row.get("quota").and_then(quota_share)
        && let Some(cell) = cells.get_mut(6)
    {
        *cell = Cell::Progress(share);
    }
    cells
}

fn extract_table_columns(node: &ScreenNode) -> Vec<String> {
    let cols: Vec<String> = node
        .props
        .get("columns")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(i, c)| {
                    c.as_str()
                        .map(ToOwned::to_owned)
                        .or_else(|| {
                            c.as_object()
                                .and_then(|m| obj_str(m, &["label", "title", "name"]))
                        })
                        .unwrap_or_else(|| format!("Column {}", i + 1))
                })
                .collect()
        })
        .unwrap_or_default();
    if cols.is_empty() {
        vec!["Item".into(), "Value".into()]
    } else {
        cols
    }
}

fn extract_table_rows(node: &ScreenNode, col_count: usize) -> Vec<Row> {
    node.props
        .get("rows")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, r)| {
                    let key = r
                        .as_object()
                        .and_then(|m| obj_str(m, &["key", "id", "value"]))
                        .unwrap_or_else(|| format!("row-{ix}"));
                    Row::new(key, table_row_cells(r, col_count))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn extract_choices_from_values(values: Option<&Value>) -> Vec<Choice> {
    values
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .enumerate()
                .filter_map(|(index, value)| {
                    value
                        .as_str()
                        .map(|value| Choice::new(value, value))
                        .or_else(|| {
                            value.as_object().map(|object| {
                                let label = obj_str(object, &["label", "title", "name", "value"])
                                    .unwrap_or_else(|| format!("Option {}", index + 1));
                                let value = obj_str(object, &["value", "id", "label"])
                                    .unwrap_or_else(|| format!("option-{index}"));
                                Choice::new(value, label)
                            })
                        })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn render_semantic_data_table(
    node: &ScreenNode,
    id: gpui::ElementId,
    state_key: &str,
    view_state: &CatalogueView,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let col_labels = extract_table_columns(node);
    let col_count = col_labels.len();
    let columns: Vec<Column> = col_labels
        .into_iter()
        .enumerate()
        .map(|(index, title)| Column::new(format!("col-{index}"), title))
        .collect();
    let rows = extract_table_rows(node, col_count);
    let search_key = format!("{state_key}:search");
    let search = held_table_search(
        SharedString::from(format!("{state_key}:search")),
        view_state
            .value(&search_key)
            .and_then(Value::as_str)
            .unwrap_or_default(),
        disabled,
        window,
        cx,
        view,
    );
    let filter_key = format!("{state_key}:filter");
    let filter = view_state
        .value(&filter_key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let hidden_key = format!("{state_key}:hidden");
    let hidden: Vec<SharedString> = view_state
        .value(&hidden_key)
        .and_then(Value::as_array)
        .map(|keys| {
            keys.iter()
                .filter_map(Value::as_str)
                .map(SharedString::from)
                .collect()
        })
        .unwrap_or_default();
    let density_key = format!("{state_key}:density");
    let density = match view_state.value(&density_key).and_then(Value::as_str) {
        Some("compact") => Density::Compact,
        _ => Density::Standard,
    };

    let filter_options = extract_choices_from_values(node.props.get("filterOptions"));
    let mut table = DataTable::new((id.clone(), "table"), columns.clone())
        .rows(rows)
        .query(search.read(cx).text().to_owned())
        .hidden(hidden.clone())
        .density(density)
        .disabled(disabled);
    if !filter.is_empty() && col_count > 1 {
        table = table.filters(
            [FilterRule {
                column: "col-1".into(),
                test: TableTest::Contains,
                value: filter.clone().into(),
            }],
            false,
        );
    }

    let column_choices: Vec<(SharedString, SharedString)> = columns
        .iter()
        .map(|column| (column.key().clone(), column.title().clone()))
        .collect();
    let (columns_view, columns_key) = (view.clone(), hidden_key.clone());
    let (export_view, export_key, export_type) =
        (view.clone(), state_key.to_owned(), node.node_type.clone());
    let toolbar = TableToolbar::new((id.clone(), "toolbar"))
        .search(&search)
        .columns(column_choices, hidden, move |keys, _, cx| {
            let values = Value::Array(
                keys.iter()
                    .map(|key| Value::String(key.to_string()))
                    .collect(),
            );
            let _ = columns_view.update(cx, |this, cx| {
                this.set_value(columns_key.clone(), values, cx);
            });
        })
        .export(move |_, cx| {
            let _ = export_view.update(cx, |this, cx| {
                this.trigger_event(
                    &export_key,
                    &export_type,
                    "ely:action",
                    json!({"action":"export"}),
                    cx,
                );
            });
        })
        .disabled(disabled);

    let mut controls = h_stack().w_full().flex_wrap().items_center().gap_1();
    if !filter_options.is_empty() {
        let mut choices = vec![Choice::new("", "All statuses")];
        choices.extend(filter_options);
        let (filter_view, filter_state, filter_node, filter_type) = (
            view.clone(),
            filter_key,
            state_key.to_owned(),
            node.node_type.clone(),
        );
        controls = controls.child(
            div().debug_selector(|| "table-status-filter".into()).child(
                Select::new((id.clone(), "status"), choices)
                    .label("Status")
                    .selected(filter)
                    .disabled(disabled)
                    .on_change(move |value, _, cx| {
                        let value = value.to_string();
                        let _ = filter_view.update(cx, |this, cx| {
                            this.set_value(filter_state.clone(), json!(value.clone()), cx);
                            this.trigger_event(
                                &filter_node,
                                &filter_type,
                                "ely:change",
                                json!({"action":"filter", "column":1, "value":value}),
                                cx,
                            );
                        });
                    }),
            ),
        );
    }
    let (density_view, density_state) = (view.clone(), density_key);
    controls = controls
        .child(div().flex_1().min_w_0().child(toolbar))
        .child(
            div()
                .debug_selector(|| "table-density-trigger".into())
                .child(
                    Button::new(
                        (id.clone(), "density"),
                        if density == Density::Compact {
                            "Density: compact"
                        } else {
                            "Density"
                        },
                    )
                    .variant(ButtonVariant::Ghost)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        if disabled {
                            return;
                        }
                        let _ = density_view.update(cx, |this, cx| {
                            let next = if this.value(&density_state).and_then(Value::as_str)
                                == Some("compact")
                            {
                                "standard"
                            } else {
                                "compact"
                            };
                            this.set_value(density_state.clone(), json!(next), cx);
                        });
                    }),
                ),
        );
    v_stack()
        .w_full()
        .gap_2()
        .child(controls)
        .child(table)
        .into_any_element()
}

fn extract_string_list(node: &ScreenNode, key: &str) -> Vec<String> {
    node.props
        .get(key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| {
                    v.as_str().map(ToOwned::to_owned).or_else(|| {
                        v.as_object()
                            .and_then(|m| obj_str(m, &["label", "title", "name", "value"]))
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_cascade_nodes(items: &[Value]) -> Vec<Cascade> {
    items
        .iter()
        .enumerate()
        .filter_map(|(ix, v)| {
            if let Some(s) = v.as_str() {
                return Some(Cascade::new(s.to_owned(), s.to_owned()));
            }
            let obj = v.as_object()?;
            let label = obj_str(obj, &["label", "title", "name", "value"])
                .unwrap_or_else(|| format!("Option {}", ix + 1));
            let value = obj_str(obj, &["value", "id", "name", "label"])
                .unwrap_or_else(|| format!("opt-{ix}"));
            let mut node = Cascade::new(value, label);
            if let Some(children) = obj.get("children").and_then(Value::as_array) {
                for ch in parse_cascade_nodes(children) {
                    node = node.child(ch);
                }
            }
            Some(node)
        })
        .collect()
}

fn find_cascade_path(nodes: &[Cascade], target: &str) -> Option<Vec<SharedString>> {
    for node in nodes {
        if node.value == target || node.label == target {
            return Some(vec![node.value.clone()]);
        }
        if let Some(mut sub) = find_cascade_path(&node.children, target) {
            let mut path = vec![node.value.clone()];
            path.append(&mut sub);
            return Some(path);
        }
    }
    None
}

fn parse_plan_step(v: &Value, depth: usize, ix: usize) -> PlanStep {
    let obj = v.as_object();
    let key = obj
        .and_then(|m| obj_str(m, &["key", "id"]))
        .unwrap_or_else(|| format!("step-{depth}-{ix}"));
    let op = obj
        .and_then(|m| obj_str(m, &["op", "label", "name"]))
        .unwrap_or_else(|| "Scan".into());
    let cost = obj
        .and_then(|m| obj_f64(m, "cost"))
        .filter(|c| c.is_finite() && *c > 0.0)
        .unwrap_or(1.0);
    let rows = obj
        .and_then(|m| m.get("rows"))
        .and_then(Value::as_u64)
        .unwrap_or(1);
    let ms = obj
        .and_then(|m| obj_f64(m, "ms"))
        .filter(|t| t.is_finite() && *t >= 0.0)
        .unwrap_or(0.5);
    let mut step = PlanStep::new(key, op, cost, rows, ms);
    if let Some(target) = obj.and_then(|m| obj_str(m, &["on", "target"])) {
        step = step.on(target);
    }
    if let Some(children) = obj
        .and_then(|m| m.get("children"))
        .and_then(Value::as_array)
    {
        for (cix, child) in children.iter().enumerate() {
            step = step.child(parse_plan_step(child, depth + 1, cix));
        }
    }
    step
}

fn parse_menu_items(
    raw: &[Value],
    root_disabled: bool,
    view: &WeakEntity<CatalogueView>,
    state_key: &str,
    node_type: &str,
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> Menu {
    crate::catalogue_ext::native_menus::parse_menu_items(
        raw,
        root_disabled,
        view,
        state_key,
        node_type,
        id,
        window,
        cx,
    )
}

fn balanced_panes(items: Vec<String>, id: SharedString) -> AnyElement {
    if items.len() == 1 {
        return Well::new()
            .child(
                div()
                    .p_3()
                    .child(Label::new(items.into_iter().next().unwrap())),
            )
            .into_any_element();
    }
    let midpoint = items.len() / 2;
    let right = items[midpoint..].to_vec();
    let left = items[..midpoint].to_vec();
    SplitPane::new(
        SharedString::from(format!("{id}-pane-{midpoint}")),
        Axis::Horizontal,
        px(60.),
    )
    .pane(balanced_panes(
        left,
        SharedString::from(format!("{id}-left")),
    ))
    .pane(balanced_panes(
        right,
        SharedString::from(format!("{id}-right")),
    ))
    .into_any_element()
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
    accounts::render(kind, node, eid, state_key, view_state, window, cx, view)
        .or_else(|| controls::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| workspace::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| finance_forms::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| generation::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| localization::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| layout_media::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| navigation::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| tools::render(kind, node, eid, state_key, view_state, window, cx, view))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{component_date, sub_agent_label, sub_agent_nodes};

    #[test]
    fn subscription_dates_do_not_repeat_component_phrases() {
        let renews = component_date("Renews on 1 October 2026.", "Renews on ");
        let resets = component_date("Resets on 1 October.", "Resets on ");

        assert_eq!(renews, "1 October 2026");
        assert_eq!(resets, "1 October");
        assert_eq!(format!("Renews on {renews}."), "Renews on 1 October 2026.");
        assert_eq!(format!("Resets on {resets}."), "Resets on 1 October.");
    }

    #[test]
    fn sub_agent_tree_keeps_nested_labels_and_declared_open_nodes() {
        let items = json!([
            {
                "value": "lead",
                "label": "Lead: lift the dark theme",
                "open": true,
                "children": [
                    {"value": "research", "label": "Research: contrast in dark themes"},
                    {
                        "value": "code",
                        "label": "Code: change the lift",
                        "open": true,
                        "children": [{"value": "tests", "label": "Tests: run the theme suite"}]
                    }
                ]
            }
        ]);
        let items = items.as_array().expect("fixture items");
        let lead = items[0].as_object().expect("lead agent");
        let code = lead["children"][1].as_object().expect("code agent");
        let tests = code["children"][0].as_object().expect("test agent");

        assert_eq!(sub_agent_label(lead), "Lead: lift the dark theme");
        assert_eq!(sub_agent_label(code), "Code: change the lift");
        assert_eq!(sub_agent_label(tests), "Tests: run the theme suite");

        let (nodes, open) = sub_agent_nodes(items);
        assert_eq!(nodes.len(), 1);
        assert_eq!(open, vec!["lead".to_owned(), "code".to_owned()]);
    }
}

mod accounts;
mod controls;
mod finance_forms;
mod generation;
mod layout_media;
mod localization;
mod navigation;
mod tools;
mod workspace;
