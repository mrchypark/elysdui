//! Full elysdui catalogue contract validator and interactive GPUI renderer across
//! all 44 chapters (1,313 qualified names / 624 primaries) and 48 basic templates.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    io::Read,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use ely_gpui_component::{
    buttons::{
        ActionBar, BulkActionBar, Button, ButtonGroup, ButtonVariant, ConfirmButton, ConfirmMode,
        CopyButton, FloatingActionButton, SegmentedControl, ToggleButton, ToggleGroup, ToggleItem,
    },
    charts::BurndownChart,
    dashboard::{AlertList, AlertState, EventStream, MonitorAlert, StreamEvent},
    data_display::{
        Avatar, AvatarGroup, Badge, BeforeAfter, Carousel, Comparison, DescriptionList, Gauge,
        KpiCard, Meter, Presence, PropertyGrid, PropertyGroup, QrCode, Sparkline, Stars, Statistic,
        Tag, Timeline, TimelineItem, Tone, UsageBar,
    },
    feedback::{Alert, Banner, Callout, ConfirmationCard, EmptyState, SaveState, SavingIndicator},
    forms::{
        Calendar, Checkbox, Choice, ChoiceChips, CodeInput, ColorPicker, ColorSwatch, Combobox,
        DatePicker, DropZone, Form, FormField, FormLabel, HotkeyInput, InlineForm, Input,
        InputEvent, JsonInput, KeyValueInput, ListBox, MultiSelect, NumberInput, PasswordInput,
        PathInput, PinInput, Radio, RadioGroup, RangeSlider, Rating, SearchInput, Select,
        SignaturePad, Slider, Stepper, Stroke, Switch, TagInput, TextInput,
    },
    layout::{
        Accordion, AccordionItem, AppShell, Card, CardHeader, MasterDetail, Sheet, Sidebar,
        SimpleGrid, SplitPane, h_stack, v_stack,
    },
    lists::{Tree, TreeNode, TreeSelect},
    misc::{Calculator, Clock, Poll, Stopwatch},
    motion::{ProgressBar, ProgressRing, SkeletonText, Spinner},
    navigation::{BackForwardNavigation, Breadcrumb, Crumb, Pagination, Steps, Wizard},
    primitives::{Divider, IconName, Place, Severity},
    project::{KanbanBoard, KanbanCard, KanbanColumn, Priority, PriorityIndicator},
    shell::{StatusBar, StatusBarItem, TabBar, TitleBar, WindowTab},
    tables::{Cell, Column, DataTable, FilterRule, Row, TableToolbar, Test as TableTest},
    terminal::AnsiText,
    theme::{ActiveTheme, AvatarSize, ControlSize, TextSize},
    typography::{
        AnimatedNumber, Blockquote, Caption, Code, Emoji, Heading, Highlight, Kbd, KbdCombo, Label,
        Latex, Link, Overline, Paragraph, SelectableText, Subtitle, Title,
    },
};
use flate2::read::GzDecoder;
use gpui::Focusable;
use gpui::{
    AnyElement, App, Axis, ClipboardItem, Context, Entity, Hsla, Image, ImageFormat, ImageSource,
    IntoElement, Keystroke, ParentElement, Render, Rgba, SharedString, StatefulInteractiveElement,
    Styled, Subscription, WeakEntity, Window, div, img, prelude::*, px, rems,
};
use image::{ColorType, ImageEncoder, codecs::png::PngEncoder};
use jiff::{Timestamp, ToSpan, civil::Date};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    dashboard::{Screen, ScreenNode, decode_screen_json, validate_screen},
    runtime::{self, ActionRequest},
};

const CATALOGUE_MANIFEST_GZ: &[u8] =
    include_bytes!("../../../adapters/gohtmx/catalogue_manifest.json.gz");

static NEXT_RENDER_SURFACE_OWNER: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogueError {
    pub message: String,
}

impl CatalogueError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CatalogueError {}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogueProperty {
    #[serde(rename = "type", default)]
    pub value_type: Option<String>,
    #[serde(default)]
    pub required: bool,
    #[serde(default, rename = "default")]
    pub default_value: Option<Value>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default, rename = "enum")]
    pub enum_values: Vec<String>,
    #[serde(default)]
    pub items: Option<Box<CatalogueProperty>>,
    #[serde(default)]
    pub properties: BTreeMap<String, CatalogueProperty>,
    #[serde(default)]
    pub additional_properties: Option<Box<CatalogueProperty>>,
    #[serde(default)]
    pub one_of: Vec<CatalogueProperty>,
    #[serde(default)]
    pub nullable: bool,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub max_length: Option<usize>,
    #[serde(default)]
    pub max_items: Option<usize>,
    #[serde(default)]
    pub max_properties: Option<usize>,
    #[serde(default)]
    pub target: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogueExclusion {
    pub path: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogueContract {
    pub name: String,
    #[serde(default)]
    pub container: Option<String>,
    #[serde(default)]
    pub slots: BTreeMap<String, Value>,
    #[serde(default)]
    pub chapter: Option<String>,
    #[serde(default)]
    pub component: Option<String>,
    #[serde(default)]
    pub primary: Option<String>,
    #[serde(default)]
    pub family: Option<String>,
    #[serde(default)]
    pub template: Option<String>,
    #[serde(default)]
    pub events: Vec<String>,
    #[serde(default)]
    pub contains_form: Option<bool>,
    #[serde(default)]
    pub assets: Vec<String>,
    #[serde(default, rename = "sandboxHTML")]
    pub sandbox_html: Option<bool>,
    #[serde(default)]
    pub properties: BTreeMap<String, CatalogueProperty>,
    #[serde(default)]
    pub excluded: Vec<CatalogueExclusion>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CatalogueDocument {
    version: String,
    primaries: usize,
    qualified_names: usize,
    chapters: usize,
    basic_templates: usize,
    contracts: Vec<CatalogueContract>,
}

#[derive(Clone)]
pub struct CatalogueRegistry {
    pub version: String,
    pub primaries: usize,
    pub qualified_names: usize,
    pub chapters: usize,
    pub basic_templates: usize,
    contracts: BTreeMap<String, CatalogueContract>,
}

impl CatalogueRegistry {
    pub fn global() -> &'static Self {
        Self::global_arc().as_ref()
    }

    fn global_arc() -> &'static Arc<Self> {
        static REGISTRY: OnceLock<Arc<CatalogueRegistry>> = OnceLock::new();
        REGISTRY.get_or_init(|| {
            Arc::new(Self::load_embedded().expect("valid embedded catalogue manifest"))
        })
    }

    /// Adds a trusted host contract, including structural containers and named slots.
    pub fn register(&mut self, contract: CatalogueContract) -> Result<(), CatalogueError> {
        if contract.name.is_empty() || self.get(&contract.name).is_some() {
            return Err(CatalogueError::new(
                "Contract name is empty or already registered.",
            ));
        }
        self.contracts.insert(contract.name.clone(), contract);
        Ok(())
    }

    fn load_embedded() -> Result<Self, CatalogueError> {
        let mut decoder = GzDecoder::new(CATALOGUE_MANIFEST_GZ);
        let mut raw = Vec::new();
        decoder
            .read_to_end(&mut raw)
            .map_err(|e| CatalogueError::new(format!("Decompress catalogue manifest: {e}")))?;
        let doc: CatalogueDocument = serde_json::from_slice(&raw)
            .map_err(|e| CatalogueError::new(format!("Decode catalogue manifest: {e}")))?;
        let mut contracts = BTreeMap::new();
        for mut c in doc.contracts {
            if c.name == "calendar/CalendarWeekView" {
                c.properties.insert(
                    "overlayTimezone".into(),
                    CatalogueProperty {
                        value_type: Some("string".into()),
                        ..Default::default()
                    },
                );
            }
            if matches!(
                c.name.as_str(),
                "basic/stack"
                    | "basic/grid"
                    | "basic/card"
                    | "layout/Stack"
                    | "layout/HStack"
                    | "layout/VStack"
                    | "layout/SimpleGrid"
                    | "layout/Masonry"
                    | "dashboard/DashboardGrid"
                    | "layout/Card"
                    | "layout/Panel"
                    | "layout/Section"
                    | "layout/Fieldset"
                    | "layout/Frame"
                    | "layout/Well"
            ) {
                c.container = Some("stack".into());
            }
            contracts.insert(c.name.clone(), c);
        }
        Ok(Self {
            version: doc.version,
            primaries: doc.primaries,
            qualified_names: doc.qualified_names,
            chapters: doc.chapters,
            basic_templates: doc.basic_templates,
            contracts,
        })
    }

    pub fn len(&self) -> usize {
        self.contracts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.contracts.is_empty()
    }

    pub fn get(&self, name: &str) -> Option<&CatalogueContract> {
        self.contracts.get(name).or_else(|| {
            static CORE: OnceLock<BTreeMap<String, CatalogueContract>> = OnceLock::new();
            CORE.get_or_init(|| {
                let mut contracts: Vec<CatalogueContract> =
                    serde_json::from_str(include_str!("core_contracts.json"))
                        .expect("valid semantic core contracts");
                contracts.extend(
                    serde_json::from_str::<Vec<CatalogueContract>>(include_str!(
                        "native_contracts.json"
                    ))
                    .expect("valid native contracts"),
                );
                contracts.into_iter().map(|c| (c.name.clone(), c)).collect()
            })
            .get(name)
        })
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.contracts.keys().map(String::as_str)
    }

    pub fn validate_node(&self, node: &ScreenNode) -> Result<&CatalogueContract, CatalogueError> {
        let Some(contract) = self.get(&node.node_type) else {
            return Err(CatalogueError::new(format!(
                "Unsupported catalogue component '{}'.",
                node.node_type
            )));
        };
        validate_object_against_props(&node.node_type, &node.props, &contract.properties, None)?;
        native::validate(&node.node_type, &node.props)?;
        for child in &node.children {
            self.validate_node(child)?;
        }
        for slot_nodes in node.slots.values() {
            for child in slot_nodes {
                self.validate_node(child)?;
            }
        }
        Ok(contract)
    }

    pub fn validate_screen(&self, screen: &Screen) -> Result<(), CatalogueError> {
        validate_screen(screen).map_err(|e| CatalogueError::new(e.message))?;
        self.validate_node(&screen.root)?;
        runtime::validate_events(screen, self)?;
        Ok(())
    }

    fn validate_post_normalization(&self, screen: &Screen) -> Result<(), CatalogueError> {
        validate_screen(screen).map_err(|e| CatalogueError::new(e.message))?;
        runtime::validate_events(screen, self)?;
        Ok(())
    }
}

pub(crate) fn validate_object_against_props(
    path: &str,
    obj: &BTreeMap<String, Value>,
    declared: &BTreeMap<String, CatalogueProperty>,
    additional: Option<&CatalogueProperty>,
) -> Result<(), CatalogueError> {
    for (key, prop) in declared {
        if prop.required && !obj.contains_key(key) {
            return Err(CatalogueError::new(format!(
                "{path}: missing required property '{key}'."
            )));
        }
    }
    for (key, value) in obj {
        if let Some(prop) = declared.get(key) {
            validate_value(&format!("{path}.{key}"), value, prop)?;
        } else if let Some(extra) = additional {
            validate_value(&format!("{path}.{key}"), value, extra)?;
        } else {
            return Err(CatalogueError::new(format!(
                "{path}: unknown property '{key}'."
            )));
        }
    }
    Ok(())
}

pub(crate) fn validate_value(
    path: &str,
    value: &Value,
    prop: &CatalogueProperty,
) -> Result<(), CatalogueError> {
    crate::property::normalize(path, value, prop).map(|_| ())
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CatalogueEvent {
    pub node_id: String,
    pub component_type: String,
    pub event: String,
    pub value: Value,
}

/// Native file-selection request. The host supplies its platform picker.
#[derive(Clone, Debug)]
pub struct FilePickerRequest {
    pub accept: String,
    pub capture: Option<String>,
    pub multiple: bool,
}

/// Native color selection request. Cancellation must return `Ok(None)`.
#[derive(Clone, Copy, Debug)]
pub struct ColorPickerRequest {
    pub initial: Rgba,
}

pub type ColorPickerResult = Result<Option<Rgba>, String>;
type ColorPickerHost = dyn Fn(ColorPickerRequest, &mut App) -> gpui::Task<ColorPickerResult>;

mod color_sampling;
mod duration_input;
mod list_family;
pub(crate) mod render_surface;
mod render_surface_host;

pub use render_surface_host::{RenderSurfaceFrame, RenderSurfaceRequest, RenderSurfaceResult};

type RenderSurfaceHost = dyn Fn(RenderSurfaceRequest, &mut App) -> gpui::Task<RenderSurfaceResult>;

pub type FilePickerResult = Result<Option<Vec<std::path::PathBuf>>, String>;
type FilePicker = dyn Fn(FilePickerRequest, &mut App) -> gpui::Task<FilePickerResult>;

/// Interactive GPUI runtime host for all elysdui catalogue components.
pub struct CatalogueView {
    #[cfg(feature = "diagnostics")]
    layout_observer: Option<std::rc::Rc<dyn Fn(&str, gpui::Bounds<gpui::Pixels>) -> bool>>,
    file_picker: Option<std::rc::Rc<FilePicker>>,
    color_picker: Option<std::rc::Rc<ColorPickerHost>>,
    render_surface_host: Option<std::rc::Rc<RenderSurfaceHost>>,
    render_surface_owner: u64,
    next_render_surface_request_id: u64,
    render_surface_states: BTreeMap<String, render_surface_host::HostSurfaceState>,
    registry: Arc<CatalogueRegistry>,
    source_screen: Option<Screen>,
    data: Value,
    generation: u64,
    render_versions: BTreeMap<String, u64>,
    next_request_id: u64,
    pending_actions: BTreeMap<String, u64>,
    actions: Vec<ActionRequest>,
    on_action: Option<Box<dyn Fn(&ActionRequest, &mut Context<Self>)>>,
    screen: Option<Screen>,
    values: BTreeMap<String, Value>,
    list_selections: BTreeMap<String, Vec<SharedString>>,
    locked_keys: BTreeSet<String>,
    inputs: BTreeMap<String, Entity<TextInput>>,
    _input_subs: Vec<Subscription>,
    events: Vec<CatalogueEvent>,
    last_error: Option<String>,
    validation_error: Option<String>,
    #[cfg(feature = "diagnostics")]
    used_family_renderer: std::cell::Cell<bool>,
}

impl Default for CatalogueView {
    fn default() -> Self {
        Self::new()
    }
}

impl CatalogueView {
    pub fn new() -> Self {
        Self {
            #[cfg(feature = "diagnostics")]
            layout_observer: None,
            file_picker: None,
            color_picker: None,
            render_surface_host: None,
            render_surface_owner: NEXT_RENDER_SURFACE_OWNER.fetch_add(1, Ordering::Relaxed),
            next_render_surface_request_id: 0,
            render_surface_states: BTreeMap::new(),
            registry: Arc::clone(CatalogueRegistry::global_arc()),
            source_screen: None,
            data: json!({}),
            generation: 0,
            render_versions: BTreeMap::new(),
            next_request_id: 0,
            pending_actions: BTreeMap::new(),
            actions: Vec::new(),
            on_action: None,
            screen: None,
            values: BTreeMap::new(),
            list_selections: BTreeMap::new(),
            locked_keys: BTreeSet::new(),
            inputs: BTreeMap::new(),
            _input_subs: Vec::new(),
            events: Vec::new(),
            last_error: None,
            validation_error: None,
            #[cfg(feature = "diagnostics")]
            used_family_renderer: std::cell::Cell::new(false),
        }
    }

    /// Reports painted node bounds for native UI validation. Return true when bounds changed.
    #[cfg(feature = "diagnostics")]
    pub fn on_layout(
        mut self,
        observer: impl Fn(&str, gpui::Bounds<gpui::Pixels>) -> bool + 'static,
    ) -> Self {
        self.layout_observer = Some(std::rc::Rc::new(observer));
        self
    }

    /// Reports generic family rendering during the current screen generation.
    #[cfg(feature = "diagnostics")]
    pub fn used_family_renderer(&self) -> bool {
        self.used_family_renderer.get()
    }

    #[cfg(feature = "diagnostics")]
    pub fn focused_input(&self, window: &Window, cx: &App) -> Option<&str> {
        self.inputs.iter().find_map(|(id, input)| {
            input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
                .then_some(id.as_str())
        })
    }

    /// Reports focused text geometry, including native component inputs outside `self.inputs`.
    #[cfg(feature = "diagnostics")]
    pub fn focused_text_input_bounds(
        &self,
        window: &Window,
        cx: &App,
    ) -> Option<gpui::Bounds<gpui::Pixels>> {
        ely_gpui_component::forms::focused_text_input_bounds(window, cx)
    }

    /// Supply native file and media selection, including accept/capture limits.
    pub fn on_file_picker(
        mut self,
        picker: impl Fn(FilePickerRequest, &mut App) -> gpui::Task<FilePickerResult> + 'static,
    ) -> Self {
        self.file_picker = Some(std::rc::Rc::new(picker));
        self
    }

    /// Supply native screen-color selection for hosts that own platform presentation.
    pub fn on_color_picker(
        mut self,
        picker: impl Fn(ColorPickerRequest, &mut App) -> gpui::Task<ColorPickerResult> + 'static,
    ) -> Self {
        self.color_picker = Some(std::rc::Rc::new(picker));
        self
    }

    /// Supplies caller-owned frames for `rendering/RenderSurface` host mode.
    pub fn on_render_surface(
        mut self,
        host: impl Fn(RenderSurfaceRequest, &mut App) -> gpui::Task<RenderSurfaceResult> + 'static,
    ) -> Self {
        self.render_surface_host = Some(std::rc::Rc::new(host));
        self
    }

    /// Applies a caller-owned RGBA frame when its opaque request remains current.
    pub fn apply_render_surface_frame(
        &mut self,
        request: &RenderSurfaceRequest,
        frame: RenderSurfaceFrame,
        cx: &mut Context<Self>,
    ) -> Result<bool, CatalogueError> {
        render_surface_host::apply_frame(self, request, frame, cx)
    }

    /// Clears a host surface and schedules one fresh request at its next paint.
    pub fn retry_render_surface(&mut self, node_id: &str, cx: &mut Context<Self>) -> bool {
        render_surface_host::retry(self, node_id, cx)
    }

    pub fn registry(&self) -> &CatalogueRegistry {
        &self.registry
    }

    pub fn with_registry(registry: CatalogueRegistry) -> Self {
        Self {
            registry: Arc::new(registry),
            ..Self::new()
        }
    }

    pub fn screen(&self) -> Option<&Screen> {
        self.screen.as_ref()
    }

    pub fn values(&self) -> &BTreeMap<String, Value> {
        &self.values
    }

    pub fn value(&self, key: &str) -> Option<&Value> {
        self.values.get(&self.control_key(key))
    }

    pub fn events(&self) -> &[CatalogueEvent] {
        &self.events
    }

    pub fn validation_error(&self) -> Option<&str> {
        self.validation_error.as_deref()
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn load_screen_json(
        &mut self,
        bytes: &[u8],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), CatalogueError> {
        let screen = match decode_screen_json(bytes) {
            Ok(screen) => screen,
            Err(err) => {
                self.last_error = Some(err.message.clone());
                cx.notify();
                return Err(CatalogueError::new(err.message));
            }
        };
        self.load_screen(screen, window, cx)
    }

    pub fn load_screen_json_with_data(
        &mut self,
        bytes: &[u8],
        data: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), CatalogueError> {
        let source =
            decode_screen_json(bytes).map_err(|error| CatalogueError::new(error.message))?;
        self.load_screen_with_data(source, data, window, cx)
    }

    pub fn load_screen(
        &mut self,
        screen: Screen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), CatalogueError> {
        self.load_screen_with_data(screen, json!({}), window, cx)
    }

    pub fn load_screen_with_data(
        &mut self,
        source: Screen,
        data: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), CatalogueError> {
        let candidate =
            crate::resolve::resolve_screen_with_registry(&source, &data, &self.registry)
                .map_err(|e| CatalogueError::new(e.message))
                .and_then(|mut screen| {
                    self.registry.validate_screen(&screen)?;
                    expand_input_examples(&mut screen.root);
                    self.registry.validate_post_normalization(&screen)?;
                    Ok(screen)
                });
        let screen = match candidate {
            Ok(screen) => screen,
            Err(err) => {
                self.last_error = Some(err.message.clone());
                cx.notify();
                return Err(err);
            }
        };
        self.generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| CatalogueError::new("Screen generation exhausted."))?;
        self.render_versions.clear();
        self.list_selections.clear();
        self.pending_actions.clear();
        self.render_surface_states.clear();
        self.actions.clear();
        self.events.clear();
        #[cfg(feature = "diagnostics")]
        self.used_family_renderer.set(false);
        self.source_screen = Some(source);
        self.data = data;
        self.accept_screen(screen, None, window, cx);
        Ok(())
    }

    /// Re-evaluates source bindings and composition. Values supplied by data win.
    pub fn update_data(
        &mut self,
        data: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), CatalogueError> {
        let source = self
            .source_screen
            .clone()
            .ok_or_else(|| CatalogueError::new("No screen loaded."))?;
        self.load_screen_with_data(source, data, window, cx)
    }

    fn accept_screen(
        &mut self,
        screen: Screen,
        preserve: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.validation_error = None;
        let old_values = std::mem::take(&mut self.values);
        self.locked_keys.clear();
        self.seed_node_state(&screen.root);
        if let Some(replaced_id) = preserve {
            let replaced = runtime::find_node(&screen.root, replaced_id);
            for (key, value) in old_values {
                let in_region = replaced.is_some_and(|region| {
                    runtime::find_node(region, key.split(':').next().unwrap_or(&key)).is_some()
                });
                if !in_region
                    && runtime::find_node(&screen.root, key.split(':').next().unwrap_or(&key))
                        .is_some()
                {
                    self.values.insert(key, value);
                }
            }
            self.list_selections.retain(|key, _| {
                let node_id = key.split(':').next().unwrap_or(key);
                !replaced.is_some_and(|region| runtime::find_node(region, node_id).is_some())
                    && runtime::find_node(&screen.root, node_id).is_some()
            });
        }
        self.render_versions
            .retain(|id, _| runtime::find_node(&screen.root, id).is_some());
        // RenderSurface host tasks are owned by their live node slot. Replacing a
        // region supersedes every slot inside it; dropping their tasks cancels any
        // unfinished completion before it can retain pixels or update the new tree.
        self.render_surface_states.retain(|id, _| {
            runtime::find_node(&screen.root, id).is_some()
                && !preserve.is_some_and(|replaced| {
                    runtime::find_node(&screen.root, replaced)
                        .is_some_and(|region| runtime::find_node(region, id).is_some())
                })
        });
        self.screen = Some(screen);
        self.last_error = None;
        self.sync_inputs(window, cx, preserve.is_none());
        cx.notify();
    }

    /// The host performs transport and returns a response through apply_action_response.
    pub fn on_action(
        mut self,
        handler: impl Fn(&ActionRequest, &mut Context<Self>) + 'static,
    ) -> Self {
        self.on_action = Some(Box::new(handler));
        self
    }

    pub fn drain_events(&mut self) -> Vec<CatalogueEvent> {
        std::mem::take(&mut self.events)
    }
    pub fn drain_actions(&mut self) -> Vec<ActionRequest> {
        std::mem::take(&mut self.actions)
    }

    /// Returns false for a response superseded by a newer request or screen load.
    pub fn apply_action_response(
        &mut self,
        request: &ActionRequest,
        mut replacement: ScreenNode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<bool, CatalogueError> {
        let Some(current) = &self.screen else {
            return Ok(false);
        };
        if request.generation != self.generation
            || request.screen_id != current.id
            || self.pending_actions.get(&request.target) != Some(&request.request_id)
        {
            return Ok(false);
        }
        if replacement.id != request.target
            || !self
                .registry
                .get(&replacement.node_type)
                .is_some_and(|contract| contract.container.as_deref() == Some("region"))
        {
            return Err(CatalogueError::new(
                "Action response must replace its declared region.",
            ));
        }
        runtime::validate_resolved_node(&replacement)?;
        self.registry.validate_node(&replacement)?;
        expand_input_examples(&mut replacement);
        let mut candidate = current.clone();
        if !runtime::replace_node(&mut candidate.root, &request.target, &replacement) {
            return Err(CatalogueError::new("Action target no longer exists."));
        }
        self.registry.validate_post_normalization(&candidate)?;
        fn mark(node: &ScreenNode, version: u64, versions: &mut BTreeMap<String, u64>) {
            versions.insert(node.id.clone(), version);
            for child in node.children.iter().chain(node.slots.values().flatten()) {
                mark(child, version, versions);
            }
        }
        mark(&replacement, request.request_id, &mut self.render_versions);
        if let Some(region) = runtime::find_node(&current.root, &request.target) {
            self.pending_actions
                .retain(|target, _| runtime::find_node(region, target).is_none());
        }
        self.accept_screen(candidate, Some(&request.target), window, cx);
        Ok(true)
    }

    /// Resolves server data before replacing the requested region atomically.
    pub fn apply_action_data(
        &mut self,
        request: &ActionRequest,
        data: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<bool, CatalogueError> {
        if request.generation != self.generation
            || self.pending_actions.get(&request.target) != Some(&request.request_id)
        {
            return Ok(false);
        }
        let source = self
            .source_screen
            .as_ref()
            .ok_or_else(|| CatalogueError::new("No screen loaded."))?;
        let resolved = crate::resolve::resolve_screen_with_registry(source, &data, &self.registry)
            .map_err(|e| CatalogueError::new(e.message))?;
        let replacement = runtime::find_node(&resolved.root, &request.target)
            .cloned()
            .ok_or_else(|| CatalogueError::new("Response data is missing the action target."))?;
        let accepted = self.apply_action_response(request, replacement, window, cx)?;
        if accepted {
            self.data = data;
        }
        Ok(accepted)
    }

    /// Displays a host failure without discarding drafts or changing the retry identity.
    pub fn fail_action(
        &mut self,
        request: &ActionRequest,
        message: impl Into<String>,
        cx: &mut Context<Self>,
    ) -> bool {
        if request.generation != self.generation
            || self.pending_actions.get(&request.target) != Some(&request.request_id)
        {
            return false;
        }
        let message = message.into();
        self.last_error = Some(if message.len() <= crate::profile::MAX_STRING_BYTES {
            message
        } else {
            "Host action failed.".into()
        });
        cx.notify();
        true
    }

    fn control_key(&self, key: &str) -> String {
        if self.values.contains_key(key) || self.inputs.contains_key(key) {
            return key.to_owned();
        }
        fn find<'a>(node: &'a ScreenNode, name: &str, found: &mut Vec<&'a str>) {
            if node.props.get("name").and_then(Value::as_str) == Some(name) {
                found.push(&node.id);
            }
            for child in node.children.iter().chain(node.slots.values().flatten()) {
                find(child, name, found);
            }
        }
        let mut found = Vec::new();
        if let Some(screen) = &self.screen {
            find(&screen.root, key, &mut found);
        }
        if found.len() == 1 {
            found[0].to_owned()
        } else {
            key.to_owned()
        }
    }

    pub(crate) fn control_is_disabled(&self, node: &ScreenNode, state_key: &str) -> bool {
        prop_disabled(node)
            || prop_bool(node, "readonly")
            || self.locked_keys.contains(&self.control_key(state_key))
            || self
                .screen
                .as_ref()
                .and_then(|screen| inherited_control_disabled(&screen.root, &node.id, false))
                .unwrap_or(false)
    }

    pub fn set_value(&mut self, key: impl Into<String>, value: Value, cx: &mut Context<Self>) {
        let key = self.control_key(&key.into());
        self.values.insert(key.clone(), value.clone());
        if let Some(text) = value.as_str()
            && let Some(input) = self.inputs.get(&key)
        {
            let signature = self
                .screen
                .as_ref()
                .and_then(|screen| runtime::find_node(&screen.root, &key))
                .is_some_and(|node| {
                    matches!(
                        node.node_type.as_str(),
                        "basic/signature-pad" | "forms/SignaturePad"
                    )
                });
            let text = if signature && text.starts_with("data:image/png;base64,") {
                ""
            } else {
                text
            };
            input.update(cx, |input, cx| {
                if input.text() != text {
                    input.set_text(text.to_owned(), cx);
                }
            });
        }
        cx.notify();
    }

    pub fn set_text(&mut self, state_key: &str, text: impl Into<String>, cx: &mut Context<Self>) {
        let key = self.control_key(state_key);
        let state_key = key.as_str();
        if self.locked_keys.contains(state_key) {
            return;
        }
        let mut text = text.into();
        if self.values.get(state_key) == Some(&Value::String(text.clone())) {
            return;
        }
        if let Some(input) = self.inputs.get(state_key).cloned() {
            input.update(cx, |ti, cx| {
                if !ti.is_disabled() && ti.text() != text {
                    ti.set_text(text.clone(), cx);
                }
            });
            if input.read(cx).is_disabled() {
                return;
            }
            text = input.read(cx).text().to_owned();
        }
        self.values
            .insert(state_key.to_owned(), Value::String(text.clone()));
        self.push_event(CatalogueEvent {
            node_id: state_key.to_owned(),
            component_type: "input".into(),
            event: "change".into(),
            value: Value::String(text.clone()),
        });
        self.dispatch_actions(state_key, "change", &json!({"value": text}), cx);
        cx.notify();
    }

    pub fn trigger_event(
        &mut self,
        node_id: &str,
        component_type: &str,
        event: &str,
        value: Value,
        cx: &mut Context<Self>,
    ) {
        let key = self.control_key(node_id);
        let node_id = key.as_str();
        if self.locked_keys.contains(node_id) {
            return;
        }
        if event == "change" || event == "ely:change" {
            if self.locked_keys.contains(node_id) {
                return;
            }
            self.values.insert(node_id.to_owned(), value.clone());
        }
        let mut detail = value.as_object().cloned().unwrap_or_default();
        detail.entry("value").or_insert_with(|| value.clone());
        detail
            .entry("action")
            .or_insert_with(|| json!(value.as_str().unwrap_or(event)));
        let detail = Value::Object(detail);
        self.push_event(CatalogueEvent {
            node_id: node_id.to_owned(),
            component_type: component_type.to_owned(),
            event: event.to_owned(),
            value,
        });
        self.dispatch_actions(node_id, event, &detail, cx);
        cx.notify();
    }

    pub(crate) fn select_files(
        &mut self,
        key: &str,
        kind: &str,
        paths: Vec<std::path::PathBuf>,
        multiple: bool,
        accept: &str,
        cx: &mut Context<Self>,
    ) {
        if paths.iter().any(|p| !accepted_file(p, accept)) {
            self.last_error = Some("The selected file type is not accepted.".into());
            cx.notify();
            return;
        }
        self.last_error = None;
        let files = paths
            .into_iter()
            .take(if multiple { 64 } else { 1 })
            .map(|p| json!(p.to_string_lossy()))
            .collect();
        self.trigger_event(key, kind, "change", Value::Array(files), cx);
    }

    fn uncheck_radio_peers(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(root) = self.screen.as_ref().map(|s| &s.root) else {
            return;
        };
        let Some(node) = runtime::find_node(root, key) else {
            return;
        };
        let name = prop_str(node, "name");
        let form = runtime::enclosing_form(root, key).unwrap_or(root);
        fn peers(node: &ScreenNode, name: &Option<String>, key: &str, out: &mut Vec<String>) {
            if node.id != key
                && prop_str(node, "type").as_deref() == Some("radio")
                && prop_str(node, "name") == *name
            {
                out.push(node.id.clone());
            }
            for child in node.children.iter().chain(node.slots.values().flatten()) {
                peers(child, name, key, out);
            }
        }
        let mut ids = Vec::new();
        peers(form, &name, key, &mut ids);
        for id in ids {
            self.values.insert(id, json!(false));
        }
        cx.notify();
    }

    pub fn submit(&mut self, node_id: &str, cx: &mut Context<Self>) {
        if let Some(node) = self
            .screen
            .as_ref()
            .and_then(|s| runtime::find_node(&s.root, node_id))
            && self.control_is_disabled(node, node_id)
        {
            return;
        }
        let submitter = self.screen.as_ref().and_then(|s| runtime::find_node(&s.root, node_id))
            .filter(|n| n.node_type == "button" || n.node_type.contains("Button") || n.node_type == "basic/button")
            .and_then(|n| n.props.get("name").and_then(Value::as_str).map(|name| json!({"name":name,"value":n.props.get("value").cloned().unwrap_or_else(|| json!(""))})));
        let form_id = self
            .screen
            .as_ref()
            .and_then(|s| runtime::enclosing_form(&s.root, node_id))
            .map(|n| n.id.clone())
            .unwrap_or_else(|| node_id.to_owned());
        if let Some(form) = self
            .screen
            .as_ref()
            .and_then(|screen| runtime::find_node(&screen.root, &form_id))
            && let Err(error) = runtime::validate_form(form, &self.values)
        {
            self.validation_error = Some(error.message);
            cx.notify();
            return;
        }
        self.validation_error = None;
        let mut snapshot = json!(self.values);
        if let Some(screen) = &self.screen {
            omit_disabled_values(&screen.root, false, &mut snapshot);
        }
        self.push_event(CatalogueEvent {
            node_id: form_id.clone(),
            component_type: "form".into(),
            event: "submit".into(),
            value: snapshot.clone(),
        });
        self.dispatch_actions(
            &form_id,
            "submit",
            &json!({"values": snapshot, "submitter": submitter}),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn push_event(&mut self, event: CatalogueEvent) {
        if self.events.len() == runtime::MAX_QUEUED_EVENTS {
            self.events.remove(0);
        }
        self.events.push(event);
    }

    /// Dispatches an actual native event detail through declared typed bindings.
    pub fn dispatch_actions(
        &mut self,
        node_id: &str,
        event: &str,
        detail: &Value,
        cx: &mut Context<Self>,
    ) {
        if self.locked_keys.contains(node_id) {
            return;
        }
        self.dispatch_actions_impl(node_id, event, detail, cx);
    }

    fn dispatch_actions_impl(
        &mut self,
        node_id: &str,
        event: &str,
        detail: &Value,
        cx: &mut Context<Self>,
    ) {
        let Some(screen) = &self.screen else {
            return;
        };
        let node_id = node_id.split(':').next().unwrap_or(node_id);
        let Some(node) = runtime::find_node(&screen.root, node_id) else {
            return;
        };
        let result = runtime::bindings(node).and_then(|bindings| {
            let mut requests = Vec::new();
            for binding in bindings {
                let matches = binding.on == event
                    || matches!(
                        (binding.on.as_str(), event),
                        ("change", "ely:change") | ("ely:change", "change")
                    );
                if !matches
                    || !binding.source_action.is_empty()
                        && detail.get("action").and_then(Value::as_str)
                            != Some(binding.source_action.as_str())
                {
                    continue;
                }
                let payload = runtime::extract_payload(&binding, detail)?;
                let scope = runtime::enclosing_form(&screen.root, node_id).unwrap_or(node);
                let mut fields = runtime::successful_controls(scope, &self.values);
                if event == "submit"
                    && let Some(submitter) = detail.get("submitter")
                    && let Some(name) = submitter.get("name").and_then(Value::as_str)
                {
                    fields
                        .entry(name.to_owned())
                        .or_default()
                        .push(submitter.get("value").cloned().unwrap_or_else(|| json!("")));
                }

                if let Some(name) = node.props.get("name").and_then(Value::as_str)
                    && (node.node_type == "button"
                        || node.node_type.contains("Button")
                        || node.node_type == "basic/button")
                {
                    fields.entry(name.to_owned()).or_default().push(
                        node.props
                            .get("value")
                            .cloned()
                            .unwrap_or_else(|| json!("")),
                    );
                }
                requests.push(ActionRequest {
                    request_id: 0,
                    generation: self.generation,
                    screen_id: screen.id.clone(),
                    node_id: node.id.clone(),
                    event: binding.on,
                    action: binding.action,
                    target: binding.target,
                    payload,
                    fields,
                });
            }
            Ok(requests)
        });
        let requests = match result {
            Ok(requests) => requests,
            Err(err) => {
                self.last_error = Some(err.message);
                cx.notify();
                return;
            }
        };
        if self.actions.len() + requests.len() > runtime::MAX_QUEUED_EVENTS {
            self.last_error =
                Some("Host action queue is full. Drain actions before retrying.".into());
            cx.notify();
            return;
        }
        for mut request in requests {
            let Some(id) = self.next_request_id.checked_add(1) else {
                self.last_error = Some("Request IDs exhausted.".into());
                return;
            };
            self.next_request_id = id;
            request.request_id = id;
            self.pending_actions.insert(request.target.clone(), id);
            if let Some(handler) = self.on_action.take() {
                handler(&request, cx);
                self.on_action = Some(handler);
            } else {
                self.actions.push(request);
            }
        }
    }

    fn seed_node_state(&mut self, node: &ScreenNode) {
        let key = state_key_for_node(node);
        let readonly_rich_text = prop_bool(node, "readonly")
            && canonical_component_type(&node.node_type, self.registry.get(&node.node_type))
                == "documents/RichTextEditor";
        if (prop_bool(node, "readonly") && !readonly_rich_text)
            || prop_bool(node, "disabled")
            || prop_bool(node, "ariaDisabled")
        {
            self.locked_keys.insert(key.clone());
        }
        if node.node_type == "forms/DateRangePicker" {
            if let Some(end) = node.props.get("end").filter(|value| !value.is_null()) {
                self.values.insert(format!("{key}:end"), end.clone());
            }
        }
        if matches!(
            node.node_type.as_str(),
            "basic/pin-input" | "forms/PinInput" | "forms/OTPInput"
        ) {
            let count = node
                .props
                .get("items")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            let count = if count == 0 && node.node_type != "basic/pin-input" {
                4
            } else {
                count
            };
            let value = prop_str(node, "value").unwrap_or_default();
            let value = if count == 0 {
                value
            } else {
                value
                    .chars()
                    .filter(char::is_ascii_digit)
                    .take(count)
                    .collect()
            };
            self.values.insert(key.clone(), Value::String(value));
        } else if is_input_contract(node) && prop_str(node, "type").as_deref() == Some("file") {
            self.values.insert(key.clone(), json!([]));
        } else if node.node_type == "forms/QuarterPicker"
            && (prop_str(node, "year").is_some_and(|year| !year.is_empty())
                || prop_str(node, "yearLabel").is_some_and(|label| !label.is_empty()))
        {
            self.values.insert(
                format!("{key}:year"),
                Value::String(prop_str(node, "year").unwrap_or_default()),
            );
            if let Some(value) = node.props.get("value").filter(|value| !value.is_null()) {
                self.values.insert(key.clone(), value.clone());
            }
        } else if matches!(
            node.node_type.as_str(),
            "navigation/Pagination" | "basic/pagination" | "basic/pager"
        ) && node.props.contains_key("page")
        {
            self.values.insert(key.clone(), node.props["page"].clone());
        } else if matches!(
            node.node_type.as_str(),
            "navigation/LoadMore" | "motion/LoadMore"
        ) && node.props.contains_key("shown")
        {
            self.values.insert(key.clone(), node.props["shown"].clone());
        } else if let Some(checked) = node.props.get("checked").and_then(Value::as_bool) {
            self.values.insert(key.clone(), Value::Bool(checked));
        } else if let Some(val) = node.props.get("value")
            && !val.is_null()
        {
            self.values.insert(key.clone(), val.clone());
        } else {
            let component_type = canonical_component_type(
                &node.node_type,
                CatalogueRegistry::global().get(&node.node_type),
            );
            let timezone_select = node.node_type == "forms/TimezoneSelect";
            if component_type == "shell/TabBar" {
                let selected = prop_str(node, "selected")
                    .filter(|selected| !selected.is_empty())
                    .or_else(|| {
                        node.props
                            .get("items")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .find(|item| {
                                item.get("selected").and_then(Value::as_bool) == Some(true)
                            })
                            .or_else(|| {
                                node.props
                                    .get("items")
                                    .and_then(Value::as_array)
                                    .and_then(|items| items.first())
                            })
                            .and_then(|item| {
                                item.get("value")
                                    .or_else(|| item.get("id"))
                                    .or_else(|| item.get("label"))
                            })
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                    });
                if let Some(selected) = selected {
                    self.values.insert(key.clone(), Value::String(selected));
                }
            } else if timezone_select
                || matches!(
                    component_type.as_str(),
                    "basic/select"
                        | "forms/Select"
                        | "basic/combobox"
                        | "forms/Combobox"
                        | "basic/multi-select"
                        | "forms/MultiSelect"
                )
            {
                let selected: Vec<Value> = node
                    .props
                    .get("options")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter(|option| option.get("selected").and_then(Value::as_bool) == Some(true))
                    .filter_map(|option| {
                        option
                            .get("value")
                            .or_else(|| option.get("id"))
                            .or_else(|| option.get("name"))
                            .or_else(|| option.get("label"))
                            .cloned()
                    })
                    .collect();
                let is_multi_select = matches!(
                    component_type.as_str(),
                    "basic/multi-select" | "forms/MultiSelect"
                );
                let is_single_select = timezone_select
                    || matches!(component_type.as_str(), "basic/select" | "forms/Select");
                if is_multi_select && !selected.is_empty() {
                    self.values.insert(key.clone(), Value::Array(selected));
                } else if let Some(selected) = selected.into_iter().next() {
                    self.values.insert(key.clone(), selected);
                } else if is_single_select
                    && let Some(choice) = extract_choices(node)
                        .into_iter()
                        .find(|choice| !choice.disabled)
                {
                    self.values
                        .insert(key.clone(), Value::String(choice.value.to_string()));
                }
            } else if matches!(
                component_type.as_str(),
                "basic/radio-group"
                    | "forms/RadioGroup"
                    | "forms/Radio"
                    | "basic/chip-group"
                    | "basic/pin-bar"
                    | "forms/ChoiceChips"
                    | "buttons/SegmentedControl"
                    | "buttons/ToggleGroup"
            ) {
                let option_key = if matches!(
                    component_type.as_str(),
                    "basic/radio-group"
                        | "forms/RadioGroup"
                        | "forms/Radio"
                        | "basic/chip-group"
                        | "basic/pin-bar"
                        | "forms/ChoiceChips"
                ) {
                    "options"
                } else {
                    "items"
                };
                let selected: Vec<Value> = node
                    .props
                    .get(option_key)
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter(|choice| choice.get("selected").and_then(Value::as_bool) == Some(true))
                    .filter_map(|choice| {
                        choice
                            .get("value")
                            .or_else(|| choice.get("id"))
                            .or_else(|| choice.get("name"))
                            .or_else(|| choice.get("label"))
                            .cloned()
                    })
                    .collect();
                if matches!(
                    component_type.as_str(),
                    "basic/chip-group"
                        | "basic/pin-bar"
                        | "forms/ChoiceChips"
                        | "buttons/ToggleGroup"
                ) {
                    if !selected.is_empty() {
                        self.values.insert(key.clone(), Value::Array(selected));
                    }
                } else if let Some(selected) = selected.into_iter().next() {
                    self.values.insert(key.clone(), selected);
                }
            } else if matches!(
                component_type.as_str(),
                "basic/stepper" | "navigation/Steps" | "navigation/Wizard"
            ) {
                let selected = node
                    .props
                    .get("items")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter(|item| item.get("disabled").and_then(Value::as_bool) != Some(true))
                    .find(|item| item.get("selected").and_then(Value::as_bool) == Some(true))
                    .or_else(|| {
                        node.props
                            .get("items")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .find(|item| {
                                item.get("disabled").and_then(Value::as_bool) != Some(true)
                            })
                    })
                    .and_then(|item| {
                        item.get("value")
                            .or_else(|| item.get("id"))
                            .or_else(|| item.get("label"))
                    });
                if let Some(selected) = selected {
                    self.values.insert(key.clone(), selected.clone());
                }
            } else if let Some(tags) = node.props.get("tags").and_then(Value::as_array) {
                self.values.insert(key.clone(), Value::Array(tags.clone()));
            } else if let Some(items) = node.props.get("items").and_then(Value::as_array)
                && !matches!(
                    node.node_type.as_str(),
                    "navigation/LoadMore" | "motion/LoadMore"
                )
                && let Some(first) = items
                    .iter()
                    .find(|item| item.get("selected").and_then(Value::as_bool) == Some(true))
                    .or_else(|| items.first())
                    .and_then(|item| {
                        item.get("value")
                            .or_else(|| item.get("id"))
                            .or_else(|| item.get("label"))
                    })
            {
                self.values.insert(key.clone(), first.clone());
            }
        }

        if let Some(fields) = node
            .props
            .get("fields")
            .or_else(|| {
                node.props
                    .get("items")
                    .filter(|_| node.node_type == "forms/InlineForm")
            })
            .and_then(Value::as_array)
        {
            for (idx, field) in fields.iter().enumerate() {
                let fkey = format!("{}:field-{idx}", node.id);
                if prop_bool(node, "readonly")
                    || prop_bool(node, "disabled")
                    || field.get("readonly").and_then(Value::as_bool) == Some(true)
                    || field.get("disabled").and_then(Value::as_bool) == Some(true)
                {
                    self.locked_keys.insert(fkey.clone());
                }
                let fval = field.get("value").cloned().unwrap_or_else(|| json!(""));
                self.values.insert(fkey, fval);
            }
        }

        for child in &node.children {
            self.seed_node_state(child);
        }
        for slot in node.slots.values() {
            for child in slot {
                self.seed_node_state(child);
            }
        }
    }

    fn sync_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>, autofocus: bool) {
        let Some(screen) = self.screen.clone() else {
            self.inputs.clear();
            self._input_subs.clear();
            return;
        };
        self._input_subs.clear();
        let mut specs = Vec::new();
        collect_input_specs(&screen.root, false, &mut specs);
        self.locked_keys
            .extend(specs.iter().filter(|s| s.disabled).map(|s| s.key.clone()));
        let active_keys: BTreeSet<String> = specs.iter().map(|s| s.key.clone()).collect();
        self.inputs.retain(|k, _| active_keys.contains(k));

        let mut subs = Vec::new();
        let mut autofocus_applied = false;
        let mut focus_order: Vec<_> = specs
            .iter()
            .filter(|s| !s.disabled && s.tab_index >= 0)
            .collect();
        focus_order.sort_by_key(|s| {
            if s.tab_index > 0 {
                s.tab_index
            } else {
                i64::MAX
            }
        });
        let focus_order: Vec<String> = focus_order.into_iter().map(|s| s.key.clone()).collect();
        for spec in specs {
            let mut spec = spec;
            let combobox_choices = runtime::find_node(&screen.root, &spec.node_id)
                .filter(|node| {
                    matches!(
                        canonical_component_type(
                            &node.node_type,
                            self.registry.get(&node.node_type)
                        )
                        .as_str(),
                        "basic/combobox" | "forms/Combobox"
                    )
                })
                .map(extract_choices);
            let combobox_is_free = runtime::find_node(&screen.root, &spec.node_id)
                .is_some_and(|node| prop_bool(node, "free"));
            if let Some(node) = runtime::find_node(&screen.root, &spec.node_id) {
                if let Some(ids) = prop_str(node, "ariaLabelledby") {
                    let labels: Vec<_> = ids
                        .split_whitespace()
                        .filter_map(|id| runtime::find_node(&screen.root, id))
                        .map(best_label)
                        .collect();
                    if !labels.is_empty() {
                        spec.label = labels.join(" ");
                    }
                }
            }
            let signature = matches!(
                spec.component_type.as_str(),
                "basic/signature-pad" | "forms/SignaturePad"
            );
            let initial_value = self
                .values
                .get(&spec.key)
                .and_then(Value::as_str)
                .unwrap_or(&spec.initial)
                .to_owned();
            let initial_value = if signature && initial_value.starts_with("data:image/png;base64,")
            {
                String::new()
            } else {
                initial_value
            };
            let initial = combobox_choices
                .as_ref()
                .and_then(|choices| {
                    choices
                        .iter()
                        .find(|choice| choice.value.as_ref() == initial_value)
                        .map(|choice| choice.label.to_string())
                })
                .unwrap_or_else(|| initial_value.clone());
            let entity = if let Some(existing) = self.inputs.get(&spec.key).filter(|e| {
                e.read(cx).is_multi_line() == spec.multiline
                    && e.read(cx).is_masked() == spec.masked
            }) {
                existing.clone()
            } else {
                cx.new(|cx| {
                    let mut ti = TextInput::new(window, cx)
                        .label(spec.label.clone())
                        .placeholder(spec.placeholder.clone());
                    if spec.masked {
                        ti = ti.masked();
                    }
                    if spec.multiline {
                        ti = ti.multi_line(3, 8);
                    }
                    ti.set_text(initial.clone(), cx);
                    ti
                })
            };
            entity.update(cx, |ti, cx| {
                ti.set_max_utf16(spec.max_length, cx);
                let node = runtime::find_node(&screen.root, &spec.node_id);
                let description = node
                    .and_then(|n| prop_str(n, "ariaDescribedby"))
                    .map(|ids| {
                        ids.split_whitespace()
                            .filter_map(|id| runtime::find_node(&screen.root, id))
                            .map(best_label)
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
                    .unwrap_or_default();
                let required = node.is_some_and(|n| {
                    prop_bool(n, "required")
                        || prop_str(n, "ariaRequired").as_deref() == Some("true")
                });
                let invalid = node.is_some_and(|n| {
                    prop_str(n, "ariaInvalid").is_some_and(|v| v != "false" && !v.is_empty())
                });
                let role = node
                    .and_then(|n| prop_str(n, "role"))
                    .and_then(|r| match r.as_str() {
                        "textbox" => Some(gpui::Role::TextInput),
                        "searchbox" => Some(gpui::Role::SearchInput),
                        "combobox" => Some(gpui::Role::EditableComboBox),
                        "spinbutton" => Some(gpui::Role::SpinButton),
                        _ => None,
                    });
                ti.set_disabled(spec.disabled, cx);
                ti.set_accessibility(
                    spec.key.clone().into(),
                    description.into(),
                    required,
                    invalid,
                    role,
                    spec.tab_index as isize,
                    cx,
                );
                ti.set_label(spec.label.clone(), cx);
                ti.set_placeholder(spec.placeholder.clone(), cx);
                ti.set_masked(spec.masked, cx);
                ti.set_input_configuration(spec.configuration.clone(), cx);
                if ti.text() != initial {
                    ti.set_text(initial, cx);
                }
            });

            if combobox_choices.is_none() && !signature {
                self.values
                    .insert(spec.key.clone(), json!(entity.read(cx).text()));
            }
            let key = spec.key.clone();
            let node_id = spec.node_id.clone();
            let comp_type = spec.component_type.clone();
            let navigation = spec.configuration.input_action;
            let order = focus_order.clone();
            let is_combobox = combobox_choices.is_some();
            let constrained_combobox_choices =
                (!combobox_is_free).then_some(combobox_choices).flatten();
            let sub = cx.subscribe_in(
                &entity,
                window,
                move |this, input, event: &InputEvent, window, cx| match event {
                    InputEvent::Changed => {
                        // Showing a selected option's label is not a user edit.
                        // Picker actions emit their raw value through on_change.
                        if is_combobox && !input.read(cx).focus_handle(cx).is_focused(window) {
                            return;
                        }
                        let text = input.read(cx).text().to_owned();
                        let value = constrained_combobox_choices
                            .as_ref()
                            .and_then(|choices| {
                                choices
                                    .iter()
                                    .find(|choice| choice.label.as_ref() == text)
                                    .map(|choice| choice.value.to_string())
                            })
                            .unwrap_or(text);
                        if signature
                            && value.is_empty()
                            && this
                                .values
                                .get(&key)
                                .and_then(Value::as_str)
                                .is_some_and(|value| value.starts_with("data:image/png;base64,"))
                        {
                            return;
                        }
                        if this.values.get(&key) != Some(&Value::String(value.clone())) {
                            this.trigger_event(
                                &key,
                                &comp_type,
                                "change",
                                Value::String(value),
                                cx,
                            );
                        }
                    }
                    InputEvent::Submit if this.locked_keys.contains(&key) => return,
                    InputEvent::Submit => {
                        if matches!(
                            navigation,
                            gpui::TextInputAction::Next | gpui::TextInputAction::Previous
                        ) {
                            let target = order.iter().position(|id| id == &key).and_then(|index| {
                                if navigation == gpui::TextInputAction::Next {
                                    order.get(index + 1)
                                } else {
                                    index.checked_sub(1).and_then(|i| order.get(i))
                                }
                            });
                            if let Some(target) = target.and_then(|id| this.inputs.get(id)) {
                                window.focus(&target.read(cx).focus_handle(cx), cx);
                            }
                        } else if this.screen.as_ref().is_some_and(|screen| {
                            runtime::enclosing_form(&screen.root, &node_id).is_some()
                                || runtime::find_node(&screen.root, &node_id)
                                    .is_some_and(|node| node.props.contains_key("fields"))
                        }) {
                            let target = this
                                .screen
                                .as_ref()
                                .and_then(|s| runtime::enclosing_form(&s.root, &node_id))
                                .and_then(default_submit_button)
                                .map_or_else(|| node_id.clone(), |button| button.id.clone());
                            this.submit(&target, cx);
                        }
                    }
                    InputEvent::Focus | InputEvent::Blur => cx.notify(),
                },
            );
            subs.push(sub);
            if autofocus && spec.autofocus && !spec.disabled && !autofocus_applied {
                autofocus_applied = true;
                window.focus(&entity.read(cx).focus_handle(cx), cx);
            }
            self.inputs.insert(spec.key, entity);
        }
        self._input_subs = subs;
    }

    fn render_node(
        &self,
        node: &ScreenNode,
        prefix: &str,
        window: &mut Window,
        cx: &mut App,
        view: &gpui::WeakEntity<Self>,
    ) -> AnyElement {
        if prop_bool(node, "hidden") {
            return div().into_any_element();
        }
        let body = self.render_node_content(node, prefix, window, cx, view);
        #[cfg(feature = "diagnostics")]
        if let Some(observer) = self.layout_observer.clone() {
            let id = node.id.clone();
            let view = view.clone();
            return crate::layout_observer::observe(body, move |bounds, window, cx| {
                if observer(&id, bounds) {
                    let _ = view.update(cx, |_, cx| cx.notify());
                    window.request_animation_frame();
                }
            });
        }
        body
    }

    fn render_node_content(
        &self,
        node: &ScreenNode,
        prefix: &str,
        window: &mut Window,
        cx: &mut App,
        view: &gpui::WeakEntity<Self>,
    ) -> AnyElement {
        let body = self.render_node_body(node, prefix, window, cx, view);
        if node.slots.is_empty() {
            return body;
        }
        let mut layout = v_stack().w_full().gap_2();
        for name in ["header", "leading"] {
            if let Some(nodes) = node.slots.get(name) {
                for child in nodes {
                    layout = layout.child(self.render_node(
                        child,
                        &format!("{prefix}-slot-{name}"),
                        window,
                        cx,
                        view,
                    ));
                }
            }
        }
        layout = layout.child(body);
        for (name, nodes) in &node.slots {
            if name == "header" || name == "leading" {
                continue;
            }
            for child in nodes {
                layout = layout.child(self.render_node(
                    child,
                    &format!("{prefix}-slot-{name}"),
                    window,
                    cx,
                    view,
                ));
            }
        }
        layout.into_any_element()
    }

    fn render_node_body(
        &self,
        node: &ScreenNode,
        prefix: &str,
        window: &mut Window,
        cx: &mut App,
        view: &gpui::WeakEntity<Self>,
    ) -> AnyElement {
        let eid = SharedString::from(format!(
            "cat-node-{}-{}-{}",
            self.generation,
            self.render_versions.get(&node.id).copied().unwrap_or(0),
            node.id
        ));
        let contract = self.registry.get(&node.node_type);
        let state_key = state_key_for_node(node);
        if node.node_type == "forms/DurationPicker" {
            return duration_input::render(self, node, &eid, &state_key, window, cx, view);
        }
        if let Some(el) = self.render_specific_node(
            &node.node_type,
            node,
            &eid,
            &state_key,
            prefix,
            window,
            cx,
            view,
        ) {
            return el;
        }
        let canonical = canonical_component_type(&node.node_type, contract);
        if canonical != node.node_type
            && let Some(el) = self
                .render_specific_node(&canonical, node, &eid, &state_key, prefix, window, cx, view)
        {
            return el;
        }
        let body = self.render_family_component(node, contract, &eid, &state_key, window, cx, view);
        if node.children.is_empty() {
            return body;
        }
        let mut layout = v_stack().w_full().gap_2().child(body);
        for child in &node.children {
            layout = layout.child(self.render_node(child, prefix, window, cx, view));
        }
        layout.into_any_element()
    }

    fn render_specific_node(
        &self,
        kind: &str,
        node: &ScreenNode,
        eid: &SharedString,
        state_key: &str,
        prefix: &str,
        window: &mut Window,
        cx: &mut App,
        view: &gpui::WeakEntity<Self>,
    ) -> Option<AnyElement> {
        let eid = eid.clone();
        let state_key = state_key.to_owned();
        if let Some(el) = self.render_native(kind, node, &eid, &state_key, prefix, window, cx, view)
        {
            return Some(el);
        }
        let empty_choices = match kind {
            "basic/radio-group"
            | "forms/RadioGroup"
            | "forms/Radio"
            | "basic/selectable-list"
            | "lists/ListBox"
            | "forms/ListBox"
            | "basic/chip-group"
            | "basic/pin-bar"
            | "forms/ChoiceChips"
            | "basic/stepper"
            | "navigation/Steps"
            | "navigation/Wizard" => extract_choices(node).is_empty(),
            "buttons/SegmentedControl" | "buttons/ToggleGroup" => {
                extract_grouped_choices(node).is_empty()
            }
            "lists/TreeSelect" => parse_tree_nodes(
                node.props
                    .get("items")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            )
            .is_empty(),
            _ => false,
        };
        if empty_choices {
            return Some(
                div()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("empty-choice-{id}")
                    })
                    .child(Caption::new("No items"))
                    .into_any_element(),
            );
        }

        if let Some(element) = crate::catalogue_ext::data_projections::render(
            kind, node, &eid, &state_key, self, window, cx, view,
        ) {
            return Some(element);
        }
        self.render_inputs(kind, node, &eid, &state_key, prefix, window, cx, view)
            .or_else(|| {
                self.render_data_controls(kind, node, &eid, &state_key, prefix, window, cx, view)
            })
            .or_else(|| self.render_choices(kind, node, &eid, &state_key, prefix, window, cx, view))
            .or_else(|| self.render_fields(kind, node, &eid, &state_key, prefix, window, cx, view))
            .or_else(|| self.render_actions(kind, node, &eid, &state_key, prefix, window, cx, view))
            .or_else(|| {
                self.render_collections(kind, node, &eid, &state_key, prefix, window, cx, view)
            })
            .or_else(|| self.render_widgets(kind, node, &eid, &state_key, prefix, window, cx, view))
            .or_else(|| {
                self.render_navigation(kind, node, &eid, &state_key, prefix, window, cx, view)
            })
            .or_else(|| {
                self.render_typography(kind, node, &eid, &state_key, prefix, window, cx, view)
            })
            .or_else(|| {
                crate::catalogue_ext::render(kind, node, &eid, &state_key, self, window, cx, view)
            })
    }

    fn render_text_input_node(
        &self,
        node: &ScreenNode,
        eid: &SharedString,
        state_key: &str,
        disabled: bool,
        readonly: bool,
        cx: &App,
        view: &gpui::WeakEntity<Self>,
    ) -> AnyElement {
        let label = non_empty_or(&best_label(node), "Input");
        let mut field = FormField::new(SharedString::from(format!("{eid}-field")), label);
        if prop_bool(node, "required") || prop_str(node, "ariaRequired").as_deref() == Some("true")
        {
            field = field.required();
        }
        if let Some(desc) = prop_str(node, "description").or_else(|| prop_str(node, "hint")) {
            field = field.description(desc);
        }
        if readonly && !disabled {
            let value = self
                .values
                .get(state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| prop_str(node, "value"))
                .unwrap_or_default();
            let value = if prop_str(node, "type").as_deref() == Some("password")
                || node.node_type.contains("PasswordInput")
            {
                "•".repeat(value.chars().count())
            } else {
                value
            };
            let colors = &cx.theme().colors;
            let box_el = div()
                .id(SharedString::from(format!("{eid}-ro")))
                .w_full()
                .min_h(px(36.))
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .px_3()
                .py_1p5()
                .rounded(px(6.))
                .border_1()
                .border_color(colors.border)
                .bg(colors.bg)
                .child(div().flex_1().min_w_0().child(SelectableText::new(
                    SharedString::from(format!("{eid}-sel")),
                    value.clone(),
                )))
                .child(
                    CopyButton::new(SharedString::from(format!("{eid}-copy")), value)
                        .disabled(disabled),
                );
            return field.child(box_el).into_any_element();
        }
        if let Some(input_entity) = self.inputs.get(state_key) {
            let control = if matches!(
                node.node_type.as_str(),
                "basic/password-input" | "forms/PasswordInput"
            ) || prop_str(node, "type").as_deref() == Some("password")
            {
                PasswordInput::new(input_entity).into_any_element()
            } else if node.node_type == "forms/CodeInput" {
                div()
                    .w_full()
                    .min_w_0()
                    .max_w_full()
                    .child(CodeInput::new(input_entity))
                    .into_any_element()
            } else if node.node_type == "forms/JsonInput" {
                div()
                    .w_full()
                    .min_w_0()
                    .max_w_full()
                    .child(JsonInput::new(input_entity))
                    .into_any_element()
            } else {
                let mut inp = Input::new(input_entity).invalid(
                    prop_str(node, "ariaInvalid").is_some_and(|v| v != "false" && !v.is_empty()),
                );
                match prop_str(node, "size").as_deref() {
                    Some("sm") => inp = inp.size(ControlSize::Sm),
                    Some("lg") => inp = inp.size(ControlSize::Lg),
                    _ if prop_bool(node, "dense") => inp = inp.size(ControlSize::Sm),
                    _ => {}
                }
                if let Some(size) = prop_str(node, "size").and_then(|s| s.parse::<usize>().ok()) {
                    inp = inp.least("M".repeat(size.min(256)));
                }
                if matches!(
                    node.node_type.as_str(),
                    "basic/clearable-input" | "forms/ClearableInput"
                ) {
                    inp = inp.clearable();
                }
                inp.into_any_element()
            };
            let mut frame = div().w_full().child(field.child(control));
            if let Some(list) = prop_str(node, "list").and_then(|id| {
                self.screen
                    .as_ref()
                    .and_then(|s| runtime::find_node(&s.root, &id))
            }) {
                let current = self
                    .values
                    .get(state_key)
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_lowercase();
                for (index, choice) in extract_choices(list)
                    .into_iter()
                    .filter(|c| c.label.to_lowercase().starts_with(&current))
                    .take(20)
                    .enumerate()
                {
                    let v = view.clone();
                    let key = state_key.to_owned();
                    let value = choice.value.to_string();
                    frame = frame.child(
                        Button::new(
                            SharedString::from(format!("{eid}-suggestion-{index}")),
                            choice.label,
                        )
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| this.set_text(&key, value.clone(), cx));
                        }),
                    );
                }
            }
            if let Some(width) = prop_str(node, "width")
                .and_then(|s| s.strip_suffix("px").unwrap_or(&s).parse::<f32>().ok())
                .filter(|v| *v > 0.0 && v.is_finite())
            {
                frame = frame.w(px(width)).max_w_full();
            }
            if let Some(width) = prop_str(node, "maxWidth")
                .and_then(|s| s.strip_suffix("px").unwrap_or(&s).parse::<f32>().ok())
                .filter(|v| *v > 0.0 && v.is_finite())
            {
                frame = frame.max_w(px(width));
            }
            return frame.into_any_element();
        }
        field
            .child(Caption::new(prop_str(node, "value").unwrap_or_default()))
            .into_any_element()
    }

    fn render_family_component(
        &self,
        node: &ScreenNode,
        contract: Option<&CatalogueContract>,
        eid: &SharedString,
        state_key: &str,
        _window: &mut Window,
        cx: &App,
        view: &gpui::WeakEntity<Self>,
    ) -> AnyElement {
        #[cfg(feature = "diagnostics")]
        self.used_family_renderer.set(true);
        let family = contract
            .and_then(|c| c.family.as_deref())
            .unwrap_or("foundation");
        let title = non_empty_or(&best_title(node), &node.node_type);
        let body_text = best_body(node);
        let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");
        let readonly = prop_bool(node, "readonly");

        let mut header = CardHeader::new(title);
        if let Some(desc) = body_text.clone() {
            header = header.description(desc);
        } else {
            header = header.description(format!("{} ({family})", node.node_type));
        }
        if let Some(action_label) = prop_str(node, "actionLabel")
            .or_else(|| prop_str(node, "submitLabel"))
            .or_else(|| prop_str(node, "createActionLabel"))
        {
            let v = view.clone();
            let nid = node.id.clone();
            let ntype = node.node_type.clone();
            let action_name = prop_str(node, "action").unwrap_or_else(|| action_label.clone());
            header = header.action(
                Button::new(SharedString::from(format!("{eid}-hdr-act")), action_label)
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Primary)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "ely:action", json!(action_name), cx);
                        });
                    }),
            );
        }

        let mut card = Card::new().header(header);

        if let Some(fields) = node.props.get("fields").and_then(Value::as_array) {
            let mut form = Form::new(SharedString::from(format!("{eid}-form")));
            let nid = node.id.clone();
            let v_submit = view.clone();
            form = form.on_submit(move |_, cx| {
                let _ = v_submit.update(cx, |this, cx| this.submit(&nid, cx));
            });
            for (idx, field) in fields.iter().enumerate() {
                let fname = field
                    .get("name")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| format!("field-{idx}"));
                let fkey = format!("{}:field-{idx}", node.id);
                let flabel = field
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or(&fname)
                    .to_owned();
                let f_ro = readonly || field.get("readonly").and_then(Value::as_bool) == Some(true);
                let f_dis =
                    disabled || field.get("disabled").and_then(Value::as_bool) == Some(true);
                let mut ff = FormField::new(SharedString::from(format!("{eid}-ff-{idx}")), flabel);
                if f_ro && !f_dis {
                    let val = self
                        .values
                        .get(&fkey)
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    ff = ff.child(SelectableText::new(
                        SharedString::from(format!("{eid}-ff-ro-{idx}")),
                        val,
                    ));
                } else if let Some(input_entity) = self.inputs.get(&fkey) {
                    ff = ff.child(Input::new(input_entity));
                }
                form = form.child(ff);
            }
            card = card.child(form);
        } else if self.inputs.contains_key(state_key) {
            card = card.child(
                self.render_text_input_node(node, eid, state_key, disabled, readonly, cx, view),
            );
        }

        if node.props.contains_key("checked") {
            let checked = self.current_bool(state_key, node);
            let v = view.clone();
            let ntype = node.node_type.clone();
            let sk = state_key.to_owned();
            card = card.child(
                Switch::new(SharedString::from(format!("{eid}-sw")), checked)
                    .label(non_empty_or(&best_label(node), "Enabled"))
                    .disabled(disabled || readonly)
                    .on_change(move |next, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::Bool(next), cx);
                        });
                    }),
            );
        }

        let choices = extract_choices(node);
        if !choices.is_empty() {
            let active = self
                .values
                .get(state_key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let mut row = h_stack().flex_wrap().gap_1();
            for (idx, choice) in choices.into_iter().take(12).enumerate() {
                let is_active = active.as_deref() == Some(choice.value.as_ref());
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.to_owned();
                let val = choice.value.to_string();
                row = row.child(
                    Button::new(
                        SharedString::from(format!("{eid}-item-{idx}")),
                        choice.label,
                    )
                    .size(ControlSize::Sm)
                    .variant(if is_active {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .disabled(disabled || readonly || choice.disabled)
                    .on_click(move |_, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                        });
                    }),
                );
            }
            card = card.child(row);
        }

        if node.props.contains_key("columns") || node.props.contains_key("rows") {
            card = card.child(render_data_table_static(node, eid));
        }

        if let Some(metric) = prop_f64(node, "value")
            && !self.inputs.contains_key(state_key)
        {
            card = card.child(
                Statistic::new(
                    SharedString::from(format!("{eid}-stat")),
                    non_empty_or(&best_label(node), "Value"),
                    metric,
                )
                .decimals(1),
            );
        }

        if let Some(cancel_label) = prop_str(node, "cancelLabel") {
            let v = view.clone();
            let nid = node.id.clone();
            let ntype = node.node_type.clone();
            card = card.footer(
                Button::new(SharedString::from(format!("{eid}-cancel")), cancel_label)
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(move |_, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "ely:action", json!("cancel"), cx);
                        });
                    }),
            );
        }

        card.into_any_element()
    }

    pub(crate) fn current_bool(&self, state_key: &str, node: &ScreenNode) -> bool {
        self.values
            .get(state_key)
            .and_then(Value::as_bool)
            .unwrap_or_else(|| prop_bool(node, "checked"))
    }

    fn current_date(&self, state_key: &str, node: &ScreenNode) -> Option<Date> {
        self.values
            .get(state_key)
            .and_then(Value::as_str)
            .and_then(|s| s.trim().parse::<Date>().ok())
            .or_else(|| prop_str(node, "value").and_then(|s| s.trim().parse::<Date>().ok()))
    }
}

fn signature_image(value: &str, cx: &App) -> Option<Arc<gpui::RenderImage>> {
    let bytes = BASE64
        .decode(value.strip_prefix("data:image/png;base64,")?)
        .ok()?;
    Image::from_bytes(ImageFormat::Png, bytes)
        .to_image_data(cx.svg_renderer())
        .ok()
}

fn signature_png(
    strokes: &[Stroke],
    size: gpui::Size<gpui::Pixels>,
    background: &str,
    cx: &App,
) -> Result<String, String> {
    if strokes.is_empty() {
        return Ok(String::new());
    }
    let mut paths = String::new();
    for stroke in strokes {
        let Some(first) = stroke.first() else {
            continue;
        };
        paths.push_str(&format!("M{} {}", f32::from(first.x), f32::from(first.y)));
        for point in &stroke[1..] {
            paths.push_str(&format!(" L{} {}", f32::from(point.x), f32::from(point.y)));
        }
    }
    if paths.is_empty() {
        return Ok(String::new());
    }
    let width = f32::from(size.width).ceil().clamp(1., 4096.) as u32;
    let height = f32::from(size.height).ceil().clamp(1., 4096.) as u32;
    let foreground = Rgba::from(cx.theme().colors.fg);
    let color = format!(
        "#{:02x}{:02x}{:02x}",
        (foreground.r * 255.).round() as u8,
        (foreground.g * 255.).round() as u8,
        (foreground.b * 255.).round() as u8
    );
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><path d=\"{paths}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2\" stroke-linecap=\"round\"/></svg>"
    );
    let image = Image::from_bytes(ImageFormat::Svg, svg.into_bytes())
        .to_image_data(cx.svg_renderer())
        .map_err(|error| format!("Signature SVG rasterization failed: {error}"))?;
    let size = image.size(0);
    let (raster_width, raster_height) = (u32::from(size.width), u32::from(size.height));
    let mut rgba = image
        .as_bytes(0)
        .ok_or_else(|| "Signature SVG rasterization returned no pixel bytes.".to_owned())?
        .to_vec();
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    if (raster_width, raster_height) != (width, height) {
        let raster = image::RgbaImage::from_raw(raster_width, raster_height, rgba)
            .ok_or_else(|| "Signature SVG pixel buffer has an invalid RGBA length.".to_owned())?;
        rgba = image::imageops::resize(
            &raster,
            width,
            height,
            image::imageops::FilterType::Triangle,
        )
        .into_raw();
    }
    if let Some(encoded) = background.strip_prefix("data:image/png;base64,") {
        let bytes = BASE64
            .decode(encoded)
            .map_err(|error| format!("Saved signature PNG base64 decode failed: {error}"))?;
        let mut restored = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
            .map_err(|error| format!("Saved signature PNG decode failed: {error}"))?
            .resize_exact(width, height, image::imageops::FilterType::Triangle)
            .to_rgba8();
        let ink = image::RgbaImage::from_raw(width, height, rgba)
            .ok_or_else(|| "Signature SVG pixel buffer has an invalid RGBA length.".to_owned())?;
        image::imageops::overlay(&mut restored, &ink, 0, 0);
        rgba = restored.into_raw();
    }
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(&rgba, width, height, ColorType::Rgba8.into())
        .map_err(|error| format!("Signature PNG encoding failed: {error}"))?;
    Ok(format!("data:image/png;base64,{}", BASE64.encode(png)))
}

fn parse_color_hsla(raw: &str, fallback: Hsla) -> Hsla {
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

impl Render for CatalogueView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let mut root = v_stack()
            .w_full()
            .gap_3()
            .debug_selector(|| "cat-screen-root".into());
        if let Some(err) = &self.last_error {
            root = root.child(
                Alert::new("catalogue-error", Severity::Danger, "Screen error").body(err.clone()),
            );
        }
        if let Some(error) = &self.validation_error {
            root = root.child(
                div()
                    .id("catalogue-validation-wrapper")
                    .debug_selector(|| "catalogue-validation".into())
                    .role(gpui::Role::Alert)
                    .aria_label("Check the form")
                    .child(
                        Alert::new("catalogue-validation", Severity::Danger, "Check the form")
                            .body(error.clone()),
                    ),
            );
        }
        if let Some(screen) = &self.screen {
            root = root.child(self.render_node(&screen.root, "cat", window, cx, &view));
        } else {
            root = root.child(Caption::new("No catalogue screen loaded."));
        }
        root
    }
}

struct InputSpec {
    key: String,
    node_id: String,
    component_type: String,
    label: String,
    placeholder: String,
    initial: String,
    masked: bool,
    multiline: bool,
    disabled: bool,
    configuration: gpui::TextInputConfiguration,
    autofocus: bool,
    max_length: Option<usize>,
    tab_index: i64,
}

fn state_key_for_node(node: &ScreenNode) -> String {
    node.id.clone()
}

fn inherited_control_disabled(node: &ScreenNode, target: &str, disabled: bool) -> Option<bool> {
    let disabled = disabled || prop_disabled(node) || prop_bool(node, "readonly");
    if node.id == target {
        return Some(disabled);
    }
    node.children
        .iter()
        .chain(node.slots.values().flatten())
        .find_map(|child| inherited_control_disabled(child, target, disabled))
}

fn is_input_contract(node: &ScreenNode) -> bool {
    matches!(
        node.node_type.as_str(),
        "input" | "forms/Input" | "basic/input" | "typography/Label"
    )
}

fn is_text_input_node(node: &ScreenNode) -> bool {
    let contract = CatalogueRegistry::global().get(&node.node_type);
    let canonical = canonical_component_type(&node.node_type, contract);
    matches!(
        node.node_type.as_str(),
        "basic/input"
            | "typography/Label"
            | "basic/clearable-input"
            | "basic/password-input"
            | "basic/textarea"
            | "basic/hotkey-input"
            | "basic/pin-input"
            | "basic/combobox"
            | "basic/signature-pad"
            | "forms/SignaturePad"
    ) || matches!(canonical.as_str(), |"forms/Input"| "forms/PasswordInput"
        | "forms/SearchInput"
        | "forms/EmailInput"
        | "forms/UrlInput"
        | "forms/MaskedInput"
        | "forms/PhoneInput"
        | "forms/NumberInput"
        | "forms/CodeInput"
        | "forms/JsonInput"
        | "forms/ExpressionInput"
        | "forms/RegexInput"
        | "forms/AutoResizeInput"
        | "forms/PinInput"
        | "forms/HotkeyInput"
        | "forms/InlineEdit"
        | "forms/Combobox"
        | "forms/PathInput")
}

pub(crate) fn canonical_component_type(
    node_type: &str,
    contract: Option<&CatalogueContract>,
) -> String {
    let core = match node_type {
        "stack" => Some("layout/Stack"),
        "input" => Some("forms/Input"),
        "button" => Some("basic/button"),
        "text" => Some("typography/Paragraph"),
        "notice" => Some("feedback/Alert"),
        "checkbox" => Some("forms/Checkbox"),
        "switch" => Some("forms/Switch"),
        "select" => Some("forms/Select"),
        _ => None,
    };
    if let Some(kind) = core {
        return kind.to_owned();
    }
    if let Some(c) = contract
        && let (Some(ch), Some(pr)) = (c.chapter.as_deref(), c.primary.as_deref())
    {
        return format!("{ch}/{pr}");
    }
    node_type.to_owned()
}

fn collect_input_specs(node: &ScreenNode, inherited: bool, out: &mut Vec<InputSpec>) {
    if prop_bool(node, "hidden") {
        return;
    }
    let disabled = inherited || prop_disabled(node);
    let readonly = prop_bool(node, "readonly");
    if is_text_input_node(node)
        && !matches!(
            prop_str(node, "type").as_deref(),
            Some("file" | "hidden" | "checkbox" | "radio" | "date")
        )
        && !prop_bool(node, "hidden")
        && !(readonly && !disabled)
    {
        out.push(InputSpec {
            key: state_key_for_node(node),
            node_id: node.id.clone(),
            component_type: node.node_type.clone(),
            label: accessible_label(node),
            placeholder: prop_str(node, "placeholder").unwrap_or_default(),
            initial: prop_str(node, "value").unwrap_or_default(),
            masked: prop_str(node, "type").as_deref() == Some("password")
                || matches!(
                    canonical_component_type(
                        &node.node_type,
                        CatalogueRegistry::global().get(&node.node_type)
                    )
                    .as_str(),
                    "basic/password-input" | "forms/PasswordInput"
                ),
            multiline: matches!(
                node.node_type.as_str(),
                "basic/textarea" | "basic/signature-pad" | "forms/SignaturePad"
            ),
            disabled,
            configuration: crate::input_settings::configuration(node),
            autofocus: prop_bool(node, "autofocus"),
            max_length: prop_str(node, "maxLength").and_then(|s| s.parse::<usize>().ok()),
            tab_index: prop_str(node, "tabIndex")
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(0),
        });
    }
    if let Some(fields) = node
        .props
        .get("fields")
        .or_else(|| {
            node.props
                .get("items")
                .filter(|_| node.node_type == "forms/InlineForm")
        })
        .and_then(Value::as_array)
    {
        for (idx, field) in fields.iter().enumerate() {
            let f_dis = disabled || field.get("disabled").and_then(Value::as_bool) == Some(true);
            let f_ro = readonly || field.get("readonly").and_then(Value::as_bool) == Some(true);
            if f_ro && !f_dis {
                continue;
            }
            let fname = field
                .get("name")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("field-{idx}"));
            out.push(InputSpec {
                key: format!("{}:field-{idx}", node.id),
                node_id: node.id.clone(),
                component_type: node.node_type.clone(),
                label: field
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or(&fname)
                    .to_owned(),
                placeholder: field
                    .get("placeholder")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                initial: field
                    .get("value")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                masked: field.get("type").and_then(Value::as_str) == Some("password"),
                multiline: false,
                disabled: f_dis,
                configuration: crate::input_settings::configuration(&ScreenNode {
                    props: field
                        .as_object()
                        .map(|props| {
                            props
                                .iter()
                                .map(|(key, value)| (key.clone(), value.clone()))
                                .collect()
                        })
                        .unwrap_or_default(),
                    ..node.clone()
                }),
                max_length: field
                    .get("maxLength")
                    .and_then(Value::as_str)
                    .and_then(|s| s.parse::<usize>().ok()),
                tab_index: field
                    .get("tabIndex")
                    .and_then(Value::as_str)
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(0),
                autofocus: field
                    .get("autofocus")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            });
        }
    }
    for child in &node.children {
        collect_input_specs(child, disabled || readonly, out);
    }
    for slot in node.slots.values() {
        for child in slot {
            collect_input_specs(child, disabled || readonly, out);
        }
    }
}

mod tables;
pub(crate) use tables::render_data_table;
use tables::render_data_table_static;

pub(crate) fn extract_choices(node: &ScreenNode) -> Vec<Choice> {
    for key in ["options", "items", "tabs"] {
        if let Some(arr) = node.props.get(key).and_then(Value::as_array) {
            let mut choices = Vec::new();
            for (idx, item) in arr.iter().enumerate() {
                if let Some(s) = item.as_str() {
                    choices.push(Choice::new(s.to_owned(), s.to_owned()));
                } else if let Some(obj) = item.as_object() {
                    let label = obj
                        .get("label")
                        .or_else(|| obj.get("title"))
                        .or_else(|| obj.get("name"))
                        .or_else(|| obj.get("value"))
                        .and_then(Value::as_str)
                        .unwrap_or("Item");
                    let value = obj
                        .get("value")
                        .or_else(|| obj.get("id"))
                        .or_else(|| obj.get("name"))
                        .or_else(|| obj.get("label"))
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("item-{idx}"));
                    let mut ch = Choice::new(value, label.to_owned());
                    if let Some(note) = obj
                        .get("text")
                        .or_else(|| obj.get("hint"))
                        .and_then(Value::as_str)
                    {
                        ch = ch.note(note.to_owned());
                    }
                    if obj.get("disabled").and_then(Value::as_bool) == Some(true) {
                        ch = ch.disabled();
                    }
                    choices.push(ch);
                }
            }
            if !choices.is_empty() {
                return choices;
            }
        }
    }
    Vec::new()
}

pub(crate) fn extract_item_objects(node: &ScreenNode) -> Vec<serde_json::Map<String, Value>> {
    for key in ["items", "rows", "entries"] {
        if let Some(arr) = node.props.get(key).and_then(Value::as_array) {
            let objs: Vec<_> = arr.iter().filter_map(|v| v.as_object().cloned()).collect();
            if !objs.is_empty() {
                return objs;
            }
        }
    }
    Vec::new()
}

#[derive(Debug, PartialEq)]
struct DescriptionListColumn {
    layout: Option<String>,
    items: Vec<serde_json::Map<String, Value>>,
}

#[derive(Debug, PartialEq)]
enum DescriptionListSource {
    TopLevel(Vec<serde_json::Map<String, Value>>),
    Columns(Vec<DescriptionListColumn>),
}

fn description_list_source(node: &ScreenNode) -> DescriptionListSource {
    let items = extract_item_objects(node);
    if !items.is_empty() {
        return DescriptionListSource::TopLevel(items);
    }
    let columns: Vec<DescriptionListColumn> = node
        .props
        .get("columns")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .filter_map(|column| {
            let items = column
                .get("items")
                .and_then(Value::as_array)?
                .iter()
                .filter_map(|item| item.as_object().cloned())
                .collect::<Vec<_>>();
            (!items.is_empty()).then(|| DescriptionListColumn {
                layout: column
                    .get("layout")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned),
                items,
            })
        })
        .collect();
    if columns.is_empty() {
        DescriptionListSource::TopLevel(Vec::new())
    } else {
        DescriptionListSource::Columns(columns)
    }
}

fn description_list(
    items: Vec<serde_json::Map<String, Value>>,
    layout: Option<&str>,
) -> DescriptionList {
    let mut list = DescriptionList::new();
    for item in items {
        let label = item
            .get("label")
            .or_else(|| item.get("title"))
            .or_else(|| item.get("key"))
            .and_then(Value::as_str)
            .unwrap_or("Field");
        let value = item
            .get("value")
            .or_else(|| item.get("text"))
            .and_then(Value::as_str)
            .unwrap_or("");
        list = list.text(label, value);
    }
    if matches!(layout, Some("stacked" | "vertical")) {
        list = list.stacked();
    }
    if layout == Some("lined") {
        list = list.lined();
    }
    list
}

pub(crate) fn prop_str(node: &ScreenNode, key: &str) -> Option<String> {
    node.props.get(key).and_then(|v| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    })
}

pub(crate) fn prop_bool(node: &ScreenNode, key: &str) -> bool {
    node.props
        .get(key)
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn omit_disabled_values(node: &ScreenNode, inherited: bool, snapshot: &mut Value) {
    let disabled = inherited || prop_disabled(node);
    if let Some(values) = snapshot.as_object_mut() {
        if disabled {
            values.remove(&node.id);
            if node.node_type == "forms/DateRangePicker" {
                values.remove(&format!("{}:end", node.id));
            }
        }
        let fields = node.props.get("fields").or_else(|| {
            node.props
                .get("items")
                .filter(|_| node.node_type == "forms/InlineForm")
        });
        if let Some(fields) = fields.and_then(Value::as_array) {
            for (index, field) in fields.iter().enumerate() {
                if disabled || field.get("disabled").and_then(Value::as_bool) == Some(true) {
                    values.remove(&format!("{}:field-{index}", node.id));
                }
            }
        }
    }
    for child in node.children.iter().chain(node.slots.values().flatten()) {
        omit_disabled_values(child, disabled, snapshot);
    }
}

fn default_submit_button(form: &ScreenNode) -> Option<&ScreenNode> {
    form.children
        .iter()
        .chain(form.slots.values().flatten())
        .find_map(|node| match node.node_type.as_str() {
            "form" | "basic/form" => None,
            "buttons/SubmitButton" => Some(node),
            kind if (matches!(kind, "button" | "basic/button") || kind.ends_with("Button"))
                && prop_str(node, "type").as_deref() == Some("submit") =>
            {
                Some(node)
            }
            _ => default_submit_button(node),
        })
}

pub(crate) fn prop_disabled(node: &ScreenNode) -> bool {
    prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled")
}

fn data_tone(raw: Option<&str>) -> Tone {
    match raw.unwrap_or_default() {
        "accent" => Tone::Accent,
        "info" => Tone::Info,
        "success" => Tone::Success,
        "warning" => Tone::Warning,
        "danger" | "error" => Tone::Danger,
        _ => Tone::Neutral,
    }
}

pub(crate) fn prop_f64(node: &ScreenNode, key: &str) -> Option<f64> {
    node.props.get(key).and_then(value_to_f64)
}

pub(crate) fn value_to_f64(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64().filter(|f| f.is_finite()),
        Value::String(s) => s
            .trim()
            .trim_start_matches('$')
            .trim_end_matches('%')
            .replace(',', "")
            .parse::<f64>()
            .ok()
            .filter(|f| f.is_finite()),
        _ => None,
    }
}

pub(crate) fn extract_grouped_choices(node: &ScreenNode) -> Vec<Choice> {
    let direct = extract_choices(node);
    if !direct.is_empty() {
        return direct;
    }
    let mut out = Vec::new();
    if let Some(groups) = node.props.get("groups").and_then(Value::as_array) {
        for g in groups {
            if let Some(items) = g.get("items").and_then(Value::as_array) {
                for (idx, item) in items.iter().enumerate() {
                    let label = item
                        .get("label")
                        .or_else(|| item.get("value"))
                        .and_then(Value::as_str)
                        .unwrap_or("Item");
                    let value = item
                        .get("value")
                        .or_else(|| item.get("label"))
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| format!("g-{idx}"));
                    out.push(Choice::new(value, label.to_owned()));
                }
            }
        }
    }
    out
}

pub(crate) fn parse_tree_nodes(items: &[Value]) -> Vec<TreeNode> {
    items
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let label = item
                .get("label")
                .or_else(|| item.get("title"))
                .and_then(Value::as_str)
                .unwrap_or("Node");
            let key = item
                .get("value")
                .or_else(|| item.get("id"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("node-{idx}"));
            let mut node = TreeNode::new(key, label.to_owned());
            if let Some(children) = item.get("children").and_then(Value::as_array) {
                node = node.children(parse_tree_nodes(children));
            }
            node
        })
        .collect()
}

mod advanced;
pub mod host;
mod charts;
pub(crate) mod native;
pub(crate) use charts::render_ely_chart;

pub(crate) fn best_title(node: &ScreenNode) -> String {
    prop_str(node, "title")
        .or_else(|| prop_str(node, "label"))
        .or_else(|| prop_str(node, "name"))
        .unwrap_or_default()
}

pub(crate) fn best_label(node: &ScreenNode) -> String {
    prop_str(node, "label")
        .or_else(|| prop_str(node, "ariaLabel"))
        .or_else(|| prop_str(node, "title"))
        .or_else(|| prop_str(node, "text"))
        .or_else(|| prop_str(node, "name"))
        .unwrap_or_default()
}

pub(crate) fn best_body(node: &ScreenNode) -> Option<String> {
    prop_str(node, "text")
        .or_else(|| prop_str(node, "content"))
        .or_else(|| prop_str(node, "body"))
        .or_else(|| prop_str(node, "message"))
        .or_else(|| prop_str(node, "description"))
}

/// The typography contracts use `value`; older catalogue content may use a text/body/title form.
fn typography_text(node: &ScreenNode) -> String {
    prop_str(node, "value")
        .or_else(|| best_body(node))
        .unwrap_or_else(|| best_title(node))
}

fn emoji_size(size: Option<&str>) -> TextSize {
    match size {
        Some("xs") => TextSize::Xs,
        Some("sm") => TextSize::Sm,
        Some("md") => TextSize::Md,
        Some("xl") => TextSize::Xl,
        Some("xxl") => TextSize::Xxl,
        _ => TextSize::Lg,
    }
}

fn render_kbd(node: &ScreenNode) -> AnyElement {
    if let Some(keycaps) = node.props.get("keycaps").and_then(Value::as_array) {
        return v_stack()
            .gap_2()
            .children(keycaps.iter().enumerate().map(|(index, keycap)| {
                let keys = keycap
                    .get("keys")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                let label = keycap
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                div()
                    .debug_selector({
                        let selector = format!("typography-kbd-{}-{index}-{label}", node.id);
                        move || selector
                    })
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .gap_0p5()
                            .children(keys.iter().filter_map(Value::as_str).map(Kbd::literal)),
                    )
                    .child(Caption::new(label))
            }))
            .into_any_element();
    }
    h_stack()
        .gap_2()
        .items_center()
        .child(Label::new(non_empty_or(&best_label(node), "Key")))
        .child(Kbd::literal(prop_str(node, "value").unwrap_or_default()))
        .into_any_element()
}

fn render_kbd_combo(node: &ScreenNode) -> AnyElement {
    if let Some(combos) = node.props.get("keyCombos").and_then(Value::as_array) {
        return v_stack().gap_2().children(combos.iter().enumerate().map(|(index, combo)| {
            let label = combo.get("label").and_then(Value::as_str).unwrap_or_default();
            div().debug_selector({ let selector = format!("typography-kbd-combo-{}-{index}-{label}", node.id); move || selector })
                .w_full().min_w_0().flex().flex_wrap().gap_2().items_center()
                .child(div().flex().flex_wrap().gap_2().children(
                    combo.get("groups").and_then(Value::as_array).into_iter().flatten().enumerate().map(|(group_index, group)| {
                        let keys = group.get("keys").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
                        div().debug_selector({ let selector = format!("typography-kbd-combo-{}-{index}-{label}-group-{group_index}", node.id); move || selector })
                            .flex().gap_0p5().children(keys.map(Kbd::literal))
                    })
                ))
                .child(div().debug_selector({ let selector = format!("typography-kbd-combo-{}-{index}-caption", node.id); move || selector })
                    .min_w_0().max_w_full().child(Caption::new(label).min_w_0().max_w_full()))
        })).into_any_element();
    }
    let source = [prop_str(node, "value"), prop_str(node, "key")]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    h_stack()
        .gap_2()
        .items_center()
        .child(Label::new(non_empty_or(&best_label(node), "Key")))
        .child(KbdCombo::literal(source))
        .into_any_element()
}

fn render_latex(expr: &str) -> AnyElement {
    match Latex::parse(expr) {
        Ok(math) => math.into_any_element(),
        Err(_) => Code::new(expr).into_any_element(),
    }
}

fn typography_label(node: &ScreenNode) -> String {
    prop_str(node, "value").unwrap_or_else(|| best_label(node))
}

/// Headings accept either one `value`/`level` pair or a declared series of heading objects.
fn typography_headings(node: &ScreenNode) -> Vec<(u8, String)> {
    node.props
        .get("headings")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .filter_map(|heading| {
            let text = heading.get("value").and_then(Value::as_str)?.to_owned();
            Some((typography_heading_level(heading.get("level")), text))
        })
        .collect()
}

fn typography_heading_level(value: Option<&Value>) -> u8 {
    value
        .and_then(value_to_f64)
        .filter(|level| level.fract() == 0.0 && (1.0..=6.0).contains(level))
        .map(|level| level as u8)
        .unwrap_or(2)
}

pub(crate) fn non_empty_or(s: &str, fallback: &str) -> String {
    if s.trim().is_empty() {
        fallback.to_owned()
    } else {
        s.to_owned()
    }
}

#[cfg(test)]
mod regression_tests {
    use super::*;

    use ely_gpui_component::init_for_tests;
    use gpui::{AppContext, TestAppContext, point, px, size};

    #[test]
    fn description_list_reads_column_items_when_top_level_items_are_absent() {
        let node: ScreenNode = serde_json::from_value(json!({
            "id": "details", "type": "data/DescriptionList",
            "props": { "columns": [
                { "layout": "stacked", "items": [{ "label": "Owner", "value": "Ada" }] },
                { "layout": "lined", "items": [{ "label": "Status", "value": "Ready" }] }
            ] }
        }))
        .unwrap();

        let DescriptionListSource::Columns(columns) = description_list_source(&node) else {
            panic!("columns must supply the description-list data");
        };
        assert_eq!(columns.len(), 2);
        assert_eq!(columns[0].layout.as_deref(), Some("stacked"));
        assert_eq!(columns[0].items[0]["value"], json!("Ada"));
        assert_eq!(columns[1].layout.as_deref(), Some("lined"));
        assert_eq!(columns[1].items[0]["label"], json!("Status"));
    }

    #[test]
    fn description_list_keeps_top_level_items_ahead_of_columns() {
        let node: ScreenNode = serde_json::from_value(json!({
            "id": "details", "type": "data/DescriptionList",
            "props": {
                "items": [{ "label": "Top level", "value": "Preferred" }],
                "columns": [{ "items": [{ "label": "Column", "value": "Ignored" }] }]
            }
        }))
        .unwrap();

        let DescriptionListSource::TopLevel(items) = description_list_source(&node) else {
            panic!("top-level items must retain precedence");
        };
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["label"], json!("Top level"));
        assert_eq!(items[0]["value"], json!("Preferred"));
    }

    #[test]
    fn typography_value_uses_contract_value_before_legacy_text_forms() {
        let with_value: ScreenNode = serde_json::from_value(json!({
            "id": "paragraph", "type": "typography/Paragraph",
            "props": { "value": "contract value", "text": "legacy text", "title": "legacy title" }
        }))
        .unwrap();
        let with_body: ScreenNode = serde_json::from_value(json!({
            "id": "caption", "type": "typography/Caption",
            "props": { "body": "legacy body", "title": "legacy title" }
        }))
        .unwrap();
        let with_title: ScreenNode = serde_json::from_value(json!({
            "id": "title", "type": "typography/Title",
            "props": { "title": "legacy title" }
        }))
        .unwrap();
        let label: ScreenNode = serde_json::from_value(json!({
            "id": "label", "type": "typography/Label",
            "props": { "label": "legacy label", "text": "unrelated text" }
        }))
        .unwrap();

        assert_eq!(typography_text(&with_value), "contract value");
        assert_eq!(typography_text(&with_body), "legacy body");
        assert_eq!(typography_text(&with_title), "legacy title");
        assert_eq!(typography_label(&label), "legacy label");
    }

    #[test]
    fn typography_headings_keep_declared_values_and_levels() {
        let node: ScreenNode = serde_json::from_value(json!({
            "id": "headings", "type": "typography/Heading",
            "props": {
                "headings": [
                    { "level": 1, "value": "First" },
                    { "level": 6, "value": "Last" },
                    { "level": 9, "value": "Safe default" },
                    { "level": 3 }
                ]
            }
        }))
        .unwrap();

        assert_eq!(
            typography_headings(&node),
            vec![
                (1, "First".to_owned()),
                (6, "Last".to_owned()),
                (2, "Safe default".to_owned()),
            ]
        );
        assert_eq!(typography_heading_level(Some(&json!(4))), 4);
        assert_eq!(typography_heading_level(Some(&json!(0))), 2);
    }

    fn input_screen(kind: &str, input_type: &str) -> Screen {
        serde_json::from_value(json!({
            "version":"1", "id":"reload-test",
            "root":{"id":"root", "type":"region", "children":[{
                "id":"field", "type":kind,
                "props":{"name":"shared","label":"Secret","value":"secret", "type":input_type}
            }]}
        }))
        .unwrap()
    }

    #[gpui::test]
    fn reloading_an_existing_input_applies_password_masking(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(input_screen("input", "text"), window, cx)
                    .unwrap();
                assert!(!view.inputs["field"].read(cx).is_masked());
                view.load_screen(input_screen("input", "password"), window, cx)
                    .unwrap();
                assert!(view.inputs["field"].read(cx).is_masked());
            })
        });
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    }
    #[gpui::test]
    fn maximum_length_updates_the_editor_and_submitted_value(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                let mut screen = input_screen("forms/Input", "text");
                screen.root.children[0]
                    .props
                    .insert("maxLength".into(), json!("3"));
                view.load_screen(screen.clone(), window, cx).unwrap();
                view.set_text("field", "abcdef", cx);
                assert_eq!(view.value("field"), Some(&json!("abc")));
                assert_eq!(view.inputs["field"].read(cx).text(), "abc");
                view.set_text("field", "😀ab", cx);
                assert_eq!(view.inputs["field"].read(cx).text(), "😀a");
                assert_eq!(view.value("field"), Some(&json!("😀a")));
                let editor = view.inputs["field"].entity_id();
                screen.root.children[0]
                    .props
                    .insert("maxLength".into(), json!("8"));
                view.load_screen(screen, window, cx).unwrap();
                assert_eq!(view.inputs["field"].entity_id(), editor);
                view.set_text("field", "abcdef", cx);
                assert_eq!(view.inputs["field"].read(cx).text(), "abcdef");
            })
        });
    }

    #[gpui::test]
    fn input_examples_create_independent_editors_with_repeated_names(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| view.update(cx, |view, cx| {
            let screen = serde_json::from_value(json!({"version":"1","id":"examples","root":{"id":"samples","type":"forms/Input","props":{"name":"same","examples":[{"value":"a"},{"value":"b"}]}}})).unwrap();
            view.load_screen(screen, window, cx).unwrap();
            view.set_text("samples-example-0", "edited", cx);
            let fields = runtime::successful_controls(&view.screen().unwrap().root, view.values());
            assert_eq!(fields["same"], vec![json!("edited"),json!("b")]);
        }));
    }

    #[gpui::test]
    fn standalone_input_return_does_not_submit_a_nonexistent_form(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(input_screen("forms/EmailInput", "email"), window, cx)
                    .unwrap();
                view.inputs["field"].update(cx, |_, cx| cx.emit(InputEvent::Submit));
            })
        });
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert!(view.last_error().is_none());
            assert!(!view.events().iter().any(|event| event.event == "submit"));
        });
    }

    #[gpui::test]
    fn invalid_form_submission_retains_values_and_reports_validation(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| view.update(cx, |view, cx| {
            let screen = serde_json::from_value(json!({"version":"1","id":"validation","root":{"id":"form","type":"form","children":[{"id":"email","type":"forms/EmailInput","props":{"name":"email","value":"invalid"}}]}})).unwrap();
            view.load_screen(screen, window, cx).unwrap();
            view.submit("form", cx);
            assert!(view.validation_error().unwrap().contains("email"));
            assert!(view.last_error().is_none());
            assert_eq!(view.value("email"), Some(&json!("invalid")));
            assert!(view.actions.is_empty());
            view.set_text("email", "ada@example.com", cx);
            view.submit("form", cx);
            assert!(view.validation_error().is_none());
        }));
    }

    #[gpui::test]
    fn negative_tab_index_remains_outside_keyboard_traversal(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, cx| view.update(cx, |view, cx| {
            let screen = serde_json::from_value(json!({"version":"1","id":"focus","root":{"id":"root","type":"layout/Stack","children":[
                {"id":"first","type":"forms/Input","props":{"value":"a"}},
                {"id":"skip","type":"forms/Input","props":{"value":"b","tabIndex":"-1"}},
                {"id":"last","type":"forms/Input","props":{"value":"c"}}
            ]}})).unwrap();
            view.load_screen(screen, window, cx).unwrap();
            window.focus(&view.inputs["first"].read(cx).focus_handle(cx), cx);
        }));
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            window.focus_next(cx);
            assert!(
                view.read(cx).inputs["last"]
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window)
            );
        });
    }

    #[test]
    fn accept_filters_extension_and_mime_without_changing_selection() {
        use std::path::Path;
        assert!(accepted_file(Path::new("photo.JPG"), "image/*,.pdf"));
        assert!(accepted_file(Path::new("report.pdf"), "image/*,.pdf"));
        assert!(!accepted_file(Path::new("report.exe"), "image/*,.pdf"));
    }

    #[gpui::test]
    fn signature_png_rasterizes_a_measured_stroke_with_the_native_renderer(
        cx: &mut TestAppContext,
    ) {
        cx.update(init_for_tests);
        cx.update(|cx| {
            let png = signature_png(
                &[vec![point(px(12.0), px(18.0)), point(px(370.0), px(142.0))]],
                size(px(390.0), px(160.0)),
                "",
                cx,
            )
            .expect("a measured signature SVG rasterizes and encodes");
            let bytes = BASE64
                .decode(png.strip_prefix("data:image/png;base64,").unwrap())
                .expect("encoded signature PNG");
            let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
                .expect("signature PNG decodes");
            assert_eq!(image.width(), 390);
            assert_eq!(image.height(), 160);
        });
    }
}

pub(crate) fn accepted_file(path: &std::path::Path, accept: &str) -> bool {
    if accept.trim().is_empty() {
        return true;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    accept.split(',').map(str::trim).any(|kind| {
        let kind = kind.to_ascii_lowercase();
        if let Some(suffix) = kind.strip_prefix('.') {
            return ext == suffix;
        }
        let guessed = mime_guess::from_ext(&ext).first_or_octet_stream();
        let mime = guessed.essence_str();
        kind == "*/*"
            || kind == mime
            || kind
                .strip_suffix("/*")
                .is_some_and(|prefix| mime.starts_with(&format!("{prefix}/")))
    })
}

fn accessible_label(node: &ScreenNode) -> String {
    prop_str(node, "ariaLabel")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| non_empty_or(&best_label(node), "Input"))
}

fn expand_input_examples(node: &mut ScreenNode) {
    if node.node_type == "forms/Input" {
        if let Some(examples) = node
            .props
            .get("examples")
            .and_then(Value::as_array)
            .filter(|e| !e.is_empty())
            .cloned()
        {
            let name = node.props.get("name").cloned();
            for (index, example) in examples.into_iter().enumerate() {
                if let Some(props) = example.as_object() {
                    let mut child = node.clone();
                    child.id = format!("{}-example-{index}", node.id);
                    child.props = props.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                    if let Some(name) = &name {
                        child.props.insert("name".into(), name.clone());
                    }
                    child.children.clear();
                    child.slots.clear();
                    node.children.push(child);
                }
            }
            node.node_type = "layout/Stack".into();
            node.props.clear();
            node.event = None;
            node.events.clear();
        }
    }
    for child in node
        .children
        .iter_mut()
        .chain(node.slots.values_mut().flatten())
    {
        expand_input_examples(child);
    }
}

mod actions;
mod choices;
mod collections;
mod data_controls;
mod fields;
mod inputs;
mod navigation;
mod typography;
mod widgets;
