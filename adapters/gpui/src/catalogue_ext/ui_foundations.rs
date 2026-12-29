use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt,
    path::Path,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton, QuickAction, QuickActions},
    data_display::Tone,
    feedback::{
        Countdown, ErrorBoundary, Notification, NotificationCenter, Timer, Toast, ToastViewport,
        Toaster,
    },
    forms::{
        Choice, CronEditor, FontPicker, GradientEditor, GradientStop, IconPicker, Input,
        InputAddon, InputEvent, InputGroup, MentionInput, MonthPicker, NumberInput, QuarterPicker,
        ScrubInput, TextInput, TransferList, WeekPicker, YearPicker, mention_highlights,
    },
    i18n::SkipLink,
    interaction::Resizable,
    layout::{
        AspectRatio, Card, CardHeader, Container, Dock, DockPanel, DockSide, Drawer, FloatingPanel,
        Page, PaneGroup, ScrollArea, ScrollShadow, ScrollToTop, Scrollbar, Sheet, Sidebar,
        StickyHeader, Viewport, Workspace, h_stack, v_stack,
    },
    lists::{InfiniteList, ListItem, SortableList, SwipeAction, SwipeableListItem, VirtualList},
    menus::{Menu, MenuItem, PieItem, PieMenu, SearchableMenu},
    navigation::{
        Anchor, Command, CommandPalette, NavGroup, NavItem, NavigationMenu, QuickOpen,
        QuickSwitcher, SearchFilter, SearchPalette, Sections, TabPlacement, TableOfContents, Tabs,
    },
    onboarding::{
        FeedbackWidget, HelpArticle, HelpPanel, KeyboardShortcutCheatsheet, OnboardingStep,
        OnboardingWizard, SetupChecklist, SetupTask,
    },
    overlays::{
        FloatingToolbar, HoverCard, Lightbox, Peek, Popover, Slide, Spotlight, Tour, TourStep,
    },
    primitives::{
        Backdrop, FocusRing, FocusScope, HelpTooltip, Icon, IconName, Image, IntersectionObserver,
        Measure, Place, Pressable, Severity, TooltipTrigger,
    },
    settings::Shortcut,
    tables::{Aggregate, Cell, Column, DataGrid, PivotTable, Spreadsheet, TreeRow, TreeTable},
    theme::{ActiveTheme, ContainerSize, ControlSize, IconSize, Radius, TextSize},
    typography::{
        Caption, CurrencyText, DateTimeText, DurationStyle, DurationText, EllipsisTooltip,
        FileSizeText, GradientText, Label, MiddleEllipsis, NumberText, Paragraph, PercentText,
        PluralText, RelativeTime, ShimmerText, Typewriter,
    },
};
use gpui::{
    AnyElement, App, Axis, Bounds, Hsla, ImageSource, InteractiveElement, IntoElement, Keystroke,
    OperatingSystem, ParentElement, Pixels, Rgba, ScrollHandle, SharedString, SharedUri,
    StatefulInteractiveElement, Styled, Subscription, WeakEntity, Window, div, point, prelude::*,
    px, size,
};
use jiff::{Timestamp, fmt::strtime, tz::TimeZone};
use serde_json::{Value, json};

use crate::{
    catalogue::{
        CatalogueView, best_body, best_label, best_title, extract_choices, extract_item_objects,
        non_empty_or, prop_bool, prop_disabled, prop_f64, prop_str, value_to_f64,
    },
    dashboard::ScreenNode,
};

#[derive(Debug)]
struct UiError(String);

fn format_runs(node: &ScreenNode, make: impl Fn(&Value) -> AnyElement) -> Option<AnyElement> {
    let runs = node.props.get("formats")?.as_array()?;
    if runs.is_empty() {
        return None;
    }
    let mut stack = v_stack().gap_2();
    for (index, run) in runs.iter().enumerate() {
        let label = run.get("label").and_then(Value::as_str).unwrap_or_default();
        let selector = format!("typography-format-run-{}-{index}", node.id);
        stack = stack.child(
            div()
                .debug_selector(move || selector)
                .flex()
                .flex_wrap()
                .min_w_0()
                .gap_2()
                .child(
                    div()
                        .debug_selector({
                            let selector = format!("typography-format-value-{}-{index}", node.id);
                            move || selector
                        })
                        .min_w_0()
                        .child(make(run)),
                )
                .child(
                    div()
                        .debug_selector({
                            let selector = format!("typography-format-label-{}-{index}", node.id);
                            move || selector
                        })
                        .min_w_0()
                        .child(Label::new(label)),
                ),
        );
    }
    Some(stack.into_any_element())
}

impl fmt::Display for UiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for UiError {}

struct HeldInput {
    entity: gpui::Entity<TextInput>,
    _sub: Subscription,
}

const MAX_STATIC_STR_BYTES: usize = 128;

fn static_str(raw: &str, fallback: &'static str) -> &'static str {
    static INTERNED: OnceLock<Mutex<BTreeSet<&'static str>>> = OnceLock::new();
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_STATIC_STR_BYTES {
        return fallback;
    }
    let cache = INTERNED.get_or_init(|| Mutex::new(BTreeSet::new()));
    let Ok(mut set) = cache.lock() else {
        return fallback;
    };
    if let Some(&existing) = set.get(trimmed) {
        return existing;
    }
    if set.len() >= 512 {
        return fallback;
    }
    let leaked: &'static str = Box::leak(trimmed.to_owned().into_boxed_str());
    set.insert(leaked);
    leaked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_str_rejects_long_values_without_changing_normal_values() {
        assert_eq!(static_str(" EUR ", "USD"), "EUR");
        assert_eq!(
            static_str(&"x".repeat(MAX_STATIC_STR_BYTES + 1), "USD"),
            "USD"
        );
    }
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

fn parse_severity(raw: Option<&str>) -> Severity {
    match raw.map(str::trim).unwrap_or("") {
        "danger" | "error" => Severity::Danger,
        "warning" | "warn" => Severity::Warning,
        "success" | "ok" => Severity::Success,
        _ => Severity::Info,
    }
}

fn parse_tone(raw: Option<&str>) -> Tone {
    match raw.map(str::trim).unwrap_or("") {
        "danger" | "error" => Tone::Danger,
        "warning" | "warn" => Tone::Warning,
        "success" | "ok" => Tone::Success,
        "accent" | "info" | "primary" => Tone::Accent,
        _ => Tone::Neutral,
    }
}

fn parse_hsla(raw: &str, fallback: Hsla) -> Hsla {
    let digits = raw.trim().trim_start_matches('#');
    let doubled = || digits.chars().flat_map(|c| [c, c]);
    let long: String = match digits.len() {
        3 => doubled().chain("ff".chars()).collect(),
        4 => doubled().collect(),
        6 => format!("{digits}ff"),
        8 => digits.to_owned(),
        _ => return fallback,
    };
    let Ok(v) = u32::from_str_radix(&long, 16) else {
        return fallback;
    };
    let ch = |shift: u32| ((v >> shift) & 0xff) as f32 / 255.0;
    Rgba {
        r: ch(24),
        g: ch(16),
        b: ch(8),
        a: ch(0),
    }
    .into()
}

fn image_source(raw: &str) -> ImageSource {
    if raw.starts_with("http://") || raw.starts_with("https://") {
        SharedUri::from(raw.to_owned()).into()
    } else {
        Path::new(raw).into()
    }
}

fn parse_timestamp(raw: Option<&str>) -> Timestamp {
    let Some(text) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Timestamp::now();
    };
    if let Ok(ts) = text.parse::<Timestamp>() {
        return ts;
    }
    if let Ok(dt) = text.parse::<jiff::civil::DateTime>()
        && let Ok(zoned) = dt.to_zoned(TimeZone::UTC)
    {
        return zoned.timestamp();
    }
    if let Ok(date) = text.parse::<jiff::civil::Date>()
        && let Ok(zoned) = date.at(0, 0, 0, 0).to_zoned(TimeZone::UTC)
    {
        return zoned.timestamp();
    }
    Timestamp::now()
}

fn is_valid_keystroke(spec: &str) -> bool {
    !spec.is_empty()
        && spec.split_whitespace().all(|part| {
            Keystroke::parse_with_os(part, OperatingSystem::Mac).is_ok()
                && Keystroke::parse_with_os(part, OperatingSystem::Windows).is_ok()
                && Keystroke::parse_with_os(part, OperatingSystem::Linux).is_ok()
        })
}

fn normalize_keystroke(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if is_valid_keystroke(trimmed) {
        return Some(trimmed.to_owned());
    }
    let mut mods = Vec::new();
    let mut s = trimmed.to_owned();
    for (sym, name) in [("⌘", "cmd"), ("⌃", "ctrl"), ("⌥", "alt"), ("⇧", "shift")] {
        if s.contains(sym) {
            mods.push(name);
            s = s.replace(sym, "");
        }
    }
    let normalized = if mods.is_empty() {
        let mut parts: Vec<String> = s
            .split(['+', ' '])
            .filter(|p| !p.is_empty())
            .map(|p| p.to_ascii_lowercase())
            .collect();
        if let Some(last) = parts.last_mut()
            && last == "?"
        {
            *last = "shift-/".to_owned();
        }
        parts.join("-")
    } else {
        let key = s
            .trim()
            .trim_matches('+')
            .trim_matches('-')
            .to_ascii_lowercase();
        if key.is_empty() {
            return None;
        }
        mods.push(&key);
        mods.join("-")
    };
    is_valid_keystroke(&normalized).then_some(normalized)
}

fn prop_open(view_state: &CatalogueView, state_key: &str, node: &ScreenNode) -> bool {
    view_state
        .value(state_key)
        .and_then(Value::as_bool)
        .unwrap_or_else(|| prop_bool(node, "open") || prop_bool(node, "checked"))
}

fn emit_event(
    view: &WeakEntity<CatalogueView>,
    key: &str,
    node_type: &str,
    event: &str,
    value: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |this, cx| {
        this.trigger_event(key, node_type, event, value, cx);
    });
}

#[allow(clippy::too_many_arguments)]
fn use_synced_input(
    eid: &SharedString,
    suffix: &str,
    initial: &str,
    placeholder: &str,
    state_key: &str,
    node_type: &str,
    mention: bool,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> gpui::Entity<TextInput> {
    let key = (gpui::ElementId::from(eid.clone()), suffix.to_owned());
    let init = initial.to_owned();
    let ph = placeholder.to_owned();
    let sk = state_key.to_owned();
    let ntype = node_type.to_owned();
    let v = view.clone();
    let held = window.use_keyed_state(key, cx, |window, cx| {
        let entity = cx.new(|cx| {
            let mut ti = TextInput::new(window, cx).placeholder(ph.clone());
            if mention {
                ti = ti.highlighter(mention_highlights);
            }
            if !init.is_empty() {
                ti.set_text(init.clone(), cx);
            }
            ti
        });
        let _sub = cx.subscribe(&entity, move |_, input, event: &InputEvent, cx| {
            if *event == InputEvent::Changed {
                let text = input.read(cx).text().to_owned();
                emit_event(&v, &sk, &ntype, "change", Value::String(text), cx);
            }
        });
        HeldInput { entity, _sub }
    });
    held.read(cx).entity.clone()
}

fn extract_string_items(node: &ScreenNode) -> Vec<String> {
    let Some(arr) = node.props.get("items").and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|v| {
            v.as_str().map(ToOwned::to_owned).or_else(|| {
                v.get("label")
                    .or_else(|| v.get("title"))
                    .or_else(|| v.get("value"))
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
            })
        })
        .collect()
}

fn render_children_group(
    node: &ScreenNode,
    eid: &SharedString,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Vec<AnyElement> {
    node.children
        .iter()
        .enumerate()
        .map(|(idx, child)| {
            let ceid = SharedString::from(format!("{eid}-ch-{idx}"));
            let ckey = prop_str(child, "name").unwrap_or_else(|| child.id.clone());
            if let Some(el) = render(
                &child.node_type,
                child,
                &ceid,
                &ckey,
                view_state,
                window,
                cx,
                view,
            ) {
                return el;
            }
            let title = best_title(child);
            let body = best_body(child);
            if !title.is_empty() || body.is_some() {
                let mut card = Card::new();
                if !title.is_empty() {
                    let mut hdr = CardHeader::new(title);
                    if let Some(b) = body {
                        hdr = hdr.description(b);
                    }
                    card = card.header(hdr);
                } else if let Some(b) = body {
                    card = card.child(Paragraph::new(b));
                }
                for sub in render_children_group(child, &ceid, view_state, window, cx, view) {
                    card = card.child(sub);
                }
                return card.into_any_element();
            }
            Label::new(non_empty_or(&best_label(child), &child.node_type)).into_any_element()
        })
        .collect()
}

fn str_from_obj(obj: &serde_json::Map<String, Value>, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(s) = obj.get(*key).and_then(Value::as_str) {
            return Some(s.to_owned());
        }
    }
    None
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
    feedback::render(kind, node, eid, state_key, view_state, window, cx, view)
        .or_else(|| forms::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| layout::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| lists::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| navigation::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| overlays::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| primitives::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| tables_text::render(kind, node, eid, state_key, view_state, window, cx, view))
}

mod feedback;
mod forms;
mod layout;
mod lists;
mod navigation;
mod overlays;
mod primitives;
mod tables_text;
