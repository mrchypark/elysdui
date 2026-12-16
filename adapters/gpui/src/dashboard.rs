//! elysdui v1 Screen validation, Perses DashboardSpec projection, and extensible GPUI DashboardGrid renderer.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    rc::Rc,
};

use ely_gpui_component::{
    dashboard::{DashboardCard, DashboardGrid, Tile},
    data_display::{Badge, Statistic, Tone},
    feedback::Alert,
    layout::{h_stack, v_stack, ScrollArea},
    primitives::Severity,
    typography::{Caption, Label},
};
use gpui::{
    div, prelude::*, px, AnyElement, App, ElementId, IntoElement, ParentElement, SharedString,
    Styled, Window,
};
use gpui_liveplot::{
    LineStyle, Plot, PlotView, PlotViewConfig, Point as PlotPoint, Rgba, Series, SeriesKind,
    Theme as PlotTheme,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::profile::{
    is_valid_node_id, reject_ambiguous_json, MAX_DEPTH, MAX_NODES, MAX_RESPONSE_BYTES,
    MAX_STRING_BYTES,
};

pub const SCHEMA_VERSION: &str = "1";
pub const MAX_SCHEMA_BYTES: usize = MAX_RESPONSE_BYTES;
pub const HARD_MAX_STRING_BYTES: usize = 262_144;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenError {
    pub message: String,
}

impl ScreenError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ScreenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ScreenError {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    pub version: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loader: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub templates: BTreeMap<String, Value>,
    pub root: ScreenNode,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenNode {
    pub id: String,
    #[serde(rename = "type", default)]
    pub node_type: String,
    #[serde(default)]
    pub props: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bindings: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<ScreenNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Value>,
    #[serde(rename = "use", default, skip_serializing_if = "Option::is_none")]
    pub use_template: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, Value>,
    #[serde(
        rename = "paramBindings",
        default,
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub param_bindings: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<String, Vec<ScreenNode>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Value>,
}

pub fn decode_screen_json(bytes: &[u8]) -> Result<Screen, ScreenError> {
    if bytes.len() > MAX_SCHEMA_BYTES {
        return Err(ScreenError::new("Schema exceeds 1 MiB limit."));
    }
    reject_ambiguous_json(bytes).map_err(|e| ScreenError::new(e.message))?;
    let screen: Screen = serde_json::from_slice(bytes)
        .map_err(|e| ScreenError::new(format!("Invalid screen JSON: {e}")))?;
    validate_screen(&screen)?;
    Ok(screen)
}

pub fn validate_screen(screen: &Screen) -> Result<(), ScreenError> {
    if screen.version != SCHEMA_VERSION {
        return Err(ScreenError::new(format!(
            "Unsupported schema version '{}': expected '{}'.",
            screen.version, SCHEMA_VERSION
        )));
    }
    if !is_valid_node_id(&screen.id) {
        return Err(ScreenError::new("Invalid screen ID."));
    }
    let mut ids = BTreeSet::new();
    let mut count = 0usize;

    fn check_value_strings(value: &Value) -> Result<(), ScreenError> {
        match value {
            Value::String(s) if s.len() > HARD_MAX_STRING_BYTES => {
                Err(ScreenError::new("String property exceeds 262,144 bytes."))
            }
            Value::Array(items) => {
                for item in items {
                    check_value_strings(item)?;
                }
                Ok(())
            }
            Value::Object(map) => {
                for (k, v) in map {
                    if k.len() > MAX_STRING_BYTES {
                        return Err(ScreenError::new("Object key exceeds 16,384 bytes."));
                    }
                    check_value_strings(v)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn visit(
        node: &ScreenNode,
        depth: usize,
        ids: &mut BTreeSet<String>,
        count: &mut usize,
    ) -> Result<(), ScreenError> {
        *count += 1;
        if depth > MAX_DEPTH || *count > MAX_NODES {
            return Err(ScreenError::new(
                "Screen exceeds maximum node count or depth.",
            ));
        }
        if !is_valid_node_id(&node.id) || node.id.starts_with("sdui-internal-") {
            return Err(ScreenError::new(format!("Invalid node ID '{}'.", node.id)));
        }
        if !ids.insert(node.id.clone()) {
            return Err(ScreenError::new(format!(
                "Duplicate node ID '{}'.",
                node.id
            )));
        }
        if node.use_template.is_none() && node.node_type.is_empty() {
            return Err(ScreenError::new(format!(
                "Node '{}' must declare either 'type' or 'use'.",
                node.id
            )));
        }
        for (k, v) in &node.props {
            if k.len() > MAX_STRING_BYTES {
                return Err(ScreenError::new("Property key exceeds 16,384 bytes."));
            }
            check_value_strings(v)?;
        }
        for child in &node.children {
            visit(child, depth + 1, ids, count)?;
        }
        for slot_children in node.slots.values() {
            for child in slot_children {
                visit(child, depth + 1, ids, count)?;
            }
        }
        Ok(())
    }

    let digest = format!("{:x}", Sha256::digest(screen.id.as_bytes()));
    let synthetic = screen.root.id == format!("sdui-root-{}", &digest[..16])
        && screen.root.node_type == "basic/stack"
        && screen.root.props.is_empty()
        && screen.root.bindings.is_empty()
        && screen.root.slots.is_empty()
        && screen.root.event.is_none()
        && screen.root.events.is_empty()
        && screen.root.use_template.is_none()
        && screen.root.params.is_empty()
        && screen.root.param_bindings.is_empty()
        && screen.root.when.is_none()
        && screen.root.repeat.is_none();
    if synthetic {
        ids.insert(screen.root.id.clone());
        for child in &screen.root.children {
            visit(child, 1, &mut ids, &mut count)?;
        }
    } else {
        visit(&screen.root, 1, &mut ids, &mut count)?;
    }
    Ok(())
}

/// Top-level Perses-compatible dashboard document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DashboardSpec {
    pub kind: String,
    pub metadata: DashboardMetadata,
    pub spec: DashboardBody,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DashboardMetadata {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DashboardBody {
    pub display: DashboardDisplay,
    #[serde(default)]
    pub variables: Vec<VariableSpec>,
    pub panels: BTreeMap<String, PanelSpec>,
    pub layouts: Vec<LayoutSpec>,
    pub duration: String,
    #[serde(
        rename = "refreshInterval",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub refresh_interval: Option<String>,
    #[serde(default = "default_timezone")]
    pub timezone: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DashboardDisplay {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VariableSpec {
    pub kind: String,
    pub spec: VariableBody,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VariableBody {
    pub name: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PanelSpec {
    pub kind: String,
    pub spec: PanelBody,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PanelBody {
    pub display: PanelDisplay,
    pub plugin: PluginSpec,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub queries: Vec<QuerySpec>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PanelDisplay {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PluginSpec {
    pub kind: String,
    #[serde(default)]
    pub spec: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QuerySpec {
    pub kind: String,
    pub spec: QueryBody,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueryBody {
    pub datasource: String,
    pub metric: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variables: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayoutSpec {
    pub kind: String,
    pub spec: GridLayoutSpec,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GridLayoutSpec {
    pub columns: u32,
    pub items: Vec<GridItemSpec>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GridItemSpec {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub content: JsonRef,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonRef {
    #[serde(rename = "$ref")]
    pub reference: String,
}

/// A dashboard document that preserves provider-specific fields while typed fields are edited.
#[derive(Clone, Debug)]
pub struct PersesDocument {
    pub dashboard: DashboardSpec,
    original: Value,
    baseline: Value,
}

impl PersesDocument {
    pub fn from_perses_json(raw: &str) -> Result<Self, ScreenError> {
        if raw.len() > MAX_SCHEMA_BYTES {
            return Err(ScreenError::new("Dashboard exceeds schema byte limit."));
        }
        reject_ambiguous_json(raw.as_bytes()).map_err(|error| ScreenError::new(error.message))?;
        let original: Value =
            serde_json::from_str(raw).map_err(|error| ScreenError::new(error.to_string()))?;
        let dashboard: DashboardSpec = serde_json::from_value(original.clone())
            .map_err(|error| ScreenError::new(error.to_string()))?;
        dashboard.validate_perses()?;
        let baseline = serde_json::to_value(&dashboard)
            .map_err(|error| ScreenError::new(error.to_string()))?;
        Ok(Self {
            dashboard,
            original,
            baseline,
        })
    }

    pub fn to_perses_json(&self) -> Result<String, ScreenError> {
        self.dashboard.validate_perses()?;
        let updated = serde_json::to_value(&self.dashboard)
            .map_err(|error| ScreenError::new(error.to_string()))?;
        let merged = merge_document(&self.original, &self.baseline, &updated);
        serde_json::to_string_pretty(&merged).map_err(|error| ScreenError::new(error.to_string()))
    }
}

fn has_unknown_fields(raw: &Value, typed: &Value) -> bool {
    match (raw, typed) {
        (Value::Object(raw), Value::Object(typed)) => raw.iter().any(|(key, value)| {
            typed
                .get(key)
                .is_none_or(|known| has_unknown_fields(value, known))
        }),
        (Value::Array(raw), Value::Array(typed)) => raw
            .iter()
            .zip(typed)
            .any(|(raw, known)| has_unknown_fields(raw, known)),
        _ => false,
    }
}

fn document_item_key(value: &Value) -> Option<&str> {
    value
        .pointer("/content/$ref")
        .or_else(|| value.pointer("/spec/name"))
        .or_else(|| value.get("id"))
        .and_then(Value::as_str)
}

fn merge_document(original: &Value, before: &Value, after: &Value) -> Value {
    if before == after {
        return original.clone();
    }
    match (original, before, after) {
        (Value::Object(original), Value::Object(before), Value::Object(after)) => {
            let mut result = original.clone();
            for key in before.keys() {
                if !after.contains_key(key) {
                    result.remove(key);
                }
            }
            for (key, value) in after {
                let updated = match (original.get(key), before.get(key)) {
                    (Some(original), Some(before)) => merge_document(original, before, value),
                    _ => value.clone(),
                };
                result.insert(key.clone(), updated);
            }
            Value::Object(result)
        }
        (Value::Array(original), Value::Array(before), Value::Array(after)) => Value::Array(
            after
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let previous = document_item_key(item)
                        .and_then(|key| {
                            before
                                .iter()
                                .position(|old| document_item_key(old) == Some(key))
                        })
                        .or_else(|| document_item_key(item).is_none().then_some(index));
                    match previous.and_then(|index| original.get(index).zip(before.get(index))) {
                        Some((original, before)) => merge_document(original, before, item),
                        None => item.clone(),
                    }
                })
                .collect(),
        ),
        _ => after.clone(),
    }
}

fn default_timezone() -> String {
    "UTC".into()
}

impl DashboardSpec {
    pub fn grid_columns(&self) -> u32 {
        self.spec
            .layouts
            .first()
            .map_or(12, |layout| layout.spec.columns.max(1))
    }

    pub fn tiles(&self, compact: bool) -> Vec<Tile> {
        let Some(layout) = self.spec.layouts.first() else {
            return Vec::new();
        };
        layout
            .spec
            .items
            .iter()
            .filter_map(|item| {
                let encoded_key = item.content.reference.strip_prefix("#/spec/panels/")?;
                let key = json_pointer_token_decode(encoded_key).ok()?;
                let height = if compact && key == "filters" {
                    item.height.min(3)
                } else {
                    item.height
                };
                Some(Tile::new(key, (item.x, item.y), (item.width, height)))
            })
            .collect()
    }

    pub fn apply_tiles(&mut self, tiles: &[Tile]) {
        let Some(layout) = self.spec.layouts.first_mut() else {
            return;
        };
        layout.spec.items = tiles
            .iter()
            .filter(|tile| self.spec.panels.contains_key(tile.key.as_ref()))
            .map(|tile| GridItemSpec {
                x: tile.x,
                y: tile.y,
                width: tile.w,
                height: tile.h,
                content: JsonRef {
                    reference: format!("#/spec/panels/{}", json_pointer_token_encode(&tile.key)),
                },
            })
            .collect();
    }

    pub fn set_variable(&mut self, name: &str, value: Option<String>) {
        if let Some(var) = self.spec.variables.iter_mut().find(|v| v.spec.name == name) {
            var.spec.value = value;
        }
    }

    pub fn variable(&self, name: &str) -> Option<&str> {
        self.spec
            .variables
            .iter()
            .find(|v| v.spec.name == name)
            .and_then(|v| v.spec.value.as_deref())
    }

    pub fn variable_map(&self) -> BTreeMap<String, Option<String>> {
        self.spec
            .variables
            .iter()
            .map(|v| (v.spec.name.clone(), v.spec.value.clone()))
            .collect()
    }

    pub fn to_perses_json(&self) -> Result<String, ScreenError> {
        serde_json::to_string_pretty(self).map_err(|e| ScreenError::new(e.to_string()))
    }

    pub fn from_perses_json(raw: &str) -> Result<Self, ScreenError> {
        let document = PersesDocument::from_perses_json(raw)?;
        let typed = serde_json::to_value(&document.dashboard)
            .map_err(|e| ScreenError::new(e.to_string()))?;
        if has_unknown_fields(&document.original, &typed) {
            return Err(ScreenError::new(
                "Dashboard contains extension fields. Use PersesDocument to preserve them.",
            ));
        }
        Ok(document.dashboard)
    }

    fn validate_perses(&self) -> Result<(), ScreenError> {
        let spec = self;
        if spec.kind != "Dashboard" {
            return Err(ScreenError::new("Invalid Perses kind: expected Dashboard."));
        }
        for layout in &spec.spec.layouts {
            if layout.kind != "Grid" {
                return Err(ScreenError::new(format!(
                    "Unsupported layout kind: expected Grid, got {}.",
                    layout.kind
                )));
            }
            for item in &layout.spec.items {
                let Some(encoded_key) = item.content.reference.strip_prefix("#/spec/panels/")
                else {
                    return Err(ScreenError::new(format!(
                        "Invalid panel ref: {}",
                        item.content.reference
                    )));
                };
                let key = json_pointer_token_decode(encoded_key)?;
                if !spec.spec.panels.contains_key(&key) {
                    return Err(ScreenError::new(format!("Missing panel for ref: {key}")));
                }
                if item.width == 0 || item.height == 0 {
                    return Err(ScreenError::new(format!(
                        "Grid item for panel '{key}' must have non-zero width and height."
                    )));
                }
            }
        }
        Ok(())
    }

    pub fn to_elysdui_screen(&self, loader: impl Into<String>) -> Screen {
        let tiles = self.tiles(false);
        let children: Vec<ScreenNode> = tiles
            .iter()
            .filter_map(|tile| {
                let panel = self.spec.panels.get(tile.key.as_ref())?;
                let node_type = resolve_elysdui_type(&panel.spec.plugin);
                let mut props = BTreeMap::new();
                props.insert("title".into(), json!(panel.spec.display.name));
                if let Some(desc) = &panel.spec.display.description {
                    props.insert("description".into(), json!(desc));
                }
                props.insert("x".into(), json!(tile.x));
                props.insert("y".into(), json!(tile.y));
                props.insert("w".into(), json!(tile.w));
                props.insert("h".into(), json!(tile.h));
                if !panel.spec.plugin.spec.is_null() {
                    props.insert("pluginSpec".into(), panel.spec.plugin.spec.clone());
                }
                let candidate_id = format!("widget-{}", tile.key);
                let id = if is_valid_node_id(&candidate_id) {
                    candidate_id
                } else {
                    props.insert("tileKey".into(), json!(tile.key.as_ref()));
                    format!("widget-{:x}", Sha256::digest(tile.key.as_bytes()))
                };
                Some(ScreenNode {
                    id,
                    node_type,
                    props,
                    bindings: BTreeMap::from([("variables".into(), "variables".into())]),
                    children: Vec::new(),
                    event: None,
                    events: Vec::new(),
                    use_template: None,
                    params: BTreeMap::new(),
                    param_bindings: BTreeMap::new(),
                    slots: BTreeMap::new(),
                    when: None,
                    repeat: None,
                })
            })
            .collect();

        let mut root_props = BTreeMap::new();
        root_props.insert("columns".into(), json!(self.grid_columns()));
        root_props.insert("duration".into(), json!(self.spec.duration));
        if let Some(interval) = &self.spec.refresh_interval {
            root_props.insert("refreshInterval".into(), json!(interval));
        }
        root_props.insert("timezone".into(), json!(self.spec.timezone));

        Screen {
            version: SCHEMA_VERSION.into(),
            id: self.metadata.name.clone(),
            loader: Some(loader.into()),
            templates: BTreeMap::new(),
            root: ScreenNode {
                id: "dashboard-grid".into(),
                node_type: "dashboard/DashboardGrid".into(),
                props: root_props,
                bindings: BTreeMap::new(),
                children,
                event: None,
                events: Vec::new(),
                use_template: None,
                params: BTreeMap::new(),
                param_bindings: BTreeMap::new(),
                slots: BTreeMap::new(),
                when: None,
                repeat: None,
            },
        }
    }
}

fn json_pointer_token_encode(token: &str) -> String {
    token.replace('~', "~0").replace('/', "~1")
}

fn json_pointer_token_decode(token: &str) -> Result<String, ScreenError> {
    let mut decoded = String::with_capacity(token.len());
    let mut chars = token.chars();
    while let Some(ch) = chars.next() {
        if ch != '~' {
            decoded.push(ch);
            continue;
        }
        match chars.next() {
            Some('0') => decoded.push('~'),
            Some('1') => decoded.push('/'),
            _ => {
                return Err(ScreenError::new(format!(
                    "Invalid JSON Pointer escape in panel ref: {token}"
                )));
            }
        }
    }
    Ok(decoded)
}

fn resolve_elysdui_type(plugin: &PluginSpec) -> String {
    if let Some(explicit) = plugin.spec.get("elysduiType").and_then(Value::as_str) {
        return explicit.to_owned();
    }
    match plugin.kind.as_str() {
        "StatChart" => "data/StatSummary".into(),
        "FilterList" => "dashboard/FilterSidebar".into(),
        "TimeSeriesChart" => "charts/TimeSeriesChart".into(),
        other => other.to_owned(),
    }
}

/// Context passed to each widget plugin when rendering a dashboard card.
pub struct WidgetContext<'a> {
    pub screen_id: &'a str,
    pub variables: &'a BTreeMap<String, Option<String>>,
    pub tile_size: (u32, u32),
}

pub trait WidgetPlugin {
    fn widget_type(&self) -> &str;
    fn render_card(
        &self,
        node: &ScreenNode,
        ctx: &WidgetContext<'_>,
        window: &mut Window,
        cx: &mut App,
    ) -> DashboardCard;
}

#[derive(Default)]
pub struct WidgetRegistry {
    plugins: BTreeMap<String, Rc<dyn WidgetPlugin>>,
}

impl WidgetRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_defaults() -> Self {
        let mut reg = Self::new();
        reg.register(DefaultStatSummaryWidget);
        reg.register(DefaultFilterSidebarWidget);
        reg.register(DefaultTimeSeriesWidget::default());
        reg
    }

    pub fn register(&mut self, plugin: impl WidgetPlugin + 'static) {
        self.plugins
            .insert(plugin.widget_type().to_owned(), Rc::new(plugin));
    }

    pub fn get(&self, widget_type: &str) -> Option<&dyn WidgetPlugin> {
        self.plugins.get(widget_type).map(|p| p.as_ref())
    }

    pub fn supported_types(&self) -> Vec<&str> {
        self.plugins.keys().map(String::as_str).collect()
    }

    pub fn render_node(
        &self,
        node: &ScreenNode,
        ctx: &WidgetContext<'_>,
        window: &mut Window,
        cx: &mut App,
    ) -> DashboardCard {
        if let Some(plugin) = self.plugins.get(&node.node_type) {
            return plugin.render_card(node, ctx, window, cx);
        }
        let title = node_title(node);
        DashboardCard::new(title).body(
            Alert::new(
                SharedString::from(format!("{}-unsupported", node.id)),
                Severity::Warning,
                "Unsupported widget",
            )
            .body(format!(
                "Widget type '{}' is not registered.",
                node.node_type
            )),
        )
    }
}

fn node_title(node: &ScreenNode) -> String {
    node.props
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or(&node.id)
        .to_owned()
}

fn node_description(node: &ScreenNode) -> Option<String> {
    node.props
        .get("description")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
}

fn widget_property<'a>(node: &'a ScreenNode, name: &str) -> Option<&'a Value> {
    node.props
        .get("pluginSpec")
        .and_then(Value::as_object)
        .and_then(|spec| spec.get(name))
        .or_else(|| node.props.get(name))
}

struct DefaultStatSummaryWidget;

impl WidgetPlugin for DefaultStatSummaryWidget {
    fn widget_type(&self) -> &str {
        "data/StatSummary"
    }

    fn render_card(
        &self,
        node: &ScreenNode,
        _ctx: &WidgetContext<'_>,
        _window: &mut Window,
        _cx: &mut App,
    ) -> DashboardCard {
        let mut card = DashboardCard::new(node_title(node));
        if let Some(desc) = node_description(node) {
            card = card.subtitle(desc);
        }
        let metrics = widget_property(node, "metrics")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut row = div().size_full().flex().flex_wrap().items_center().gap_4();
        if metrics.is_empty() {
            row = row.child(Caption::new("No metrics bound"));
        } else {
            for (idx, metric) in metrics.iter().enumerate() {
                let label = metric
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("Metric")
                    .to_owned();
                let value = metric.get("value").and_then(Value::as_f64).unwrap_or(0.0);
                let decimals = metric.get("decimals").and_then(Value::as_u64).unwrap_or(0) as usize;
                row = row.child(
                    div().min_w(px(110.)).flex_1().child(
                        Statistic::new(
                            SharedString::from(format!("{}-m-{idx}", node.id)),
                            label,
                            value,
                        )
                        .decimals(decimals),
                    ),
                );
            }
        }
        card.body(row)
    }
}

struct DefaultFilterSidebarWidget;

impl WidgetPlugin for DefaultFilterSidebarWidget {
    fn widget_type(&self) -> &str {
        "dashboard/FilterSidebar"
    }

    fn render_card(
        &self,
        node: &ScreenNode,
        _ctx: &WidgetContext<'_>,
        _window: &mut Window,
        _cx: &mut App,
    ) -> DashboardCard {
        let mut card = DashboardCard::new(node_title(node));
        if let Some(desc) = node_description(node) {
            card = card.subtitle(desc);
        }
        let items = widget_property(node, "items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut list = v_stack().gap_1();
        if items.is_empty() {
            list = list.child(Caption::new("No filters configured"));
        } else {
            for item in &items {
                let label = item
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("Filter")
                    .to_owned();
                let active = item.get("active").and_then(Value::as_bool).unwrap_or(false);
                list = list.child(
                    h_stack()
                        .justify_between()
                        .items_center()
                        .py_1()
                        .child(Label::new(label))
                        .when(active, |row| {
                            row.child(Badge::new("Active").tone(Tone::Info))
                        }),
                );
            }
        }
        card.body(
            div().size_full().child(
                ScrollArea::new(SharedString::from(format!("{}-scroll", node.id)))
                    .size_full()
                    .child(list),
            ),
        )
    }
}

#[derive(Default)]
struct DefaultTimeSeriesWidget;

struct LivePlotState {
    view: gpui::Entity<PlotView>,
    series: Option<Value>,
}

impl WidgetPlugin for DefaultTimeSeriesWidget {
    fn widget_type(&self) -> &str {
        "charts/TimeSeriesChart"
    }

    fn render_card(
        &self,
        node: &ScreenNode,
        ctx: &WidgetContext<'_>,
        window: &mut Window,
        cx: &mut App,
    ) -> DashboardCard {
        let mut card = DashboardCard::new(node_title(node));
        if let Some(desc) = node_description(node) {
            card = card.subtitle(desc);
        }
        card.body(div().size_full().child(self.view(node, ctx, window, cx)))
    }
}

impl DefaultTimeSeriesWidget {
    fn view(
        &self,
        node: &ScreenNode,
        ctx: &WidgetContext<'_>,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Entity<PlotView> {
        let widget_key = ElementId::from((
            ElementId::from(ctx.screen_id.to_owned()),
            SharedString::from(node.id.clone()),
        ));
        let state = window.use_keyed_state((widget_key, "live-plot"), cx, |_, cx| {
            let mut plot = Plot::builder().theme(PlotTheme::light()).build();
            for series in time_series(node) {
                plot.add_series(&series);
            }
            LivePlotState {
                view: cx.new(|_| PlotView::with_config(plot, PlotViewConfig::default())),
                series: widget_property(node, "series").cloned(),
            }
        });
        if state.read(cx).series.as_ref() != widget_property(node, "series") {
            let series = time_series(node);
            let series_value = widget_property(node, "series").cloned();
            state.update(cx, |state, cx| {
                state.view.update(cx, |view, cx| {
                    view.plot_handle().write(|plot| {
                        plot.series_mut().clear();
                        for series in &series {
                            plot.add_series(series);
                        }
                    });
                    cx.notify();
                });
                state.series = series_value;
            });
        }
        state.read(cx).view.clone()
    }
}

fn time_series(node: &ScreenNode) -> Vec<Series> {
    let mut result = Vec::new();
    if let Some(series_list) = widget_property(node, "series").and_then(Value::as_array) {
        for (idx, series) in series_list.iter().enumerate() {
            let name = series
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("series");
            let points: Vec<PlotPoint> = series
                .get("points")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|pt| {
                    let x = pt.get("x").and_then(Value::as_f64)?;
                    let y = pt.get("y").and_then(Value::as_f64)?;
                    (x.is_finite() && y.is_finite()).then_some(PlotPoint::new(x, y))
                })
                .collect();
            if !points.is_empty() {
                let color = Rgba {
                    r: if idx % 2 == 0 { 0.05 } else { 0.90 },
                    g: 0.44,
                    b: if idx % 2 == 0 { 0.78 } else { 0.12 },
                    a: 0.9,
                };
                result.push(Series::from_iter_points(
                    name,
                    points,
                    SeriesKind::Line(LineStyle { color, width: 1.5 }),
                ));
            }
        }
    }
    result
}

pub struct DashboardRenderer;

impl DashboardRenderer {
    pub fn tile_key(node: &ScreenNode) -> &str {
        node.props
            .get("tileKey")
            .and_then(Value::as_str)
            .unwrap_or_else(|| node.id.strip_prefix("widget-").unwrap_or(&node.id))
    }

    pub fn validate_grid(screen: &Screen, tiles: &[Tile]) -> Result<(), ScreenError> {
        validate_screen(screen)?;
        if screen.root.node_type != "dashboard/DashboardGrid" {
            return Err(ScreenError::new(format!(
                "Expected 'dashboard/DashboardGrid', got '{}'.",
                screen.root.node_type
            )));
        }

        let mut tile_keys = BTreeSet::new();
        for tile in tiles {
            let key = tile.key.to_string();
            if tile.w == 0 || tile.h == 0 {
                return Err(ScreenError::new(format!(
                    "Dashboard tile '{key}' must have non-zero width and height."
                )));
            }
            if !tile_keys.insert(key.clone()) {
                return Err(ScreenError::new(format!(
                    "Duplicate dashboard tile key '{key}'."
                )));
            }
        }

        let mut child_keys = BTreeSet::new();
        for child in &screen.root.children {
            let key = Self::tile_key(child).to_owned();
            if !child_keys.insert(key.clone()) {
                return Err(ScreenError::new(format!(
                    "Duplicate dashboard child key '{key}'."
                )));
            }
        }
        if let Some(key) = child_keys.difference(&tile_keys).next() {
            return Err(ScreenError::new(format!(
                "Missing dashboard tile for child '{key}'."
            )));
        }
        if let Some(key) = tile_keys.difference(&child_keys).next() {
            return Err(ScreenError::new(format!(
                "Missing dashboard child for tile '{key}'."
            )));
        }
        Ok(())
    }

    pub fn render_grid(
        id: impl Into<ElementId>,
        screen: &Screen,
        tiles: Vec<Tile>,
        registry: &WidgetRegistry,
        variables: &BTreeMap<String, Option<String>>,
        on_change: impl Fn(Vec<Tile>, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let id = id.into();
        if let Err(err) = Self::validate_grid(screen, &tiles) {
            return Alert::new(
                (id, "invalid"),
                Severity::Danger,
                "Invalid dashboard screen",
            )
            .body(err.message)
            .into_any_element();
        }
        let columns = screen
            .root
            .props
            .get("columns")
            .and_then(Value::as_u64)
            .map(|c| c.clamp(1, 24) as u32)
            .unwrap_or(12);

        let tile_sizes: BTreeMap<String, (u32, u32)> = tiles
            .iter()
            .map(|t| (t.key.to_string(), (t.w, t.h)))
            .collect();

        let mut grid = DashboardGrid::new(id, columns, tiles, on_change);
        for child in &screen.root.children {
            let key = Self::tile_key(child);
            let tile_size = tile_sizes.get(key).copied().unwrap_or((1, 1));
            let ctx = WidgetContext {
                screen_id: &screen.id,
                variables,
                tile_size,
            };
            let card = registry.render_node(child, &ctx, window, cx);
            grid = grid.card(key.to_owned(), card);
        }
        grid.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{px, Context, Render, TestAppContext};
    use gpui_liveplot::{Range, View, Viewport};

    fn time_series_node(points: Value) -> ScreenNode {
        ScreenNode {
            id: "widget-cpu".into(),
            node_type: "charts/TimeSeriesChart".into(),
            props: BTreeMap::from([(
                "series".into(),
                json!([{ "name": "CPU", "points": points }]),
            )]),
            bindings: BTreeMap::new(),
            children: Vec::new(),
            event: None,
            events: Vec::new(),
            use_template: None,
            params: BTreeMap::new(),
            param_bindings: BTreeMap::new(),
            slots: BTreeMap::new(),
            when: None,
            repeat: None,
        }
    }

    struct TimeSeriesHost {
        widget: DefaultTimeSeriesWidget,
        node: ScreenNode,
        view: Option<gpui::Entity<PlotView>>,
        other_view: Option<gpui::Entity<PlotView>>,
    }

    impl Render for TimeSeriesHost {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let variables = BTreeMap::new();
            let context = WidgetContext {
                screen_id: "ops",
                variables: &variables,
                tile_size: (1, 1),
            };
            let other_context = WidgetContext {
                screen_id: "analytics",
                variables: &variables,
                tile_size: (1, 1),
            };
            let view = self.widget.view(&self.node, &context, window, cx);
            let other_view = self.widget.view(&self.node, &other_context, window, cx);
            self.view = Some(view.clone());
            self.other_view = Some(other_view);
            div().size_full().child(view)
        }
    }

    #[gpui::test]
    fn time_series_views_keep_user_state_update_data_and_isolate_identities(
        cx: &mut TestAppContext,
    ) {
        let initial = time_series_node(json!([
            { "x": 0.0, "y": 1.0 },
            { "x": 1.0, "y": 2.0 }
        ]));
        let updated = time_series_node(json!([
            { "x": 10.0, "y": 30.0 },
            { "x": 12.0, "y": 50.0 }
        ]));
        let (host, vcx) = cx.add_window_view(|_, _| TimeSeriesHost {
            widget: DefaultTimeSeriesWidget,
            node: initial,
            view: None,
            other_view: None,
        });
        vcx.simulate_resize(gpui::size(px(640.), px(480.)));
        vcx.run_until_parked();
        let first = vcx.read_entity(&host, |host, _| host.view.clone().unwrap());
        let other_screen = vcx.read_entity(&host, |host, _| host.other_view.clone().unwrap());
        assert_ne!(first.entity_id(), other_screen.entity_id());

        vcx.update(|_, cx| {
            first.update(cx, |view, _| {
                view.plot_handle().write(|plot| {
                    plot.set_manual_view(Viewport::new(
                        Range::new(-1.0, 3.0),
                        Range::new(0.0, 4.0),
                    ));
                });
            });
            host.update(cx, |host, cx| cx.notify());
        });
        vcx.run_until_parked();
        let unchanged = vcx.read_entity(&host, |host, _| host.view.clone().unwrap());
        assert_eq!(first.entity_id(), unchanged.entity_id());

        vcx.update(|_, cx| {
            host.update(cx, |host, cx| {
                host.node = updated;
                cx.notify();
            });
        });
        vcx.run_until_parked();
        let rerendered = vcx.read_entity(&host, |host, _| host.view.clone().unwrap());
        assert_eq!(first.entity_id(), rerendered.entity_id());
        vcx.read_entity(&rerendered, |view, _| {
            view.plot_handle().read(|plot| {
                assert_eq!(plot.view(), View::Manual);
                assert_eq!(
                    plot.viewport(),
                    Some(Viewport::new(Range::new(-1.0, 3.0), Range::new(0.0, 4.0),))
                );
                assert_eq!(
                    plot.data_bounds(),
                    Some(Viewport::new(
                        Range::new(10.0, 12.0),
                        Range::new(30.0, 50.0),
                    ))
                );
            });
        });
    }
}
