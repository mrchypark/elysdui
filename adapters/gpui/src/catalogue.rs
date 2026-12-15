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
        PathInput,
        PinInput, Radio, RadioGroup, RangeSlider, Rating, SearchInput, Select, SignaturePad,
        Slider, Stepper, Stroke, Switch, TagInput, TextInput,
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
                let contracts: Vec<CatalogueContract> =
                    serde_json::from_str(include_str!("core_contracts.json"))
                        .expect("valid semantic core contracts");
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
            self.pending_actions.retain(|target, _| runtime::find_node(region, target).is_none());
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
        detail.entry("action").or_insert_with(|| json!(value.as_str().unwrap_or(event)));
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
        if let Some(node) = self.screen.as_ref().and_then(|s| runtime::find_node(&s.root, node_id))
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
        self.locked_keys.extend(specs.iter().filter(|s| s.disabled).map(|s| s.key.clone()));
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
                            let target = this.screen.as_ref()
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
        let disabled = prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled");
        let readonly = prop_bool(node, "readonly");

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
        let el: AnyElement = match kind {
            "input" | "forms/Input" | "basic/input"
                if prop_str(node, "type").as_deref() == Some("hidden") =>
            {
                div().into_any_element()
            }
            "input" | "forms/Input" | "basic/input"
                if prop_str(node, "type").as_deref() == Some("file") =>
            {
                let disabled = disabled || readonly;
                let multiple = prop_bool(node, "multiple");
                let accept = prop_str(node, "accept").unwrap_or_default();
                let v = view.clone();
                let key = state_key.clone();
                let ntype = node.node_type.clone();
                let picker_accept = accept.clone();
                let custom_picker = self.file_picker.clone();
                let capture = prop_str(node, "capture");
                let picker = Button::new(
                    SharedString::from(format!("{eid}-browse")),
                    non_empty_or(&best_label(node), "Choose files"),
                )
                .debug_selector(|| "file-input-browse".into())
                .disabled(disabled)
                .on_click(move |_, window, cx| {
                    if disabled {
                        return;
                    }
                    let selected = if let Some(picker) = &custom_picker {
                        picker(
                            FilePickerRequest {
                                accept: picker_accept.clone(),
                                capture: capture.clone(),
                                multiple,
                            },
                            cx,
                        )
                    } else if capture.is_some() {
                        gpui::Task::ready(Err("This host has no media capture picker.".into()))
                    } else {
                        let receiver = cx.prompt_for_paths(gpui::PathPromptOptions {
                            files: true,
                            directories: false,
                            multiple,
                            prompt: Some("Choose files".into()),
                        });
                        cx.foreground_executor().spawn(async move {
                            receiver
                                .await
                                .map_err(|e| e.to_string())?
                                .map_err(|e| e.to_string())
                        })
                    };
                    let v = v.clone();
                    let key = key.clone();
                    let ntype = ntype.clone();
                    let accept = picker_accept.clone();
                    window
                        .spawn(cx, async move |cx| {
                            let result = selected.await;
                            let _ = cx.update(|_, cx| {
                                let _ = v.update(cx, |this, cx| match result {
                                    Ok(Some(paths)) => {
                                        let enabled = this
                                            .screen
                                            .as_ref()
                                            .and_then(|screen| {
                                                runtime::find_node(&screen.root, &key)
                                            })
                                            .is_some_and(|node| {
                                                is_input_contract(node)
                                                    && prop_str(node, "type").as_deref()
                                                        == Some("file")
                                                    && !prop_bool(node, "disabled")
                                                    && !prop_bool(node, "readonly")
                                            });
                                        if enabled {
                                            this.select_files(
                                                &key, &ntype, paths, multiple, &accept, cx,
                                            );
                                        }
                                    }
                                    Ok(None) => {}
                                    Err(error) => {
                                        this.last_error = Some(error);
                                        cx.notify();
                                    }
                                });
                            });
                        })
                        .detach();
                });
                let v = view.clone();
                let key = state_key.clone();
                let ntype = node.node_type.clone();
                let mut zone = DropZone::new(eid)
                    .hint("Drop files here")
                    .disabled(disabled);
                if multiple {
                    zone = zone.multiple();
                }
                v_stack()
                    .w_full()
                    .gap_2()
                    .child(picker)
                    .child(zone.on_drop(move |paths, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.select_files(&key, &ntype, paths, multiple, &accept, cx)
                        });
                    }))
                    .into_any_element()
            }
            "input" | "forms/Input" | "basic/input"
                if prop_str(node, "type").as_deref() == Some("radio") =>
            {
                let v = view.clone();
                let key = state_key.clone();
                let ntype = node.node_type.clone();
                Radio::new(eid, self.current_bool(&state_key, node))
                    .label(non_empty_or(&best_label(node), "Choice"))
                    .disabled(disabled || readonly)
                    .on_select(move |_, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.uncheck_radio_peers(&key, cx);
                            this.trigger_event(&key, &ntype, "change", json!(true), cx);
                        });
                    })
                    .into_any_element()
            }
            "input" | "forms/Input" | "basic/input"
                if prop_str(node, "type").as_deref() == Some("checkbox") =>
            {
                let v = view.clone();
                let key = state_key.clone();
                let ntype = node.node_type.clone();
                Checkbox::new(eid, self.current_bool(&state_key, node))
                    .label(non_empty_or(&best_label(node), "Choice"))
                    .disabled(disabled || readonly)
                    .on_change(move |checked, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&key, &ntype, "change", json!(checked), cx);
                        });
                    })
                    .into_any_element()
            }
            "input" | "forms/Input" | "basic/input"
                if prop_str(node, "type").as_deref() == Some("date") =>
            {
                let v = view.clone();
                let key = state_key.clone();
                let ntype = node.node_type.clone();
                DatePicker::new(eid, self.current_date(&state_key, node))
                    .disabled(disabled || readonly)
                    .range(
                        prop_str(node, "min").and_then(|s| s.parse::<Date>().ok()),
                        prop_str(node, "max").and_then(|s| s.parse::<Date>().ok()),
                    )
                    .on_change(move |date, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&key, &ntype, "change", json!(date.to_string()), cx)
                        });
                    })
                    .into_any_element()
            }
            "form" | "basic/form" => {
                let mut form = Form::new(eid);
                let v = view.clone();
                let id = node.id.clone();
                form = form.on_submit(move |_, cx| {
                    let _ = v.update(cx, |this, cx| this.submit(&id, cx));
                });
                for child in &node.children {
                    form = form.child(self.render_node(child, prefix, window, cx, view));
                }
                form.into_any_element()
            }
            "region" | "basic/region" | "basic/stack" | "layout/Stack" | "layout/HStack"
            | "layout/VStack" => {
                let row = prop_bool(node, "horizontal")
                    || prop_str(node, "direction").as_deref() == Some("row")
                    || node.node_type == "layout/HStack";
                let mut stack = if row {
                    h_stack().gap_2().flex_wrap()
                } else {
                    v_stack().gap_2()
                };
                for (idx, child) in node.children.iter().enumerate() {
                    stack = stack.child(self.render_node(
                        child,
                        &format!("{prefix}-c{idx}"),
                        window,
                        cx,
                        view,
                    ));
                }
                stack.into_any_element()
            }
            "basic/grid" | "layout/SimpleGrid" | "layout/Masonry" | "dashboard/DashboardGrid" => {
                let mut grid = SimpleGrid::new(eid, px(220.), px(12.));
                for (idx, child) in node.children.iter().enumerate() {
                    grid = grid.child(self.render_node(
                        child,
                        &format!("{prefix}-g{idx}"),
                        window,
                        cx,
                        view,
                    ));
                }
                grid.into_any_element()
            }
            "basic/card" | "layout/Card" | "layout/Panel" | "layout/Section"
            | "layout/Fieldset" | "layout/Frame" | "layout/Well" => {
                let title = best_title(node);
                let mut card = Card::new();
                if !title.is_empty() {
                    let mut header = CardHeader::new(title);
                    if let Some(desc) = best_body(node) {
                        header = header.description(desc);
                    }
                    card = card.header(header);
                }
                for (idx, child) in node.children.iter().enumerate() {
                    card = card.child(self.render_node(
                        child,
                        &format!("{prefix}-card{idx}"),
                        window,
                        cx,
                        view,
                    ));
                }
                card.into_any_element()
            }
            "basic/separator" | "primitives/Divider" => Divider::horizontal().into_any_element(),
            "basic/alert"
            | "basic/toast"
            | "feedback/Alert"
            | "feedback/Banner"
            | "feedback/Callout"
            | "feedback/InlineMessage"
            | "feedback/StatusMessage"
            | "feedback/Admonition" => {
                let title = best_title(node);
                let body = best_body(node).unwrap_or_default();
                let tone = prop_str(node, "variant")
                    .or_else(|| prop_str(node, "tone"))
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let severity = match tone.as_str() {
                    "error" | "destructive" | "danger" => Severity::Danger,
                    "warning" => Severity::Warning,
                    "success" | "approved" => Severity::Success,
                    _ if prop_bool(node, "urgent") => Severity::Warning,
                    _ => Severity::Info,
                };
                if node.node_type == "feedback/Banner" {
                    Banner::new(eid, severity, if body.is_empty() { title } else { body })
                        .into_any_element()
                } else if matches!(
                    node.node_type.as_str(),
                    "feedback/Callout" | "feedback/Admonition"
                ) {
                    Callout::new(severity)
                        .title(if title.is_empty() {
                            "Note".into()
                        } else {
                            title
                        })
                        .child(Paragraph::new(body))
                        .into_any_element()
                } else {
                    let mut alert = Alert::new(
                        eid,
                        severity,
                        if title.is_empty() {
                            "Notice".into()
                        } else {
                            title
                        },
                    );
                    if !body.is_empty() {
                        alert = alert.body(body);
                    }
                    alert.into_any_element()
                }
            }
            "basic/empty-state"
            | "feedback/EmptyState"
            | "feedback/ErrorView"
            | "feedback/ResultView" => {
                let title = non_empty_or(&best_title(node), "Empty");
                let mut es = EmptyState::new(eid, IconName::Inbox, title);
                let desc = prop_str(node, "description").filter(|s| !s.is_empty());
                let body = best_body(node).filter(|s| !s.is_empty());
                let combined = match (desc, body) {
                    (Some(d), Some(b)) if d != b => Some(format!("{d}\n{b}")),
                    (Some(d), _) => Some(d),
                    (None, b) => b,
                };
                if let Some(text) = combined {
                    es = es.body(text);
                }
                es.into_any_element()
            }
            "data/Avatar" | "data/AvatarUpload" => {
                let rows = node
                    .props
                    .get("avatarRows")
                    .and_then(Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(Value::as_array)
                            .cloned()
                            .collect::<Vec<_>>()
                    })
                    .or_else(|| {
                        node.props
                            .get("avatars")
                            .and_then(Value::as_array)
                            .cloned()
                            .map(|items| vec![items])
                    })
                    .unwrap_or_default();
                let mut collection = v_stack().w_full().gap_3();
                for (row_ix, row) in rows.iter().enumerate() {
                    let mut rendered_row = h_stack().flex_wrap().gap_3();
                    for (item_ix, item) in row.iter().enumerate() {
                        let Some(item) = item.as_object() else {
                            continue;
                        };
                        let label = item
                            .get("label")
                            .or_else(|| item.get("initials"))
                            .and_then(Value::as_str)
                            .filter(|value| !value.is_empty())
                            .unwrap_or("Avatar");
                        let size = match item.get("size").and_then(Value::as_str) {
                            Some("xs") => AvatarSize::Xs,
                            Some("sm") => AvatarSize::Sm,
                            Some("lg") => AvatarSize::Lg,
                            Some("xl") => AvatarSize::Xl,
                            _ => AvatarSize::Md,
                        };
                        let mut avatar = Avatar::new(
                            SharedString::from(format!("{eid}-avatar-{row_ix}-{item_ix}")),
                            label.to_owned(),
                        )
                        .size(size);
                        if let Some(image) = item.get("imageURL").and_then(Value::as_str) {
                            avatar = avatar.image(image.to_owned());
                        } else if item.get("icon").and_then(Value::as_str).is_some() {
                            avatar = avatar.icon(IconName::CircleDot);
                        }
                        avatar = match item.get("presence").and_then(Value::as_str) {
                            Some("online") => avatar.presence(Presence::Online),
                            Some("away") => avatar.presence(Presence::Away),
                            Some("busy") => avatar.presence(Presence::Busy),
                            Some("offline") => avatar.presence(Presence::Offline),
                            _ => avatar,
                        };
                        let mut entry = v_stack().items_center().gap_1().child(
                            div()
                                .debug_selector({
                                    let selector =
                                        format!("cat-avatar-{}-{row_ix}-{item_ix}", node.id);
                                    move || selector.clone()
                                })
                                .child(avatar),
                        );
                        if let Some(caption) = item.get("caption").and_then(Value::as_str) {
                            entry = entry.child(Label::new(caption.to_owned()));
                        }
                        rendered_row = rendered_row.child(entry);
                    }
                    collection = collection.child(rendered_row);
                }
                if rows.is_empty() {
                    Avatar::new(eid, non_empty_or(&best_label(node), "Avatar")).into_any_element()
                } else {
                    collection.into_any_element()
                }
            }
            "data/AvatarGroup" => {
                let groups = node.props.get("groups").and_then(Value::as_array).cloned().unwrap_or_else(|| {
                    vec![json!({"items": node.props.get("items").cloned().unwrap_or_else(|| json!([]))})]
                });
                let mut rendered = v_stack().w_full().gap_3();
                for (group_ix, group) in groups.iter().enumerate() {
                    let Some(group) = group.as_object() else {
                        continue;
                    };
                    let size = match group.get("size").and_then(Value::as_str) {
                        Some("xs") => AvatarSize::Xs,
                        Some("sm") => AvatarSize::Sm,
                        Some("lg") => AvatarSize::Lg,
                        Some("xl") => AvatarSize::Xl,
                        _ => AvatarSize::Md,
                    };
                    let people = group
                        .get("items")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .enumerate()
                        .filter_map(|(item_ix, item)| {
                            let item = item.as_object()?;
                            let label = item
                                .get("label")
                                .or_else(|| item.get("initials"))
                                .and_then(Value::as_str)
                                .filter(|value| !value.is_empty())
                                .unwrap_or("Avatar");
                            let mut avatar = Avatar::new(
                                SharedString::from(format!(
                                    "{eid}-avatar-group-{group_ix}-{item_ix}"
                                )),
                                label.to_owned(),
                            );
                            if let Some(image) = item.get("imageURL").and_then(Value::as_str) {
                                avatar = avatar.image(image.to_owned());
                            }
                            Some(avatar)
                        })
                        .collect::<Vec<_>>();
                    let people_len = people.len();
                    let mut row = h_stack().items_center().gap_1().child(
                        div()
                            .debug_selector({
                                let selector = format!("cat-avatar-group-{}-{group_ix}", node.id);
                                move || selector.clone()
                            })
                            .child(AvatarGroup::new(people).max(people_len.max(1)).size(size)),
                    );
                    if let Some(more) = group.get("more").and_then(Value::as_u64) {
                        row = row.child(Label::new(format!("+{more}")));
                    }
                    rendered = rendered.child(row);
                }
                if let Some(assignment) = node.props.get("assignment").and_then(Value::as_object) {
                    let person = assignment
                        .get("person")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let team = assignment.get("team").and_then(Value::as_str).unwrap_or("");
                    if !person.is_empty() || !team.is_empty() {
                        rendered = rendered.child(Paragraph::new(format!(
                            "Assigned to {person} and {team} for review."
                        )));
                    }
                }
                rendered.into_any_element()
            }
            "basic/avatar" | "data/UserChip" => {
                let name = non_empty_or(
                    prop_str(node, "name")
                        .or_else(|| prop_str(node, "label"))
                        .or_else(|| prop_str(node, "title"))
                        .as_deref()
                        .unwrap_or("User"),
                    "User",
                );
                Avatar::new(eid, name).into_any_element()
            }
            "basic/chip" => {
                Tag::new(eid, non_empty_or(&best_label(node), "Tag")).into_any_element()
            }
            "basic/badge" | "data/Badge" | "data/Tag" | "data/Chip" | "data/CountBadge"
            | "data/DotBadge" | "account/PlanBadge" => {
                if matches!(node.node_type.as_str(), "data/Tag" | "data/Chip") {
                    let rows: Vec<&[Value]> = node
                        .props
                        .get("tagRows")
                        .and_then(Value::as_array)
                        .filter(|rows| !rows.is_empty())
                        .map(|rows| {
                            rows.iter()
                                .filter_map(Value::as_array)
                                .map(Vec::as_slice)
                                .collect()
                        })
                        .unwrap_or_else(|| {
                            vec![
                                node.props
                                    .get("items")
                                    .and_then(Value::as_array)
                                    .map(Vec::as_slice)
                                    .unwrap_or(&[]),
                            ]
                        });
                    let removed = window.use_keyed_state(
                        (gpui::ElementId::from(eid.clone()), "removed-tags"),
                        cx,
                        |_, _| BTreeSet::<usize>::new(),
                    );
                    let mut tags = v_stack().gap_1();
                    let mut next_index = 0;
                    for row in rows {
                        let mut rendered_row = h_stack().flex_wrap().gap_1();
                        for item in row.iter().filter_map(Value::as_object) {
                            let ix = next_index;
                            next_index += 1;
                            if removed.read(cx).contains(&ix) {
                                continue;
                            }
                            let label = item.get("label").and_then(Value::as_str).unwrap_or("Tag");
                            let icon = item.get("icon").and_then(Value::as_str).unwrap_or("");
                            let value = item
                                .get("value")
                                .and_then(Value::as_str)
                                .unwrap_or(label)
                                .to_owned();
                            let mut tag = Tag::new(
                                SharedString::from(format!("{eid}-tag-{ix}")),
                                if icon.is_empty() {
                                    label.to_owned()
                                } else {
                                    format!("{icon} {label}")
                                },
                            )
                            .tone(data_tone(item.get("tone").and_then(Value::as_str)));
                            if item.get("removable").and_then(Value::as_bool) == Some(true)
                                && !disabled
                            {
                                let v = view.clone();
                                let key = state_key.clone();
                                let ntype = node.node_type.clone();
                                let removed = removed.clone();
                                tag = tag.on_remove(move |window, cx| {
                                    removed.update(cx, |removed, cx| {
                                        removed.insert(ix);
                                        cx.notify();
                                    });
                                    window.refresh();
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(
                                            &key,
                                            &ntype,
                                            "tag-remove",
                                            json!({"value": value}),
                                            cx,
                                        );
                                    });
                                });
                            }
                            rendered_row = rendered_row.child(
                                div()
                                    .debug_selector({
                                        let id = node.id.clone();
                                        move || format!("cat-tag-{id}-{ix}")
                                    })
                                    .child(tag),
                            );
                        }
                        tags = tags.child(rendered_row);
                    }
                    tags.into_any_element()
                } else if matches!(
                    node.node_type.as_str(),
                    "data/Badge" | "data/CountBadge" | "data/DotBadge"
                ) {
                    let mut badges = h_stack().flex_wrap().gap_1();
                    for item in node
                        .props
                        .get("items")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                    {
                        let label = item.get("label").and_then(Value::as_str).unwrap_or("Badge");
                        let mut badge = Badge::new(label)
                            .tone(data_tone(item.get("tone").and_then(Value::as_str)));
                        if item.get("dot").and_then(Value::as_bool) == Some(true) {
                            badge = badge.dot();
                        }
                        badges = badges.child(badge);
                    }
                    for item in node
                        .props
                        .get("counts")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                    {
                        let icon = item.get("icon").and_then(Value::as_str).unwrap_or("");
                        let count = item.get("count").and_then(Value::as_str).unwrap_or("");
                        let mut badge = Badge::new(format!("{icon}{count}"))
                            .tone(data_tone(item.get("tone").and_then(Value::as_str)));
                        if item.get("dot").and_then(Value::as_bool) == Some(true) {
                            badge = badge.dot();
                        }
                        badges = badges.child(badge);
                    }
                    badges.into_any_element()
                } else {
                    let label = non_empty_or(&best_label(node), "Badge");
                    let variant = prop_str(node, "variant")
                        .or_else(|| prop_str(node, "tone"))
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    let tone = match variant.as_str() {
                        "destructive" | "danger" | "error" => Tone::Danger,
                        "warning" => Tone::Warning,
                        "success" | "approved" => Tone::Success,
                        "secondary" | "outline" | "ghost" => Tone::Neutral,
                        _ => Tone::Info,
                    };
                    Badge::new(label).tone(tone).into_any_element()
                }
            }
            "basic/toast-stack" => {
                let mut col = v_stack().gap_2();
                for child in &node.children {
                    col = col.child(self.render_node(child, &eid, window, cx, view));
                }
                col.into_any_element()
            }
            "basic/button"
            | "buttons/Button"
            | "buttons/IconButton"
            | "buttons/Icon button"
            | "buttons/BackButton"
            | "buttons/CloseButton"
            | "buttons/CopyButton"
            | "buttons/MoreButton"
            | "buttons/ShareButton"
            | "buttons/SubmitButton" => {
                let grouped = node.props.get("groups").and_then(Value::as_array);
                let items = node.props.get("items").and_then(Value::as_array);
                if matches!(
                    node.node_type.as_str(),
                    "buttons/Button" | "buttons/Icon button" | "buttons/IconButton"
                ) && (grouped.is_some() || items.is_some())
                {
                    let groups: Vec<&Vec<Value>> = grouped
                        .into_iter()
                        .flatten()
                        .filter_map(|group| group.get("items").and_then(Value::as_array))
                        .collect();
                    let rows = if groups.is_empty() {
                        items.into_iter().collect()
                    } else {
                        groups
                    };
                    let mut specimens = v_stack().gap_2();
                    for (row_index, row) in rows.into_iter().enumerate() {
                        let mut row_el = h_stack().flex_wrap().gap_2();
                        for (item_index, item) in
                            row.iter().filter_map(Value::as_object).enumerate()
                        {
                            let label = item
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or("Action");
                            let value = item
                                .get("value")
                                .and_then(Value::as_str)
                                .unwrap_or(label)
                                .to_owned();
                            let variant = match item.get("buttonVariant").and_then(Value::as_str) {
                                Some("primary") => ButtonVariant::Primary,
                                Some("outline") => ButtonVariant::Outline,
                                Some("ghost") => ButtonVariant::Ghost,
                                Some("subtle") => ButtonVariant::Subtle,
                                Some("danger" | "destructive") => ButtonVariant::Danger,
                                Some("link") => ButtonVariant::Link,
                                _ => ButtonVariant::Secondary,
                            };
                            let v = view.clone();
                            let nid = node.id.clone();
                            let ntype = node.node_type.clone();
                            let mut button = Button::new(
                                SharedString::from(format!("{eid}-spec-{row_index}-{item_index}")),
                                label,
                            )
                            .variant(variant)
                            .disabled(
                                disabled
                                    || item.get("disabled").and_then(Value::as_bool) == Some(true),
                            )
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-btn-{id}-{row_index}-{item_index}")
                            });
                            if matches!(
                                node.node_type.as_str(),
                                "buttons/Icon button" | "buttons/IconButton"
                            ) {
                                let icon = item
                                    .get("icon")
                                    .and_then(Value::as_str)
                                    .and_then(|name| {
                                        IconName::ALL
                                            .iter()
                                            .copied()
                                            .find(|icon| icon.name() == name)
                                    })
                                    .unwrap_or(IconName::Circle);
                                button = button.icon(icon).size(
                                    match item.get("size").and_then(Value::as_str) {
                                        Some("icon-lg") => ControlSize::Lg,
                                        Some("icon-sm") => ControlSize::Sm,
                                        _ => ControlSize::Md,
                                    },
                                );
                            }
                            row_el = row_el.child(button.on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&nid, &ntype, "click", json!(value), cx)
                                });
                            }));
                        }
                        specimens = specimens.child(row_el);
                    }
                    return Some(specimens.into_any_element());
                }
                if matches!(
                    node.node_type.as_str(),
                    "buttons/CloseButton"
                        | "buttons/CopyButton"
                        | "buttons/MoreButton"
                        | "buttons/ShareButton"
                ) && items.is_some()
                {
                    let mut row = h_stack().flex_wrap().gap_2();
                    for (index, item) in items
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                        .enumerate()
                    {
                        let label = item
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Action");
                        let value = item
                            .get("value")
                            .cloned()
                            .unwrap_or_else(|| Value::String(label.to_owned()));
                        let clipboard_text = value.as_str().unwrap_or(label).to_owned();
                        let is_copy = node.node_type == "buttons/CopyButton";
                        let action = (if is_copy { "copy" } else { "click" }).to_owned();
                        let v = view.clone();
                        let nid = node.id.clone();
                        let ntype = node.node_type.clone();
                        row = row.child(Button::new(SharedString::from(format!("{eid}-item-{index}")), label)
                            .variant(ButtonVariant::Ghost)
                            .disabled(disabled || item.get("disabled").and_then(Value::as_bool) == Some(true))
                            .debug_selector({ let id = node.id.clone(); move || format!("cat-btn-{id}-{index}") })
                            .on_click(move |_, _, cx| {
                                if is_copy {
                                    cx.write_to_clipboard(ClipboardItem::new_string(clipboard_text.clone()));
                                }
                                let payload = json!({"action": action.clone(), "value": value.clone()});
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&nid, &ntype, "ely:action", payload, cx);
                                    if is_copy {
                                        this.trigger_event(
                                            &nid,
                                            &ntype,
                                            "ely:change",
                                            json!({"name": "copy", "value": value.clone(), "copied": true}),
                                            cx,
                                        );
                                    }
                                });
                            }));
                    }
                    return Some(row.into_any_element());
                }
                let label = non_empty_or(&best_label(node), "Action");
                let variant = match prop_str(node, "buttonVariant")
                    .or_else(|| prop_str(node, "variant"))
                    .as_deref()
                {
                    Some("primary") => ButtonVariant::Primary,
                    Some("outline") => ButtonVariant::Outline,
                    Some("ghost") => ButtonVariant::Ghost,
                    Some("destructive") => ButtonVariant::Danger,
                    _ => ButtonVariant::Secondary,
                };
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                let action_val = prop_str(node, "value")
                    .or_else(|| prop_str(node, "action"))
                    .unwrap_or_else(|| label.clone());
                Button::new(eid, label)
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-btn-{id}")
                    })
                    .variant(variant)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "click", json!(action_val), cx);
                            let button_type = this
                                .screen
                                .as_ref()
                                .and_then(|s| runtime::find_node(&s.root, &nid))
                                .and_then(|n| prop_str(n, "type"));
                            if button_type.as_deref() == Some("submit")
                                || ntype == "buttons/SubmitButton"
                            {
                                this.submit(&nid, cx);
                            } else if button_type.as_deref() == Some("reset") {
                                if let Some(form) = this
                                    .screen
                                    .as_ref()
                                    .and_then(|s| runtime::enclosing_form(&s.root, &nid))
                                    .cloned()
                                {
                                    this.seed_node_state(&form);
                                    for (key, input) in &this.inputs {
                                        if runtime::find_node(&form, key).is_some() {
                                            let text = this
                                                .values
                                                .get(key)
                                                .and_then(Value::as_str)
                                                .unwrap_or("")
                                                .to_owned();
                                            input.update(cx, |input, cx| input.set_text(text, cx));
                                        }
                                    }
                                }
                            }
                        });
                    })
                    .into_any_element()
            }
            "basic/pin-input" | "forms/PinInput" => {
                let count = node
                    .props
                    .get("items")
                    .and_then(Value::as_array)
                    .map_or(0, Vec::len);
                let len = if count == 0 && kind == "forms/PinInput" {
                    4
                } else {
                    count
                };
                let visible_label = prop_str(node, "label").filter(|label| !label.is_empty());
                let label = non_empty_or(visible_label.as_deref().unwrap_or_default(), "PIN");
                if len == 0 {
                    return Some(
                        div()
                            .id(eid)
                            .role(gpui::Role::Group)
                            .aria_label(label)
                            .children(visible_label.map(Label::new))
                            .into_any_element(),
                    );
                }
                let initial = prop_str(node, "value").unwrap_or_default();
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let pin = PinInput::new(eid, len)
                    .label(label)
                    .initial_value(initial)
                    .required(prop_bool(node, "required"))
                    .disabled(prop_bool(node, "disabled") || prop_bool(node, "ariaDisabled"))
                    .on_change(move |code, _, cx| {
                        let val = code.to_string();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::String(val), cx);
                        });
                    })
                    .into_any_element();
                v_stack()
                    .gap(px(8.))
                    .min_w_0()
                    .max_w_full()
                    .children(visible_label.map(|label| {
                        div()
                            .debug_selector(|| "pin-visible-label".into())
                            .child(Label::new(label))
                    }))
                    .child(pin)
                    .into_any_element()
            }
            "basic/hotkey-input" | "forms/HotkeyInput" => {
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let initial = self
                    .values
                    .get(&state_key)
                    .or_else(|| node.props.get("value"))
                    .and_then(Value::as_str)
                    .and_then(|value| Keystroke::parse_with_os(value, cx.platform_info().os).ok());
                HotkeyInput::new(eid, initial)
                    .on_change(move |ks, _, cx| {
                        let val = ks.map(|k| format!("{k:?}")).unwrap_or_default();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::String(val), cx);
                        });
                    })
                    .into_any_element()
            }
            "basic/input"
            | "basic/clearable-input"
            | "basic/password-input"
            | "basic/textarea"
            | "forms/Input"
            | "forms/PasswordInput"
            | "forms/EmailInput"
            | "forms/UrlInput"
            | "forms/MaskedInput"
            | "forms/PhoneInput"
            | "forms/CodeInput"
            | "forms/JsonInput"
            | "forms/ExpressionInput"
            | "forms/RegexInput"
            | "forms/InlineEdit" => {
                self.render_text_input_node(node, &eid, &state_key, disabled, readonly, cx, view)
            }
            "forms/AutoResizeInput" => crate::catalogue_ext::remaining_aliases::render(
                "forms/TextArea",
                node,
                &eid,
                &state_key,
                self,
                window,
                cx,
                view,
            )
            .unwrap_or_else(|| {
                self.render_text_input_node(node, &eid, &state_key, disabled, readonly, cx, view)
            }),
            "basic/checkbox" | "forms/Checkbox" | "forms/CheckboxCard" => {
                let label = non_empty_or(&best_label(node), "Checkbox");
                let checked = self.current_bool(&state_key, node);
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label.clone())
                    .child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-cb-{id}")
                            })
                            .child(
                                Checkbox::new(eid, checked)
                                    .label(label)
                                    .disabled(disabled || readonly)
                                    .on_change(move |next, _, cx| {
                                        let _ = v.update(cx, |this, cx| {
                                            this.trigger_event(
                                                &sk,
                                                &ntype,
                                                "change",
                                                Value::Bool(next),
                                                cx,
                                            );
                                        });
                                    }),
                            ),
                    )
                    .into_any_element()
            }
            "basic/switch" | "forms/Switch" => {
                let label = non_empty_or(&best_label(node), "Switch");
                let checked = self.current_bool(&state_key, node);
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label.clone())
                    .child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-sw-{id}")
                            })
                            .child(
                                Switch::new(eid, checked)
                                    .label(label)
                                    .disabled(disabled || readonly)
                                    .on_change(move |next, _, cx| {
                                        let _ = v.update(cx, |this, cx| {
                                            this.trigger_event(
                                                &sk,
                                                &ntype,
                                                "change",
                                                Value::Bool(next),
                                                cx,
                                            );
                                        });
                                    }),
                            ),
                    )
                    .into_any_element()
            }
            "basic/select" | "forms/Select" | "forms/TimezoneSelect" => {
                let label = non_empty_or(&best_label(node), "Select");
                let choices = extract_choices(node);
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| choices.first().map(|c| c.value.to_string()))
                    .unwrap_or_default();
                let is_disabled = disabled || readonly || choices.is_empty();
                let safe_choices = if choices.is_empty() {
                    vec![Choice::new("", "None")]
                } else {
                    choices
                };
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label.clone())
                    .child(
                        Select::new(eid, safe_choices)
                            .label(label)
                            .selected(selected)
                            .disabled(is_disabled)
                            .on_change(move |picked, _, cx| {
                                let val = picked.to_string();
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(
                                        &sk,
                                        &ntype,
                                        "change",
                                        Value::String(val),
                                        cx,
                                    );
                                });
                            }),
                    )
                    .into_any_element()
            }
            "basic/combobox" | "forms/Combobox" => {
                let safe_choices = extract_choices(node);
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .filter(|value| safe_choices.iter().any(|choice| choice.value == *value))
                    .map(ToOwned::to_owned)
                    .or_else(|| {
                        prop_str(node, "value").filter(|value| {
                            safe_choices.iter().any(|choice| choice.value == *value)
                        })
                    })
                    .or_else(|| {
                        node.props
                            .get("options")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .find(|option| {
                                option.get("selected").and_then(Value::as_bool) == Some(true)
                            })
                            .and_then(|option| {
                                option
                                    .get("value")
                                    .or_else(|| option.get("id"))
                                    .or_else(|| option.get("name"))
                                    .or_else(|| option.get("label"))
                                    .and_then(Value::as_str)
                            })
                            .filter(|value| {
                                safe_choices.iter().any(|choice| choice.value == *value)
                            })
                            .map(ToOwned::to_owned)
                    });
                if readonly && !disabled {
                    let value = selected
                        .as_deref()
                        .and_then(|value| {
                            safe_choices
                                .iter()
                                .find(|choice| choice.value == value)
                                .map(|choice| choice.label.to_string())
                        })
                        .or_else(|| prop_str(node, "placeholder"))
                        .unwrap_or_default();
                    let colors = &cx.theme().colors;
                    let box_el = div()
                        .id(SharedString::from(format!("{eid}-ro")))
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-combobox-readonly-{id}")
                        })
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
                    FormField::new(
                        SharedString::from(format!("{eid}-field")),
                        non_empty_or(&best_label(node), "Combobox"),
                    )
                    .child(box_el)
                    .into_any_element()
                } else if let Some(input_entity) = self.inputs.get(&state_key) {
                    let v = view.clone();
                    let ntype = node.node_type.clone();
                    let sk = state_key.clone();
                    let mut combobox = Combobox::new(eid.clone(), input_entity, safe_choices);
                    if node.node_type == "forms/Autocomplete" || prop_bool(node, "free") {
                        combobox = combobox.free();
                    }
                    if let Some(selected) = selected {
                        combobox = combobox.selected(selected);
                    }
                    if !(disabled || readonly) {
                        combobox = combobox.on_change(move |picked, _, cx| {
                            let val = picked.to_string();
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&sk, &ntype, "change", Value::String(val), cx);
                            });
                        });
                    }
                    FormField::new(
                        SharedString::from(format!("{eid}-field")),
                        non_empty_or(&best_label(node), "Combobox"),
                    )
                    .child(combobox)
                    .into_any_element()
                } else {
                    Label::new(non_empty_or(&best_label(node), "Combobox")).into_any_element()
                }
            }
            "basic/multi-select" | "forms/MultiSelect" => {
                let safe_choices = extract_choices(node);
                let is_disabled = disabled || readonly || safe_choices.is_empty();
                let selected = if let Some(value) = self.values.get(&state_key) {
                    match value {
                        Value::Array(values) => values
                            .iter()
                            .filter_map(Value::as_str)
                            .map(ToOwned::to_owned)
                            .collect(),
                        Value::String(value) => vec![value.clone()],
                        _ => Vec::new(),
                    }
                } else {
                    node.props
                        .get("options")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter(|option| {
                            option.get("selected").and_then(Value::as_bool) == Some(true)
                        })
                        .filter_map(|option| {
                            option
                                .get("value")
                                .or_else(|| option.get("id"))
                                .or_else(|| option.get("name"))
                                .or_else(|| option.get("label"))
                                .and_then(Value::as_str)
                        })
                        .map(ToOwned::to_owned)
                        .collect()
                };
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                MultiSelect::new(eid, safe_choices)
                    .selected(selected)
                    .disabled(is_disabled)
                    .on_change(move |picked, _, cx| {
                        let vals: Vec<Value> = picked
                            .iter()
                            .map(|s| Value::String(s.to_string()))
                            .collect();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::Array(vals), cx);
                        });
                    })
                    .into_any_element()
            }
            "basic/radio-group" | "forms/RadioGroup" | "forms/Radio" => {
                let choices = extract_choices(node);
                let safe_choices = choices;
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| {
                        node.props
                            .get("options")
                            .and_then(Value::as_array)
                            .and_then(|options| {
                                options
                                    .iter()
                                    .find(|option| {
                                        option.get("selected").and_then(Value::as_bool)
                                            == Some(true)
                                    })
                                    .and_then(|option| option.get("value").and_then(Value::as_str))
                                    .map(ToOwned::to_owned)
                            })
                    })
                    .unwrap_or_else(|| safe_choices[0].value.to_string());
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let radio = RadioGroup::new(eid, safe_choices)
                    .selected(selected)
                    .disabled(disabled);
                if disabled || readonly {
                    radio.into_any_element()
                } else {
                    radio
                        .on_change(move |picked, _, cx| {
                            let val = picked.to_string();
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&sk, &ntype, "change", Value::String(val), cx);
                            });
                        })
                        .into_any_element()
                }
            }
            "basic/slider" | "forms/Slider" => {
                let min = prop_f64(node, "min").unwrap_or(0.0);
                let raw_max = prop_f64(node, "max").unwrap_or(100.0);
                let max = if raw_max > min { raw_max } else { min + 100.0 };
                let step = prop_f64(node, "step").filter(|s| *s > 0.0).unwrap_or(1.0);
                let current = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_f64)
                    .or_else(|| prop_f64(node, "value"))
                    .unwrap_or(min)
                    .clamp(min, max);
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let slider = Slider::new(eid, current)
                    .range(min, max)
                    .step(step)
                    .disabled(disabled || readonly)
                    .on_change(move |next, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(next), cx);
                        });
                    });
                if node.node_type == "forms/VerticalSlider" || prop_bool(node, "vertical") {
                    div()
                        .w(px(36.))
                        .h(px(160.))
                        .child(slider.vertical())
                        .into_any_element()
                } else {
                    slider.into_any_element()
                }
            }
            "basic/progress" | "motion/ProgressBar" | "data/Meter" => {
                let max = prop_f64(node, "max").filter(|m| *m > 0.0).unwrap_or(100.0);
                let val = prop_f64(node, "value").unwrap_or(0.5);
                let ratio = ((if val <= 1.0 && max == 100.0 && prop_f64(node, "max").is_none() {
                    val
                } else {
                    val / max
                }) as f32)
                    .clamp(0.0, 1.0);
                if node.node_type == "data/Meter" {
                    Meter::new(eid, non_empty_or(&best_label(node), "Meter"), ratio)
                        .into_any_element()
                } else {
                    ProgressBar::new(eid, ratio).into_any_element()
                }
            }
            "basic/breadcrumb" | "navigation/Breadcrumb" => {
                let items = extract_choices(node);
                let crumbs: Vec<Crumb> = if items.is_empty() {
                    vec![Crumb::new("home", "Home")]
                } else {
                    items
                        .into_iter()
                        .map(|c| Crumb::new(c.value, c.label))
                        .collect()
                };
                let v = view.clone();
                let ntype = node.node_type.clone();
                let nid = node.id.clone();
                Breadcrumb::new(eid, crumbs)
                    .on_select(move |_, picked, _, cx| {
                        let val = picked.to_string();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "change", Value::String(val), cx);
                        });
                    })
                    .into_any_element()
            }
            "basic/accordion" | "layout/Accordion" | "layout/Collapsible" => {
                let mut acc = Accordion::new(eid).first_open();
                let items = extract_item_objects(node);
                if items.is_empty() {
                    acc = acc.item(
                        AccordionItem::new(non_empty_or(&best_title(node), "Section"))
                            .child(Paragraph::new(best_body(node).unwrap_or_default())),
                    );
                } else {
                    for item in items {
                        let title = item
                            .get("title")
                            .or_else(|| item.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or("Section");
                        let body = item
                            .get("text")
                            .or_else(|| item.get("content"))
                            .or_else(|| item.get("body"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        acc = acc.item(AccordionItem::new(title).child(Paragraph::new(body)));
                    }
                }
                acc.into_any_element()
            }
            "basic/data-table" | "basic/table" | "tables/DataTable" | "tables/Table" => {
                render_data_table(
                    node,
                    &eid,
                    &state_key,
                    self.control_is_disabled(node, &state_key),
                    window,
                    cx,
                    view,
                )
            }
            "basic/datalist" | "basic/description-list" | "basic/dl" | "data/DescriptionList" => {
                match description_list_source(node) {
                    DescriptionListSource::TopLevel(items) => div()
                        .id(eid)
                        .w_full()
                        .child(description_list(items, None))
                        .into_any_element(),
                    DescriptionListSource::Columns(columns) => h_stack()
                        .id(eid.clone())
                        .flex_wrap()
                        .items_start()
                        .gap_4()
                        .children(columns.into_iter().enumerate().map(|(index, column)| {
                            div()
                                .id(index)
                                .flex_1()
                                .min_w(px(180.0))
                                .child(description_list(column.items, column.layout.as_deref()))
                        }))
                        .into_any_element(),
                }
            }
            "data/PropertyGrid" => {
                let mut grid = PropertyGrid::new(eid.clone()).disabled(disabled);
                for (group_ix, group) in node
                    .props
                    .get("groups")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_object)
                    .enumerate()
                {
                    let mut rendered = PropertyGroup::new(
                        group
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Properties"),
                    );
                    if group.get("collapsed").and_then(Value::as_bool) == Some(true) {
                        rendered = rendered.folded();
                    }
                    for (field_ix, field) in group
                        .get("fields")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                        .enumerate()
                    {
                        let label = field
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Value");
                        let value = field
                            .get("value")
                            .map(|value| {
                                value
                                    .as_str()
                                    .map(ToOwned::to_owned)
                                    .unwrap_or_else(|| value.to_string())
                            })
                            .unwrap_or_default();
                        let key = format!("{}:group-{group_ix}-field-{field_ix}", node.id);
                        let name = field
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        let field_disabled = disabled
                            || field.get("disabled").and_then(Value::as_bool) == Some(true);
                        let root_id = node.id.clone();
                        let editor = if field.get("switch").and_then(Value::as_bool) == Some(true) {
                            let v = view.clone();
                            let ntype = node.node_type.clone();
                            let key2 = key.clone();
                            let name2 = name.clone();
                            let root = root_id.clone();
                            Checkbox::new(SharedString::from(format!("{eid}-pg-{group_ix}-{field_ix}")), self.values.get(&key).and_then(Value::as_bool).unwrap_or_else(|| field.get("checked").and_then(Value::as_bool).unwrap_or(false)))
                                .label(label).disabled(field_disabled)
                                .on_change(move |next, _, cx| { let _=v.update(cx, |this,cx| { this.values.insert(key2.clone(), Value::Bool(next)); this.trigger_event(&root,&ntype,"ely:change",json!({"name":name2,"value":"on","checked":next,"type":"checkbox"}),cx); }); }).into_any_element()
                        } else if let Some(options) = field.get("options").and_then(Value::as_array)
                        {
                            let choices: Vec<Choice> = options
                                .iter()
                                .filter_map(Value::as_object)
                                .map(|o| {
                                    Choice::new(
                                        o.get("value").and_then(Value::as_str).unwrap_or(""),
                                        o.get("label").and_then(Value::as_str).unwrap_or(""),
                                    )
                                })
                                .collect();
                            let selected = self
                                .values
                                .get(&key)
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                                .or_else(|| {
                                    options
                                        .iter()
                                        .filter_map(Value::as_object)
                                        .find(|o| {
                                            o.get("selected").and_then(Value::as_bool) == Some(true)
                                        })
                                        .and_then(|o| o.get("value"))
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                })
                                .unwrap_or_default();
                            let v = view.clone();
                            let ntype = node.node_type.clone();
                            let key2 = key.clone();
                            let name2 = name.clone();
                            let root = root_id.clone();
                            Select::new(
                                SharedString::from(format!("{eid}-pg-{group_ix}-{field_ix}")),
                                choices,
                            )
                            .label(label)
                            .selected(selected)
                            .disabled(field_disabled)
                            .on_change(move |next, _, cx| {
                                let value = next.to_string();
                                let _ = v.update(cx, |this, cx| {
                                    this.values
                                        .insert(key2.clone(), Value::String(value.clone()));
                                    this.trigger_event(
                                        &root,
                                        &ntype,
                                        "ely:change",
                                        json!({"name":name2,"value":value,"type":"select-one"}),
                                        cx,
                                    );
                                });
                            })
                            .into_any_element()
                        } else if field.get("type").and_then(Value::as_str) == Some("number") {
                            let min = field.get("min").and_then(value_to_f64);
                            let max = field.get("max").and_then(value_to_f64);
                            let step = field
                                .get("step")
                                .and_then(value_to_f64)
                                .filter(|step| *step > 0.0);
                            let current = self
                                .values
                                .get(&key)
                                .and_then(value_to_f64)
                                .or_else(|| field.get("value").and_then(value_to_f64))
                                .unwrap_or_default();
                            let v = view.clone();
                            let ntype = node.node_type.clone();
                            let key2 = key.clone();
                            let name2 = name.clone();
                            let root = root_id.clone();
                            let mut input = NumberInput::new(
                                SharedString::from(format!("{eid}-pg-{group_ix}-{field_ix}")),
                                current,
                            )
                            .label(label)
                            .disabled(field_disabled);
                            if let Some(step) = step {
                                input = input.step(step);
                            }
                            if let (Some(min), Some(max)) = (min, max) {
                                if min <= max {
                                    input = input.range(min, max);
                                }
                            }
                            input.on_change(move |next,_,cx| { let value=next.to_string(); let _=v.update(cx,|this,cx| { this.values.insert(key2.clone(), Value::String(value.clone())); this.trigger_event(&root,&ntype,"ely:change",json!({"name":name2,"value":value,"checked":false,"type":"number"}),cx); }); }).into_any_element()
                        } else {
                            let v = view.clone();
                            let ntype = node.node_type.clone();
                            let key2 = key.clone();
                            let name2 = name.clone();
                            let root = root_id.clone();
                            PropertyGrid::text_input(
                                SharedString::from(format!("{eid}-pg-{group_ix}-{field_ix}")),
                                value,
                                label,
                                field_disabled,
                                move |next, cx| {
                                    let _=v.update(cx,|this,cx| { this.values.insert(key2.clone(), Value::String(next.clone())); this.trigger_event(&root,&ntype,"ely:change",json!({"name":name2,"value":next,"checked":false,"type":"text"}),cx); });
                                },
                                window,
                                cx,
                            )
                        };
                        rendered = rendered.row(
                            label,
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-property-{id}-{group_ix}-{field_ix}")
                                })
                                .child(editor),
                        );
                    }
                    grid = grid.group(rendered);
                }
                grid.into_any_element()
            }
            "basic/timeline" | "data/Timeline" | "data/TimelineItem" | "data/ActivityFeed" => {
                let mut tl = Timeline::new();
                let timeline_items: Vec<_> = node
                    .props
                    .get("timelines")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_object)
                    .flat_map(|timeline| {
                        timeline
                            .get("items")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                    })
                    .filter_map(Value::as_object)
                    .cloned()
                    .collect();
                for item in if timeline_items.is_empty() {
                    extract_item_objects(node)
                } else {
                    timeline_items
                } {
                    let title = item
                        .get("title")
                        .or_else(|| item.get("label"))
                        .and_then(Value::as_str)
                        .unwrap_or("Event");
                    let mut ti = TimelineItem::new(Label::new(title));
                    if let Some(time) = item
                        .get("time")
                        .or_else(|| item.get("date"))
                        .and_then(Value::as_str)
                    {
                        ti = ti.time(Caption::new(time));
                    }
                    if let Some(text) = item
                        .get("text")
                        .or_else(|| item.get("content"))
                        .or_else(|| item.get("description"))
                        .or_else(|| item.get("detail"))
                        .and_then(Value::as_str)
                    {
                        ti = ti.child(Caption::new(text));
                    }
                    ti = ti.tone(data_tone(item.get("tone").and_then(Value::as_str)));
                    tl = tl.item(ti);
                }
                div()
                    .id(eid)
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("cat-timeline-{id}")
                    })
                    .w_full()
                    .child(tl)
                    .into_any_element()
            }
            "basic/code-block"
            | "typography/Code"
            | "typography/SelectableText"
            | "typography/CopyableText" => {
                let text = best_body(node)
                    .or_else(|| prop_str(node, "code"))
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_default();
                if node.node_type == "typography/SelectableText" {
                    SelectableText::new(eid, text).into_any_element()
                } else if node.node_type == "typography/CopyableText" {
                    h_stack()
                        .gap_2()
                        .child(SelectableText::new(eid.clone(), text.clone()))
                        .child(
                            CopyButton::new(SharedString::from(format!("{eid}-copy")), text)
                                .disabled(disabled),
                        )
                        .into_any_element()
                } else {
                    Code::new(text).into_any_element()
                }
            }
            "basic/kbd" | "typography/Kbd" => render_kbd(node),
            "basic/kbd-group" | "typography/KbdCombo" => render_kbd_combo(node),
            "basic/tag-input" | "forms/TagInput" => {
                let tags = self
                    .values
                    .get(&state_key)
                    .or_else(|| node.props.get("value"))
                    .map(|value| match value {
                        Value::Array(values) => values
                            .iter()
                            .filter_map(Value::as_str)
                            .map(ToOwned::to_owned)
                            .collect(),
                        Value::String(value) => value
                            .split(',')
                            .map(str::trim)
                            .filter(|value| !value.is_empty())
                            .map(ToOwned::to_owned)
                            .collect(),
                        _ => Vec::new(),
                    })
                    .unwrap_or_default();
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let caller_label = prop_str(node, "label").unwrap_or_default();
                let visible_label = if caller_label.trim().is_empty() {
                    "Tags".to_owned()
                } else {
                    caller_label.clone()
                };
                let tag_input = TagInput::new(eid.clone(), tags)
                    .label(caller_label)
                    .placeholder(
                        prop_str(node, "placeholder").unwrap_or_else(|| "Add a tag".into()),
                    )
                    .disabled(disabled || readonly)
                    .on_change(move |next, _, cx| {
                        let vals: Vec<Value> =
                            next.iter().map(|s| Value::String(s.to_string())).collect();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::Array(vals), cx);
                        });
                    });
                FormField::new(SharedString::from(format!("{eid}-field")), visible_label)
                    .child(tag_input)
                    .into_any_element()
            }
            "basic/key-value-input" | "forms/KeyValueInput" => {
                let pairs = extract_item_objects(node)
                    .into_iter()
                    .map(|m| {
                        let k = m
                            .get("key")
                            .or_else(|| m.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        let v = m
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        (k, v)
                    })
                    .collect::<Vec<_>>();
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                KeyValueInput::new(eid, pairs)
                    .disabled(disabled)
                    .on_change(move |next, _, cx| {
                        let vals: Vec<Value> = next
                            .into_iter()
                            .map(|(k, val)| json!({"key": k, "value": val}))
                            .collect();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::Array(vals), cx);
                        });
                    })
                    .into_any_element()
            }
            "basic/calendar" | "forms/Calendar" => {
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let mut cal = Calendar::new(eid).disabled(disabled || readonly);
                if let Some(d) = self.current_date(&state_key, node) {
                    cal = cal.selected(d);
                }
                if let Some(d) = prop_str(node, "min").and_then(|s| s.trim().parse::<Date>().ok()) {
                    cal = cal.min(d);
                }
                if let Some(d) = prop_str(node, "max").and_then(|s| s.trim().parse::<Date>().ok()) {
                    cal = cal.max(d);
                }
                cal.on_pick(move |date, _, cx| {
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&sk, &ntype, "change", json!(date.to_string()), cx);
                    });
                })
                .into_any_element()
            }
            "basic/date-picker" | "forms/DatePicker" => {
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let mut dp = DatePicker::new(eid, self.current_date(&state_key, node))
                    .disabled(disabled || readonly);
                let min_d = prop_str(node, "min").and_then(|s| s.trim().parse::<Date>().ok());
                let max_d = prop_str(node, "max").and_then(|s| s.trim().parse::<Date>().ok());
                if min_d.is_some() || max_d.is_some() {
                    dp = dp.range(min_d, max_d);
                }
                dp.on_change(move |date, _, cx| {
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&sk, &ntype, "change", json!(date.to_string()), cx);
                    });
                })
                .into_any_element()
            }
            "forms/DateRangePicker" => {
                let end_key = format!("{state_key}:end");
                let start = self
                    .values
                    .get(&state_key)
                    .or_else(|| node.props.get("value"))
                    .and_then(Value::as_str)
                    .and_then(|value| value.trim().parse::<Date>().ok());
                let end = self
                    .values
                    .get(&end_key)
                    .or_else(|| node.props.get("end"))
                    .and_then(Value::as_str)
                    .and_then(|value| value.trim().parse::<Date>().ok());
                let min = prop_str(node, "min").and_then(|value| value.trim().parse().ok());
                let max = prop_str(node, "max").and_then(|value| value.trim().parse().ok());
                let disabled = disabled || readonly;
                let start_view = view.clone();
                let start_key = state_key.clone();
                let start_type = node.node_type.clone();
                let end_view = view.clone();
                let event_key = state_key.clone();
                let end_type = node.node_type.clone();
                div()
                    .w_full()
                    .min_w_0()
                    .max_w_full()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        div().flex_1().min_w(px(220.)).max_w_full().child(
                            FormField::new(SharedString::from(format!("{eid}-start")), "Start").child(
                            DatePicker::new((gpui::ElementId::from(eid.clone()), "start"), start)
                                .disabled(disabled)
                                .range(min.clone(), max.clone())
                                .on_change(move |date, _, cx| {
                                    let _ = start_view.update(cx, |this, cx| {
                                        this.trigger_event(
                                            &start_key,
                                            &start_type,
                                            "change",
                                            json!(date.to_string()),
                                            cx,
                                        );
                                    });
                                }),
                            ),
                        ),
                    )
                    .child(
                        div().flex_1().min_w(px(220.)).max_w_full().child(
                            FormField::new(SharedString::from(format!("{eid}-end")), "End").child(
                            DatePicker::new((gpui::ElementId::from(eid), "end"), end)
                                .disabled(disabled)
                                .range(min, max)
                                .on_change(move |date, _, cx| {
                                    let _ = end_view.update(cx, |this, cx| {
                                        let value = json!(date.to_string());
                                        this.values.insert(end_key.clone(), value.clone());
                                        this.push_event(CatalogueEvent {
                                            node_id: event_key.clone(),
                                            component_type: end_type.clone(),
                                            event: "change".into(),
                                            value: value.clone(),
                                        });
                                        this.dispatch_actions(
                                            &event_key,
                                            "change",
                                            &json!({"value": value, "action": "change"}),
                                            cx,
                                        );
                                        cx.notify();
                                    });
                                }),
                            ),
                        ),
                    )
                    .into_any_element()
            }
            "basic/color-picker" | "forms/ColorPicker" => {
                let raw = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_default();
                let color = parse_color_hsla(&raw, Hsla::default());
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                ColorPicker::new(eid, color)
                    .disabled(disabled || readonly)
                    .on_change(move |picked, _, cx| {
                        let rgba = Rgba::from(picked);
                        let hex = format!(
                            "#{:02x}{:02x}{:02x}",
                            (rgba.r.clamp(0.0, 1.0) * 255.0).round() as u8,
                            (rgba.g.clamp(0.0, 1.0) * 255.0).round() as u8,
                            (rgba.b.clamp(0.0, 1.0) * 255.0).round() as u8
                        );
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(hex), cx);
                        });
                    })
                    .into_any_element()
            }
            "basic/signature-pad" | "forms/SignaturePad" => {
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let value = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_default();
                let ink = signature_image(&value, cx);
                let count = window.use_keyed_state(
                    (gpui::ElementId::from(eid.clone()), "stroke-count"),
                    cx,
                    |_, _| 0usize,
                );
                if !value.starts_with("data:image/png;base64,") && *count.read(cx) != 0 {
                    count.update(cx, |count, _| *count = 0);
                }
                let shown_count = *count.read(cx);
                let typed = self.inputs.get(&state_key).cloned();
                let background = value.clone();
                let input = typed.clone();
                let mut pad = SignaturePad::new(eid, [])
                    .label(prop_str(node, "label").unwrap_or_else(|| "Signature".into()))
                    .reset_on(value.clone())
                    .occupied(!value.is_empty())
                    .disabled(disabled || readonly)
                    .on_change(move |strokes, size, _, cx| {
                        let value = match signature_png(strokes, size, &background, cx) {
                            Ok(value) => value,
                            Err(error) => {
                                let _ = v.update(cx, |this, cx| {
                                    this.validation_error = Some(error);
                                    cx.notify();
                                });
                                return;
                            }
                        };
                        count.update(cx, |count, cx| {
                            *count = if strokes.is_empty() {
                                0
                            } else {
                                count.saturating_add(strokes.len())
                            };
                            cx.notify();
                        });
                        if let Some(input) = &input {
                            input.update(cx, |input, cx| input.set_text(String::new(), cx));
                        }
                        let _ = v.update(cx, |this, cx| {
                            this.validation_error = None;
                            this.trigger_event(&sk, &ntype, "change", json!(value), cx);
                        });
                    });
                if let Some(ink) = ink {
                    pad = pad.restored_ink(ink);
                }
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when_some(prop_str(node, "label"), |root, label| {
                        root.child(Label::new(label))
                    })
                    .child(pad)
                    .child(Caption::new(format!(
                        "{shown_count} {}",
                        if shown_count == 1 {
                            "stroke"
                        } else {
                            "strokes"
                        }
                    )))
                    .when_some(typed, |root, input| {
                        root.child(
                            div()
                                .debug_selector(|| "signature-pad-typed-input".into())
                                .child(Input::new(&input)),
                        )
                    })
                    .into_any_element()
            }
            "basic/file-dropzone" | "forms/DropZone" => {
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let multiple = prop_bool(node, "multiple");
                let accept = prop_str(node, "accept").unwrap_or_default();
                let mut zone = DropZone::new(eid).disabled(disabled);
                if multiple {
                    zone = zone.multiple();
                }
                if let Some(label) = prop_str(node, "label").filter(|s| !s.is_empty()) {
                    zone = zone.label(label);
                }
                if let Some(hint) = prop_str(node, "hint")
                    .filter(|s| !s.is_empty())
                    .or_else(|| prop_str(node, "caption").filter(|s| !s.is_empty()))
                {
                    zone = zone.hint(hint);
                }
                zone.on_drop(move |paths, _, cx| {
                    let _ = v.update(cx, |this, cx| {
                        this.select_files(&sk, &ntype, paths, multiple, &accept, cx);
                    });
                })
                .into_any_element()
            }
            "basic/selectable-list" | "lists/ListBox" | "forms/ListBox" => {
                let choices = extract_choices(node);
                let safe_choices = choices;
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned);
                let v = view.clone();
                let ntype = node.node_type.clone();
                let sk = state_key.clone();
                let mut lb = ListBox::new(eid, safe_choices);
                if let Some(sel) = selected {
                    lb = lb.selected([sel]);
                }
                lb.on_change(move |picked, _, cx| {
                    let vals: Vec<Value> = picked
                        .iter()
                        .map(|s| Value::String(s.to_string()))
                        .collect();
                    let next = vals.first().cloned().unwrap_or(Value::Null);
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&sk, &ntype, "change", next, cx);
                    });
                })
                .into_any_element()
            }
            "charts/Sparkline" => {
                let pts: Vec<f32> = node
                    .props
                    .get("values")
                    .or_else(|| node.props.get("points"))
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|value| {
                        value
                            .as_f64()
                            .or_else(|| value.get("y").and_then(Value::as_f64))
                    })
                    .filter(|value| value.is_finite())
                    .map(|value| value as f32)
                    .collect();
                if pts.is_empty() {
                    Caption::new("No chart data").into_any_element()
                } else {
                    Sparkline::new(pts).into_any_element()
                }
            }
            "basic/field-label" | "forms/FormLabel" => {
                FormLabel::new(eid, non_empty_or(&best_label(node), "Label")).into_any_element()
            }
            "basic/field-description" => {
                Caption::new(best_body(node).unwrap_or_default()).into_any_element()
            }
            "basic/coordinate-display" | "maps/CoordinateDisplay" => {
                let title = non_empty_or(&best_title(node), "Coordinates");
                let value = prop_str(node, "value").unwrap_or_else(|| "0.0, 0.0".into());
                Card::new()
                    .header(CardHeader::new(title))
                    .child(
                        h_stack()
                            .gap_2()
                            .items_center()
                            .child(SelectableText::new(eid.clone(), value.clone()))
                            .child(
                                CopyButton::new(SharedString::from(format!("{eid}-copy")), value)
                                    .disabled(disabled),
                            ),
                    )
                    .into_any_element()
            }
            "basic/map-view" | "maps/MapView" => {
                let title = non_empty_or(&best_title(node), "Map");
                let center_text = node
                    .props
                    .get("center")
                    .and_then(|c| {
                        let lat = c.get("latitude").and_then(Value::as_f64)?;
                        let lon = c.get("longitude").and_then(Value::as_f64)?;
                        Some(format!("{lat:.4}, {lon:.4}"))
                    })
                    .unwrap_or_else(|| "Map view".into());
                let mut card = Card::new().header(
                    CardHeader::new(title).description(center_text).action(
                        Badge::new(prop_str(node, "mode").unwrap_or_else(|| "markers".into()))
                            .tone(Tone::Info),
                    ),
                );
                let points = node
                    .props
                    .get("points")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let mut row = h_stack().flex_wrap().gap_1();
                for (idx, pt) in points.iter().take(12).enumerate() {
                    let lbl = pt
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or("Marker")
                        .to_owned();
                    let val = pt
                        .get("value")
                        .and_then(Value::as_str)
                        .unwrap_or(&lbl)
                        .to_owned();
                    let v = view.clone();
                    let sk = state_key.clone();
                    let ntype = node.node_type.clone();
                    row = row.child(
                        Button::new(SharedString::from(format!("{eid}-pt-{idx}")), lbl)
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                                });
                            }),
                    );
                }
                card = card.child(row);
                card.into_any_element()
            }
            "basic/dialog"
            | "basic/popover"
            | "overlays/Dialog"
            | "overlays/AlertDialog"
            | "overlays/ConfirmDialog"
            | "feedback/ConfirmationCard" => {
                let title = non_empty_or(&best_title(node), "Confirm");
                let body = best_body(node).unwrap_or_default();
                let confirm_label =
                    prop_str(node, "actionLabel").unwrap_or_else(|| "Confirm".into());
                let v_ok = view.clone();
                let v_cancel = view.clone();
                let nid_ok = node.id.clone();
                let nid_cancel = node.id.clone();
                let ntype_ok = node.node_type.clone();
                let ntype_cancel = node.node_type.clone();
                let mut card = ConfirmationCard::new(eid, title)
                    .confirm(confirm_label)
                    .disabled(disabled);
                if !body.is_empty() {
                    card = card.body(body);
                }
                if node.node_type == "overlays/AlertDialog" {
                    card = card.destructive();
                }
                card.on_confirm(move |_, cx| {
                    let _ = v_ok.update(cx, |this, cx| {
                        this.trigger_event(&nid_ok, &ntype_ok, "ely:action", json!("confirm"), cx);
                    });
                })
                .on_cancel(move |_, cx| {
                    let _ = v_cancel.update(cx, |this, cx| {
                        this.trigger_event(
                            &nid_cancel,
                            &ntype_cancel,
                            "ely:action",
                            json!("cancel"),
                            cx,
                        );
                    });
                })
                .into_any_element()
            }
            "basic/menu" | "menus/Menu" | "menus/DropdownMenu" | "menus/ContextMenu"
            | "menus/OverflowMenu" => crate::catalogue_ext::native_menus::render(
                kind, node, &eid, &state_key, self, window, cx, view,
            )?,
            "forms/NumberInput" => {
                let label = non_empty_or(&best_label(node), "Number");
                let min = prop_f64(node, "min").unwrap_or(-1_000_000.0);
                let raw_max = prop_f64(node, "max").unwrap_or(1_000_000.0);
                let max = if raw_max >= min { raw_max } else { min };
                let step = prop_f64(node, "step").filter(|s| *s > 0.0).unwrap_or(1.0);
                let val = self
                    .values
                    .get(&state_key)
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "value"))
                    .unwrap_or(min.max(0.0))
                    .clamp(min, max);
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label)
                    .child(
                        NumberInput::new(eid, val)
                            .range(min, max)
                            .step(step)
                            .disabled(disabled || readonly)
                            .on_change(move |next, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&sk, &ntype, "change", json!(next), cx);
                                });
                            }),
                    )
                    .into_any_element()
            }
            "forms/Stepper" => {
                let label = non_empty_or(&best_label(node), "Stepper");
                let min = prop_f64(node, "min").unwrap_or(0.0);
                let raw_max = prop_f64(node, "max").unwrap_or(100.0);
                let max = if raw_max >= min { raw_max } else { min + 10.0 };
                let step = prop_f64(node, "step").filter(|s| *s > 0.0).unwrap_or(1.0);
                let val = self
                    .values
                    .get(&state_key)
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "value"))
                    .unwrap_or(min)
                    .clamp(min, max);
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label)
                    .child(
                        h_stack().child(
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-step-{id}")
                                })
                                .child(
                                    Stepper::new(eid, val)
                                        .range(min, max)
                                        .step(step)
                                        .disabled(disabled || readonly)
                                        .on_change(move |next, _, cx| {
                                            let _ = v.update(cx, |this, cx| {
                                                this.trigger_event(
                                                    &sk,
                                                    &ntype,
                                                    "change",
                                                    json!(next),
                                                    cx,
                                                );
                                            });
                                        }),
                                ),
                        ),
                    )
                    .into_any_element()
            }
            "forms/Rating" => {
                let label = non_empty_or(&best_label(node), "Rating");
                let max = prop_f64(node, "max").unwrap_or(5.0).clamp(1.0, 10.0) as u8;
                let val = self
                    .values
                    .get(&state_key)
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "value"))
                    .unwrap_or(0.0)
                    .clamp(0.0, f64::from(max)) as u8;
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label)
                    .child(
                        h_stack().child(
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-rate-{id}")
                                })
                                .child(
                                    Rating::new(eid, val)
                                        .max(max)
                                        .disabled(disabled || readonly)
                                        .on_change(move |next, _, cx| {
                                            let _ = v.update(cx, |this, cx| {
                                                this.trigger_event(
                                                    &sk,
                                                    &ntype,
                                                    "change",
                                                    json!(next),
                                                    cx,
                                                );
                                            });
                                        }),
                                ),
                        ),
                    )
                    .into_any_element()
            }
            "basic/chip-group" | "basic/pin-bar" | "forms/ChoiceChips" => {
                let label = non_empty_or(&best_label(node), "Choices");
                let choices = extract_choices(node);
                let safe_choices = choices;
                let selected: Vec<String> = match self.values.get(&state_key) {
                    Some(Value::Array(arr)) => arr
                        .iter()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect(),
                    Some(Value::String(s)) => vec![s.clone()],
                    _ => node
                        .props
                        .get("options")
                        .and_then(Value::as_array)
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(Value::as_object)
                                .cloned()
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_else(|| extract_item_objects(node))
                        .into_iter()
                        .filter(|item| {
                            item.get("pressed")
                                .and_then(Value::as_bool)
                                .unwrap_or(false)
                                || item
                                    .get("selected")
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false)
                        })
                        .filter_map(|item| {
                            item.get("value")
                                .or_else(|| item.get("id"))
                                .or_else(|| item.get("label"))
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                        })
                        .collect(),
                };
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label)
                    .child({
                        let chips = ChoiceChips::new(eid, safe_choices).selected(selected);
                        if disabled || readonly {
                            chips.into_any_element()
                        } else {
                            chips
                                .on_change(move |picked, _, cx| {
                                    let vals: Vec<Value> =
                                        picked.iter().map(|s| json!(s.to_string())).collect();
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(
                                            &sk,
                                            &ntype,
                                            "change",
                                            Value::Array(vals),
                                            cx,
                                        );
                                    });
                                })
                                .into_any_element()
                        }
                    })
                    .into_any_element()
            }
            "forms/RangeSlider" => {
                let min = prop_f64(node, "min").unwrap_or(0.0);
                let raw_max = prop_f64(node, "max").unwrap_or(100.0);
                let max = if raw_max > min { raw_max } else { min + 100.0 };
                let step = prop_f64(node, "step").filter(|s| *s > 0.0).unwrap_or(1.0);
                let stored = self.values.get(&state_key).and_then(Value::as_array);
                let low = stored
                    .and_then(|values| values.first())
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "value"))
                    .unwrap_or(min)
                    .clamp(min, max);
                let high = stored
                    .and_then(|values| values.get(1))
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "end"))
                    .unwrap_or(max)
                    .clamp(low, max);
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                RangeSlider::new(eid, low, high)
                    .range(min, max)
                    .step(step)
                    .disabled(disabled || readonly)
                    .on_change(move |(a, b), _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!([a, b]), cx);
                        });
                    })
                    .into_any_element()
            }
            "forms/DateTimePicker" | "forms/TimePicker" => {
                let label = non_empty_or(&best_label(node), "Date & time");
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                FormField::new(SharedString::from(format!("{eid}-field")), label)
                    .child(
                        DatePicker::new(eid, self.current_date(&state_key, node))
                            .disabled(disabled || readonly)
                            .on_change(move |date, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(
                                        &sk,
                                        &ntype,
                                        "change",
                                        json!(date.to_string()),
                                        cx,
                                    );
                                });
                            }),
                    )
                    .into_any_element()
            }
            "forms/SearchInput" => {
                let label = non_empty_or(&best_label(node), "Search");
                let mut field = FormField::new(SharedString::from(format!("{eid}-field")), label);
                if let Some(input_entity) = self.inputs.get(&state_key) {
                    field = field.child(SearchInput::new(eid, input_entity));
                } else {
                    field = field.child(Caption::new(prop_str(node, "value").unwrap_or_default()));
                }
                field.into_any_element()
            }
            "buttons/SegmentedControl" => {
                let choices = extract_grouped_choices(node);
                let safe_choices = choices;
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .filter(|s| safe_choices.iter().any(|c| c.value.as_ref() == *s))
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_else(|| safe_choices[0].value.to_string());
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let mut seg = SegmentedControl::new(eid, selected).disabled(disabled || readonly);
                for ch in safe_choices {
                    seg = seg.segment(ch.value, ch.label, None);
                }
                h_stack()
                    .child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-seg-{id}")
                            })
                            .child(seg.on_change(move |picked, _, cx| {
                                let val = picked.to_string();
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                                });
                            })),
                    )
                    .into_any_element()
            }
            "buttons/ToggleGroup" => {
                let choices = extract_grouped_choices(node);
                let safe_choices = choices;
                let selected: Vec<String> = match self.values.get(&state_key) {
                    Some(Value::Array(arr)) => arr
                        .iter()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect(),
                    Some(Value::String(s)) => vec![s.clone()],
                    _ => node
                        .props
                        .get("options")
                        .and_then(Value::as_array)
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(Value::as_object)
                                .cloned()
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_else(|| extract_item_objects(node))
                        .into_iter()
                        .filter(|item| {
                            item.get("pressed")
                                .and_then(Value::as_bool)
                                .unwrap_or(false)
                                || item
                                    .get("selected")
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false)
                        })
                        .filter_map(|item| {
                            item.get("value")
                                .or_else(|| item.get("id"))
                                .or_else(|| item.get("label"))
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                        })
                        .collect(),
                };
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                let mut tg = ToggleGroup::new(eid)
                    .selected(selected)
                    .disabled(disabled || readonly);
                for ch in safe_choices {
                    tg = tg.item(
                        ToggleItem::new(ch.value)
                            .label(ch.label)
                            .disabled(ch.disabled),
                    );
                }
                if disabled || readonly {
                    tg.into_any_element()
                } else {
                    tg.on_change(move |picked, _, cx| {
                        let vals: Vec<Value> =
                            picked.iter().map(|s| json!(s.to_string())).collect();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", Value::Array(vals), cx);
                        });
                    })
                    .into_any_element()
                }
            }
            "basic/action-bar"
            | "basic/sticky-footer"
            | "buttons/ActionBar"
            | "buttons/ButtonGroup" => {
                let button = |idx: usize, ch: Choice| {
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let val = ch.value.to_string();
                    Button::new(SharedString::from(format!("{eid}-ab-{idx}")), ch.label)
                        .size(ControlSize::Sm)
                        .disabled(disabled || ch.disabled)
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-btn-{id}-{idx}")
                        })
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&nid, &ntype, "click", json!(val), cx);
                            });
                        })
                };
                if node.node_type == "buttons/ButtonGroup"
                    && node
                        .props
                        .get("groups")
                        .and_then(Value::as_array)
                        .is_some_and(|groups| !groups.is_empty())
                {
                    let mut groups = v_stack().gap_2();
                    let mut button_index = 0usize;
                    for group in node
                        .props
                        .get("groups")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                    {
                        let label = group
                            .get("label")
                            .or_else(|| group.get("value"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let mut button_group = ButtonGroup::new();
                        for (item_index, item) in group
                            .get("items")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .enumerate()
                        {
                            let choice = if let Some(value) = item.as_str() {
                                Some(Choice::new(value, value))
                            } else {
                                item.as_object().map(|item| {
                                    let label = item
                                        .get("label")
                                        .or_else(|| item.get("title"))
                                        .or_else(|| item.get("name"))
                                        .or_else(|| item.get("value"))
                                        .and_then(Value::as_str)
                                        .unwrap_or("Item");
                                    let value = item
                                        .get("value")
                                        .or_else(|| item.get("id"))
                                        .or_else(|| item.get("name"))
                                        .or_else(|| item.get("label"))
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                        .unwrap_or_else(|| format!("item-{item_index}"));
                                    let choice = Choice::new(value, label);
                                    if item.get("disabled").and_then(Value::as_bool) == Some(true) {
                                        choice.disabled()
                                    } else {
                                        choice
                                    }
                                })
                            };
                            if let Some(choice) = choice {
                                button_group = button_group.button(button(button_index, choice));
                                button_index += 1;
                            }
                        }
                        let mut section = v_stack().gap_1();
                        if !label.is_empty() {
                            section = section.child(Label::new(label));
                        }
                        groups = groups.child(section.child(button_group));
                    }
                    groups.into_any_element()
                } else {
                    let choices = extract_choices(node);
                    if node.node_type == "buttons/ButtonGroup" {
                        choices
                            .into_iter()
                            .enumerate()
                            .fold(ButtonGroup::new(), |group, (idx, choice)| {
                                group.button(button(idx, choice))
                            })
                            .into_any_element()
                    } else {
                        choices
                            .into_iter()
                            .enumerate()
                            .fold(ActionBar::new(), |bar, (idx, choice)| {
                                bar.child(button(idx, choice))
                            })
                            .into_any_element()
                    }
                }
            }
            "buttons/ActionSheet" => {
                let title = non_empty_or(&best_title(node), "Actions");
                let choices = extract_choices(node);
                let card = Card::new().header(CardHeader::new(title));
                let mut list = v_stack().gap_1();
                for (idx, ch) in choices.into_iter().enumerate() {
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let val = ch.value.to_string();
                    list = list.child(
                        Button::new(SharedString::from(format!("{eid}-as-{idx}")), ch.label)
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Secondary)
                            .disabled(disabled || ch.disabled)
                            .on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&nid, &ntype, "click", json!(val), cx);
                                });
                            }),
                    );
                }
                card.child(list).into_any_element()
            }
            "basic/pagination" | "basic/pager" | "navigation/Pagination" => {
                if node.props.contains_key("items") {
                    return Some(crate::catalogue_ext::paging::declared_pages(
                        node, &eid, &state_key, self, view,
                    ));
                }
                let total = prop_f64(node, "total").unwrap_or(1.0).clamp(1.0, 10_000.0) as usize;
                let current = self
                    .values
                    .get(&state_key)
                    .and_then(value_to_f64)
                    .or_else(|| prop_f64(node, "page"))
                    .unwrap_or(1.0)
                    .clamp(1.0, total as f64) as usize;
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                h_stack()
                    .child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-page-{id}")
                            })
                            .child(
                                Pagination::new(eid, current, total)
                                    .disabled(disabled)
                                    .previous_disabled(prop_bool(node, "previousDisabled"))
                                    .next_disabled(prop_bool(node, "nextDisabled"))
                                    .when(prop_bool(node, "jump"), |pagination| pagination.jump())
                                    .on_change(move |next, _, cx| {
                                        let _ = v.update(cx, |this, cx| {
                                            this.trigger_event(
                                                &sk,
                                                &ntype,
                                                "change",
                                                json!(next),
                                                cx,
                                            );
                                        });
                                    }),
                            ),
                    )
                    .into_any_element()
            }
            "basic/stepper" | "navigation/Steps" | "navigation/Wizard" => {
                let compact = window.viewport_size().width < window.rem_size() * 48.;
                let choices = extract_choices(node);
                let items = node
                    .props
                    .get("items")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let current = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .and_then(|value| {
                        choices
                            .iter()
                            .position(|choice| choice.value.as_ref() == value)
                    })
                    .or_else(|| choices.iter().position(|choice| !choice.disabled))
                    .unwrap_or(0);
                let completed = items
                    .iter()
                    .map(|item| item.get("completed").and_then(Value::as_bool) == Some(true))
                    .collect::<Vec<_>>();
                let markers = items
                    .iter()
                    .map(|item| {
                        item.get("number")
                            .or_else(|| item.get("ordinal"))
                            .and_then(Value::as_str)
                            .map(SharedString::from)
                    })
                    .collect::<Vec<_>>();
                let values = choices
                    .iter()
                    .map(|choice| choice.value.to_string())
                    .collect::<Vec<_>>();
                let change_values = values.clone();
                let change_view = view.clone();
                let change_key = state_key.clone();
                let change_type = node.node_type.clone();
                let change = move |ix: usize, cx: &mut App| {
                    let value = change_values.get(ix).cloned().unwrap_or_default();
                    let v = change_view.clone();
                    let sk = change_key.clone();
                    let ntype = change_type.clone();
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&sk, &ntype, "change", json!(value), cx);
                    });
                };
                let steps_vertical = prop_bool(node, "vertical")
                    || (node.node_type == "navigation/Steps" && compact);
                if node.node_type == "basic/stepper" || steps_vertical {
                    let steps = Steps::new(eid, choices, current)
                        .completed(completed)
                        .markers(markers)
                        .disabled(disabled)
                        .debug_prefix(node.id.clone())
                        .on_select(move |ix, _, cx| change(ix, cx));
                    steps
                        .when(steps_vertical, Steps::vertical)
                        .into_any_element()
                } else {
                    let stage = items
                        .get(current)
                        .and_then(Value::as_object)
                        .and_then(|item| {
                            item.get("stageContent")
                                .or_else(|| item.get("content"))
                                .and_then(Value::as_str)
                        })
                        .map(ToOwned::to_owned)
                        .or_else(|| prop_str(node, "content"))
                        .unwrap_or_default();
                    let finish = {
                        let value = values.get(current).cloned().unwrap_or_default();
                        let v = view.clone();
                        let sk = state_key.clone();
                        let ntype = node.node_type.clone();
                        move |cx: &mut App| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&sk, &ntype, "change", json!(value), cx);
                            });
                        }
                    };
                    div()
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("wizard-root-{id}")
                        })
                        .child(
                            Wizard::new(
                                eid,
                                choices,
                                current,
                                move |ix, _, cx| change(ix, cx),
                                move |_, cx| finish(cx),
                            )
                            .content(
                                div()
                                    .debug_selector({
                                        let id = node.id.clone();
                                        let value =
                                            values.get(current).cloned().unwrap_or_default();
                                        move || format!("wizard-stage-{id}-{value}")
                                    })
                                    .child(Paragraph::new(stage)),
                            )
                            .completed(completed)
                            .markers(markers)
                            .disabled(disabled)
                            .debug_prefix(node.id.clone())
                            .compact_steps(compact)
                            .next_label(
                                prop_str(node, "actionLabel").unwrap_or_else(|| "Next".into()),
                            ),
                        )
                        .into_any_element()
                }
            }
            "basic/drawer" | "overlays/Sheet" | "overlays/Drawer" => {
                let open = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_bool)
                    .unwrap_or_else(|| prop_bool(node, "open") || prop_bool(node, "checked"));
                let title = non_empty_or(&best_title(node), "Sheet");
                let trigger_label = non_empty_or(&best_label(node), &title);
                let body = best_body(node).unwrap_or_default();
                let v_open = view.clone();
                let v_close = view.clone();
                let sk_open = state_key.clone();
                let sk_close = state_key.clone();
                let ntype_open = node.node_type.clone();
                let ntype_close = node.node_type.clone();
                let mut box_el = v_stack().gap_2().child(
                    Button::new(SharedString::from(format!("{eid}-open")), trigger_label)
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-sheet-open-{id}")
                        })
                        .variant(ButtonVariant::Secondary)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            let _ = v_open.update(cx, |this, cx| {
                                this.trigger_event(
                                    &sk_open,
                                    &ntype_open,
                                    "change",
                                    json!(true),
                                    cx,
                                );
                            });
                        }),
                );
                if open {
                    box_el = box_el.child(
                        Sheet::new(eid, Place::Bottom, title, move |_, cx| {
                            let _ = v_close.update(cx, |this, cx| {
                                this.trigger_event(
                                    &sk_close,
                                    &ntype_close,
                                    "change",
                                    json!(false),
                                    cx,
                                );
                            });
                        })
                        .child(Paragraph::new(body)),
                    );
                }
                box_el.into_any_element()
            }
            "data/Gauge" => {
                let gauges = node
                    .props
                    .get("gauges")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                if !gauges.is_empty() {
                    let mut row = h_stack().flex_wrap().gap_3();
                    for (idx, g) in gauges.iter().enumerate() {
                        let lbl = g.get("label").and_then(Value::as_str).unwrap_or("Gauge");
                        let val = g
                            .get("percent")
                            .or_else(|| g.get("value"))
                            .and_then(value_to_f64)
                            .unwrap_or(0.0)
                            .clamp(0.0, 100.0);
                        row = row.child(Gauge::new(
                            SharedString::from(format!("{eid}-g-{idx}")),
                            lbl.to_owned(),
                            val,
                            0.0,
                            100.0,
                        ));
                    }
                    row.into_any_element()
                } else {
                    let min = prop_f64(node, "min").unwrap_or(0.0);
                    let raw_max = prop_f64(node, "max").unwrap_or(100.0);
                    let max = if raw_max > min { raw_max } else { min + 100.0 };
                    let val = prop_f64(node, "value").unwrap_or(min).clamp(min, max);
                    Gauge::new(eid, non_empty_or(&best_label(node), "Gauge"), val, min, max)
                        .into_any_element()
                }
            }
            "data/UsageBar" => {
                let parts = node
                    .props
                    .get("usageParts")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let sum: f64 = parts
                    .iter()
                    .filter_map(|p| p.get("value").and_then(value_to_f64))
                    .map(|v| v.max(0.0))
                    .sum();
                let total = prop_f64(node, "max").unwrap_or(sum).max(sum).max(1.0);
                let mut bar = UsageBar::new(total);
                if parts.is_empty() {
                    bar = bar.part(non_empty_or(&best_label(node), "Used"), total * 0.5);
                } else {
                    for p in &parts {
                        let lbl = p.get("label").and_then(Value::as_str).unwrap_or("Part");
                        let val = p
                            .get("value")
                            .and_then(value_to_f64)
                            .unwrap_or(0.0)
                            .max(0.0);
                        bar = bar.part(lbl.to_owned(), val);
                    }
                }
                bar.into_any_element()
            }
            "basic/stat-card" | "basic/kpi-card" | "data/Statistic" => {
                let stats = node
                    .props
                    .get("statistics")
                    .or_else(|| node.props.get("metrics"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                if stats.is_empty() {
                    let lbl = non_empty_or(&best_label(node), "Metric");
                    if let Some(val) = prop_f64(node, "value") {
                        let mut kpi = KpiCard::new(Statistic::new(eid, lbl, val));
                        if let Some(cap) = prop_str(node, "delta")
                            .or_else(|| prop_str(node, "description"))
                            .or_else(|| prop_str(node, "caption"))
                        {
                            kpi = kpi.caption(cap);
                        }
                        kpi.into_any_element()
                    } else {
                        let val_str = prop_str(node, "value").unwrap_or_else(|| "0".into());
                        let mut card =
                            Card::new().header(CardHeader::new(lbl).description(val_str));
                        if let Some(delta) =
                            prop_str(node, "delta").or_else(|| prop_str(node, "description"))
                        {
                            card = card.child(Caption::new(delta));
                        }
                        card.into_any_element()
                    }
                } else {
                    let mut row = h_stack().flex_wrap().gap_3();
                    for (idx, s) in stats.iter().enumerate() {
                        let lbl = s.get("label").and_then(Value::as_str).unwrap_or("Metric");
                        let val = s.get("value").and_then(value_to_f64).unwrap_or(0.0);
                        let mut kpi = KpiCard::new(Statistic::new(
                            SharedString::from(format!("{eid}-st-{idx}")),
                            lbl.to_owned(),
                            val,
                        ));
                        if let Some(cap) = s.get("caption").and_then(Value::as_str) {
                            kpi = kpi.caption(cap.to_owned());
                        }
                        row = row.child(kpi);
                    }
                    row.into_any_element()
                }
            }
            "data/Carousel" => {
                let mut items = extract_item_objects(node);
                if let Some(selected) = items.iter().position(|item| {
                    item.get("selected")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                }) {
                    items.rotate_left(selected);
                }
                let mut carousel = Carousel::new(eid).w_full().h(rems(15.));
                if items.is_empty() {
                    carousel = carousel.child(Card::new().header(CardHeader::new("Slide 1")));
                } else {
                    for (index, item) in items.iter().enumerate() {
                        let lbl = item
                            .get("label")
                            .or_else(|| item.get("title"))
                            .and_then(Value::as_str)
                            .unwrap_or("Slide");
                        let alt = item
                            .get("imageAlt")
                            .or_else(|| item.get("text"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let image = item.get("imageURL").and_then(Value::as_str).unwrap_or("");
                        carousel = carousel.child(
                            div()
                                .debug_selector({
                                    let selector =
                                        format!("cat-carousel-{}-slide-{index}", node.id);
                                    move || selector.clone()
                                })
                                .relative()
                                .size_full()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .debug_selector(|| {
                                            format!("cat-carousel-{}-image-{index}", node.id)
                                        })
                                        .flex_1()
                                        .min_h_0()
                                        .w_full()
                                        .child(img(image.to_owned()).size_full()),
                                )
                                .child(
                                    div()
                                        .debug_selector(|| {
                                            format!("cat-carousel-{}-caption-{index}", node.id)
                                        })
                                        .flex_none()
                                        .w_full()
                                        .min_w_0()
                                        .p_2()
                                        .bg(cx.theme().colors.surface)
                                        .child(Label::new(if alt.is_empty() {
                                            lbl.to_owned()
                                        } else {
                                            format!("{lbl}: {alt}")
                                        })),
                                ),
                        );
                    }
                }
                carousel.into_any_element()
            }
            "charts/LineChart"
            | "charts/AreaChart"
            | "charts/BarChart"
            | "charts/ScatterChart"
            | "charts/PieChart" => render_ely_chart(kind, node, &eid, cx),
            "basic/nav-tree" | "basic/sidebar-tree" | "lists/Tree" | "lists/CheckboxTree"
            | "lists/FileTree" | "files/FileTree" | "files/FolderTree" => {
                let nodes = parse_tree_nodes(
                    node.props
                        .get("items")
                        .and_then(Value::as_array)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                );
                let is_check = node.node_type == "lists/CheckboxTree";
                let mut tree = Tree::new(eid, nodes);
                if is_check {
                    let v_chk = view.clone();
                    let sk_chk = state_key.clone();
                    let ntype_chk = node.node_type.clone();
                    let checked: Vec<String> = match self.values.get(&state_key) {
                        Some(Value::Array(arr)) => arr
                            .iter()
                            .filter_map(Value::as_str)
                            .map(ToOwned::to_owned)
                            .collect(),
                        _ => Vec::new(),
                    };
                    tree = tree.checked(checked).on_check(move |keys, _, cx| {
                        let vals: Vec<Value> = keys.iter().map(|s| json!(s.to_string())).collect();
                        let _ = v_chk.update(cx, |this, cx| {
                            this.trigger_event(
                                &sk_chk,
                                &ntype_chk,
                                "change",
                                Value::Array(vals),
                                cx,
                            );
                        });
                    });
                } else {
                    let v_sel = view.clone();
                    let sk_sel = state_key.clone();
                    let ntype_sel = node.node_type.clone();
                    if let Some(sel) = self.values.get(&state_key).and_then(Value::as_str) {
                        tree = tree.selected([sel.to_owned()]);
                    }
                    tree = tree.on_select(move |keys, _, cx| {
                        let next = keys
                            .first()
                            .map(|s| json!(s.to_string()))
                            .unwrap_or(Value::Null);
                        let _ = v_sel.update(cx, |this, cx| {
                            this.trigger_event(&sk_sel, &ntype_sel, "change", next, cx);
                        });
                    });
                }
                tree.into_any_element()
            }
            "project/KanbanBoard" => {
                let lanes = node
                    .props
                    .get("lanes")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let mut board = KanbanBoard::new(eid);
                for (l_idx, lane) in lanes.iter().enumerate() {
                    let l_title = lane
                        .get("title")
                        .or_else(|| lane.get("label"))
                        .and_then(Value::as_str)
                        .unwrap_or("Lane");
                    let mut col = KanbanColumn::new(format!("lane-{l_idx}"), l_title.to_owned());
                    for (c_idx, c) in lane
                        .get("cards")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .enumerate()
                    {
                        let c_key = c
                            .get("value")
                            .or_else(|| c.get("id"))
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .unwrap_or_else(|| format!("card-{l_idx}-{c_idx}"));
                        let c_title = c
                            .get("title")
                            .or_else(|| c.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or("Card");
                        col = col.card(KanbanCard::new(c_key, Label::new(c_title.to_owned())));
                    }
                    board = board.column(col);
                }
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                board
                    .on_open(move |key, _, cx| {
                        let val = key.to_string();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "ely:action", json!(val), cx);
                        });
                    })
                    .into_any_element()
            }
            "layout/SplitPane" => {
                let before = prop_str(node, "before").unwrap_or_else(|| "Before".into());
                let after = prop_str(node, "after").unwrap_or_else(|| "After".into());
                SplitPane::new(eid, Axis::Horizontal, px(120.))
                    .pane(Card::new().header(CardHeader::new(before)))
                    .pane(Card::new().header(CardHeader::new(after)))
                    .into_any_element()
            }
            "layout/MasterDetail" => {
                let choices = extract_choices(node);
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| choices.first().map(|c| c.value.to_string()))
                    .unwrap_or_else(|| "Detail".into());
                let mut master = v_stack().gap_1();
                for (idx, ch) in choices.into_iter().enumerate() {
                    let is_active = selected == ch.value.as_ref();
                    let v = view.clone();
                    let sk = state_key.clone();
                    let ntype = node.node_type.clone();
                    let val = ch.value.to_string();
                    master = master.child(
                        Button::new(SharedString::from(format!("{eid}-md-{idx}")), ch.label)
                            .size(ControlSize::Sm)
                            .variant(if is_active {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                                });
                            }),
                    );
                }
                let detail = Card::new().header(
                    CardHeader::new(selected)
                        .description(prop_str(node, "caption").unwrap_or_default()),
                );
                MasterDetail::new(eid, master, detail, px(640.))
                    .available_width(window.viewport_size().width)
                    .into_any_element()
            }
            "basic/app-shell" | "layout/AppShell" => {
                let title = non_empty_or(&best_title(node), "Workspace");
                let compact = window.viewport_size().width < window.rem_size() * 48.;
                let sidebar_open_key = format!("{state_key}:sidebar-open");
                let sidebar_open = self
                    .values
                    .get(&sidebar_open_key)
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let sidebar_items = node
                    .props
                    .get("sidebarItems")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let inspector = prop_str(node, "inspector").filter(|value| !value.is_empty());
                let mut sb_col = v_stack().gap_1().p_2();
                for (idx, item) in sidebar_items.iter().enumerate() {
                    let lbl = item.get("label").and_then(Value::as_str).unwrap_or("Nav");
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let val = lbl.to_owned();
                    let action = item
                        .get("href")
                        .and_then(Value::as_str)
                        .unwrap_or(lbl)
                        .to_owned();
                    let close_key = sidebar_open_key.clone();
                    sb_col = sb_col.child(
                        Button::new(
                            SharedString::from(format!("{eid}-sb-{idx}")),
                            lbl.to_owned(),
                        )
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .debug_selector({
                            let selector = format!("catalogue-app-shell-nav-{eid}-{idx}");
                            move || selector.clone()
                        })
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&nid, &ntype, "change", json!(val), cx);
                                this.trigger_event(&nid, &ntype, "ely:action", json!(action), cx);
                                if compact {
                                    this.values.insert(close_key.clone(), Value::Bool(false));
                                    cx.notify();
                                }
                            });
                        }),
                    );
                }
                let body = best_body(node).unwrap_or_default();
                let mut main = v_stack()
                    .gap_2()
                    .child(Card::new().header(CardHeader::new(title).description(body)));
                if let Some(inspector) = inspector {
                    main = main.child(
                        div()
                            .debug_selector({
                                let selector = format!("catalogue-app-shell-inspector-{eid}");
                                move || selector.clone()
                            })
                            .child(
                                Card::new()
                                    .header(CardHeader::new("Inspector").description(inspector)),
                            ),
                    );
                }
                if compact {
                    let v = view.clone();
                    let toggle_key = sidebar_open_key.clone();
                    let menu = Button::new(SharedString::from(format!("{eid}-menu")), "Menu")
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Secondary)
                        .debug_selector({
                            let selector = format!("catalogue-app-shell-menu-{eid}");
                            move || selector.clone()
                        })
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                let open = this
                                    .values
                                    .get(&toggle_key)
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false);
                                this.values.insert(toggle_key.clone(), Value::Bool(!open));
                                cx.notify();
                            });
                        });
                    let content = div()
                        .debug_selector({
                            let selector = format!("catalogue-app-shell-{eid}");
                            move || selector.clone()
                        })
                        .relative()
                        .size_full()
                        .min_w_0()
                        .child(
                            div()
                                .debug_selector({
                                    let selector = format!("catalogue-app-shell-main-{eid}");
                                    move || selector.clone()
                                })
                                .size_full()
                                .min_w_0()
                                .pt_10()
                                .child(main),
                        )
                        .child(div().absolute().top_2().left_2().child(menu));
                    let content = if sidebar_open {
                        content.child(
                            div()
                                .id(SharedString::from(format!("{eid}-sidebar-overlay")))
                                .debug_selector({
                                    let selector = format!("catalogue-app-shell-overlay-{eid}");
                                    move || selector.clone()
                                })
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left_0()
                                .w(gpui::relative(0.86))
                                .max_w(window.rem_size() * 20.)
                                .overflow_y_scroll()
                                .bg(cx.theme().colors.surface)
                                .border_r_1()
                                .border_color(cx.theme().colors.border)
                                .child(sb_col),
                        )
                    } else {
                        content
                    };
                    AppShell::new().child(content).into_any_element()
                } else {
                    let sidebar = Sidebar::new(SharedString::from(format!("{eid}-sidebar")), false)
                        .child(sb_col);
                    AppShell::new()
                        .sidebar(sidebar)
                        .child(main)
                        .into_any_element()
                }
            }
            "basic/app-toolbar" => {
                let title = non_empty_or(&best_title(node), "");
                let mut row = h_stack().gap_2().w_full();
                if !title.is_empty() {
                    row = row.child(Label::new(title));
                }
                for child in &node.children {
                    row = row.child(self.render_node(child, &eid, window, cx, view));
                }
                row.into_any_element()
            }
            "basic/app-sidebar" => {
                let mut col = v_stack().gap_2().p_2();
                for child in &node.children {
                    col = col.child(self.render_node(child, &eid, window, cx, view));
                }
                Sidebar::new(eid, false).child(col).into_any_element()
            }
            "basic/app-inspector" => {
                let title = non_empty_or(&best_title(node), "Inspector");
                let mut card = Card::new().header(CardHeader::new(title));
                for child in &node.children {
                    card = card.child(self.render_node(child, &eid, window, cx, view));
                }
                card.into_any_element()
            }
            "basic/workbench" | "basic/studio-layout" => {
                let mut row = h_stack().gap_4().w_full();
                for slot in ["list", "stage", "inspector"] {
                    if let Some(items) = node.slots.get(slot) {
                        let mut col = v_stack().gap_2();
                        for child in items {
                            col = col.child(self.render_node(child, &eid, window, cx, view));
                        }
                        row = row.child(col);
                    }
                }
                for child in &node.children {
                    row = row.child(self.render_node(child, &eid, window, cx, view));
                }
                row.into_any_element()
            }
            "basic/graph" | "basic/node-graph" => {
                let title = non_empty_or(&best_title(node), "Graph");
                let mut body = v_stack().gap_2();
                if let Some(nodes) = node.props.get("nodes").and_then(Value::as_array) {
                    let mut row = h_stack().gap_2();
                    for (idx, item) in nodes.iter().enumerate() {
                        let lbl = item
                            .get("label")
                            .or_else(|| item.get("id"))
                            .and_then(Value::as_str)
                            .unwrap_or("Node");
                        row = row.child(Tag::new(
                            SharedString::from(format!("{eid}-node-{idx}")),
                            lbl.to_owned(),
                        ));
                    }
                    body = body.child(row);
                }
                if let Some(edges) = node.props.get("edges").and_then(Value::as_array) {
                    for edge in edges {
                        let from = edge
                            .get("from")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .or_else(|| {
                                let x1 = edge.get("x1").and_then(Value::as_f64)?;
                                let y1 = edge.get("y1").and_then(Value::as_f64)?;
                                Some(format!("({x1},{y1})"))
                            })
                            .unwrap_or_else(|| "?".into());
                        let to = edge
                            .get("to")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .or_else(|| {
                                let x2 = edge.get("x2").and_then(Value::as_f64)?;
                                let y2 = edge.get("y2").and_then(Value::as_f64)?;
                                Some(format!("({x2},{y2})"))
                            })
                            .unwrap_or_else(|| "?".into());
                        let lbl = edge.get("label").and_then(Value::as_str).unwrap_or("");
                        let text = if lbl.is_empty() {
                            format!("{from} -> {to}")
                        } else {
                            format!("{from} -[{lbl}]-> {to}")
                        };
                        body = body.child(Caption::new(text));
                    }
                }
                Card::new()
                    .header(CardHeader::new(title))
                    .child(body)
                    .into_any_element()
            }
            "motion/Spinner" => Spinner::new(eid).into_any_element(),
            "buttons/ToggleButton" => {
                let on = self.current_bool(&state_key, node);
                let label = non_empty_or(&best_label(node), "Toggle");
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                ToggleButton::new(eid, ToggleItem::new(sk.clone()).label(label), on)
                    .disabled(disabled)
                    .on_toggle(move |next, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(next), cx);
                        });
                    })
                    .into_any_element()
            }
            "buttons/ConfirmButton" => {
                if let Some(items) = node.props.get("items").and_then(Value::as_array) {
                    let mut row = h_stack().flex_wrap().gap_2();
                    for (index, item) in items.iter().filter_map(Value::as_object).enumerate() {
                        let label = item
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Confirm")
                            .to_owned();
                        let value = item
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or(&label)
                            .to_owned();
                        let v = view.clone();
                        let nid = node.id.clone();
                        let ntype = node.node_type.clone();
                        if disabled || item.get("disabled").and_then(Value::as_bool) == Some(true) {
                            row = row.child(
                                Button::new(
                                    SharedString::from(format!("{eid}-confirm-{index}")),
                                    label,
                                )
                                .variant(ButtonVariant::Danger)
                                .disabled(true),
                            );
                        } else {
                            row = row.child(
                                ConfirmButton::new(
                                    SharedString::from(format!("{eid}-confirm-{index}")),
                                    label,
                                    ConfirmMode::Hold,
                                )
                                .on_confirm(move |_, cx| {
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(&nid, &ntype, "click", json!(value), cx)
                                    });
                                }),
                            );
                        }
                    }
                    return Some(row.into_any_element());
                }
                let label = non_empty_or(&best_label(node), "Confirm");
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                ConfirmButton::new(eid, label, ConfirmMode::Twice)
                    .disabled(disabled)
                    .on_confirm(move |_, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "ely:action", json!("confirm"), cx);
                        });
                    })
                    .into_any_element()
            }
            "buttons/FloatingActionButton" => {
                if let Some(items) = node.props.get("items").and_then(Value::as_array) {
                    let mut row = h_stack().flex_wrap().gap_2();
                    for (index, item) in items.iter().filter_map(Value::as_object).enumerate() {
                        let label = item
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("Add")
                            .to_owned();
                        let value = item
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or(&label)
                            .to_owned();
                        let icon = item
                            .get("icon")
                            .and_then(Value::as_str)
                            .and_then(|name| {
                                IconName::ALL
                                    .iter()
                                    .copied()
                                    .find(|icon| icon.name() == name)
                            })
                            .unwrap_or(IconName::Plus);
                        let v = view.clone();
                        let nid = node.id.clone();
                        let ntype = node.node_type.clone();
                        if disabled || item.get("disabled").and_then(Value::as_bool) == Some(true) {
                            row = row.child(
                                Button::new(
                                    SharedString::from(format!("{eid}-fab-{index}")),
                                    label,
                                )
                                .icon(icon)
                                .disabled(true),
                            );
                        } else {
                            row = row.child(
                                FloatingActionButton::new(
                                    SharedString::from(format!("{eid}-fab-{index}")),
                                    icon,
                                )
                                .label(label)
                                .on_click(move |_, _, cx| {
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(&nid, &ntype, "click", json!(value), cx)
                                    });
                                }),
                            );
                        }
                    }
                    return Some(row.into_any_element());
                }
                let label = non_empty_or(&best_label(node), "Add");
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                FloatingActionButton::new(eid, IconName::Plus)
                    .label(label)
                    .on_click(move |_, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&nid, &ntype, "click", json!("fab"), cx);
                        });
                    })
                    .into_any_element()
            }
            "buttons/BulkActionBar" => {
                let count = extract_choices(node).len().max(1);
                let mut bar = BulkActionBar::new(eid, count);
                for (idx, ch) in extract_choices(node).into_iter().enumerate() {
                    let v = view.clone();
                    let nid = node.id.clone();
                    let ntype = node.node_type.clone();
                    let val = ch.value.to_string();
                    bar = bar.action(
                        Button::new(SharedString::from(format!("{nid}-bulk-{idx}")), ch.label)
                            .size(ControlSize::Sm)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                let _ = v.update(cx, |this, cx| {
                                    this.trigger_event(&nid, &ntype, "click", json!(val), cx);
                                });
                            }),
                    );
                }
                bar.into_any_element()
            }
            "buttons/SplitButton" => {
                let choices = extract_choices(node);
                let primary = non_empty_or(&best_label(node), "Run");
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                let mut grp = ButtonGroup::new().button(
                    Button::new(SharedString::from(format!("{eid}-main")), primary)
                        .variant(ButtonVariant::Primary)
                        .disabled(disabled)
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| {
                                this.trigger_event(&nid, &ntype, "click", json!("primary"), cx);
                            });
                        }),
                );
                if let Some(first) = choices.into_iter().next() {
                    let v2 = view.clone();
                    let nid2 = node.id.clone();
                    let ntype2 = node.node_type.clone();
                    let val2 = first.value.to_string();
                    grp = grp.button(
                        Button::new(SharedString::from(format!("{eid}-alt")), first.label)
                            .variant(ButtonVariant::Secondary)
                            .disabled(disabled)
                            .on_click(move |_, _, cx| {
                                let _ = v2.update(cx, |this, cx| {
                                    this.trigger_event(&nid2, &ntype2, "click", json!(val2), cx);
                                });
                            }),
                    );
                }
                grp.into_any_element()
            }
            "data/Stars" => {
                let max = prop_f64(node, "max").unwrap_or(5.0).clamp(1.0, 10.0) as u8;
                let score = prop_f64(node, "value")
                    .unwrap_or(4.0)
                    .clamp(0.0, f64::from(max)) as f32;
                Stars::new(score).max(max).into_any_element()
            }
            "data/QRCode" => {
                let value = prop_str(node, "value").unwrap_or_else(|| "https://ely.dev".into());
                match QrCode::new(value.as_bytes()) {
                    Ok(qr) => qr.into_any_element(),
                    Err(_) => Badge::new(value).tone(Tone::Info).into_any_element(),
                }
            }
            "data/Comparison" => {
                let plans = node
                    .props
                    .get("plans")
                    .and_then(Value::as_array)
                    .map(|plans| {
                        plans
                            .iter()
                            .filter_map(Value::as_object)
                            .map(|plan| {
                                (
                                    plan.get("label")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned(),
                                    plan.get("featured")
                                        .and_then(Value::as_bool)
                                        .unwrap_or(false),
                                )
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                if plans.is_empty() {
                    div().into_any_element()
                } else {
                    let comparison_id = gpui::ElementId::from(eid.clone());
                    let comparison_selector =
                        SharedString::from(format!("cat-comparison-{}", node.id));
                    let mut comparison =
                        Comparison::new(plans.iter().map(|(label, _)| label.clone()))
                            .id(comparison_id.clone())
                            .debug_selector(comparison_selector);
                    if let Some(featured) = plans.iter().position(|(_, featured)| *featured) {
                        comparison = comparison.featured(featured);
                    }
                    if let Some(features) = node.props.get("features").and_then(Value::as_array) {
                        for feature in features.iter().filter_map(Value::as_object) {
                            let label = feature
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or_default();
                            let values = feature
                                .get("values")
                                .and_then(Value::as_array)
                                .cloned()
                                .unwrap_or_default();
                            if !values.is_empty() && values.iter().all(Value::is_boolean) {
                                comparison = comparison.marks(
                                    label,
                                    plans.iter().enumerate().map(|(index, _)| {
                                        values.get(index).and_then(Value::as_bool).unwrap_or(false)
                                    }),
                                );
                            } else {
                                comparison = comparison.row(
                                    label,
                                    plans.iter().enumerate().map(|(index, _)| {
                                        values
                                            .get(index)
                                            .map(|value| match value {
                                                Value::String(value) => value.clone(),
                                                Value::Number(value) => value.to_string(),
                                                Value::Bool(value) => value.to_string(),
                                                Value::Null
                                                | Value::Array(_)
                                                | Value::Object(_) => String::new(),
                                            })
                                            .unwrap_or_default()
                                    }),
                                );
                            }
                        }
                    }
                    div()
                        .id((comparison_id, "comparison-scroll"))
                        .debug_selector({
                            let id = node.id.clone();
                            move || format!("cat-comparison-{id}-scroll")
                        })
                        .w_full()
                        .overflow_x_scroll()
                        .child(
                            div()
                                .min_w(px(160. + plans.len() as f32 * 128.))
                                .child(comparison),
                        )
                        .into_any_element()
                }
            }
            "data/BeforeAfter" => {
                let before_url = prop_str(node, "beforeURL").unwrap_or_default();
                let after_url = prop_str(node, "afterURL").unwrap_or_default();
                let before_alt = prop_str(node, "beforeAlt").unwrap_or_default();
                let after_alt = prop_str(node, "afterAlt").unwrap_or_default();
                let comparison_id = gpui::ElementId::from(eid.clone());
                let initial_share =
                    (prop_f64(node, "value").unwrap_or(50.0) / 100.0).clamp(0.0, 1.0) as f32;
                let comparison_view = view.clone();
                let comparison_key = state_key.clone();
                let comparison_type = node.node_type.clone();
                BeforeAfter::new(
                    eid,
                    div()
                        .id((comparison_id.clone(), "before-image"))
                        .debug_selector({
                            let selector = format!("cat-before-after-{}-before", node.id);
                            move || selector.clone()
                        })
                        .size_full()
                        .role(gpui::Role::Image)
                        .aria_label(before_alt)
                        .child(img(before_url).size_full()),
                    div()
                        .id((comparison_id, "after-image"))
                        .debug_selector({
                            let selector = format!("cat-before-after-{}-after", node.id);
                            move || selector.clone()
                        })
                        .size_full()
                        .role(gpui::Role::Image)
                        .aria_label(after_alt)
                        .child(img(after_url).size_full()),
                )
                .initial_share(initial_share)
                .on_change(move |share, cx| {
                    let percent = (share * 100.0).round() as i64;
                    let _ = comparison_view.update(cx, |this, cx| {
                        this.trigger_event(
                            &comparison_key,
                            &comparison_type,
                            "change",
                            json!(percent),
                            cx,
                        );
                    });
                })
                .w_full()
                .aspect_ratio(16. / 9.)
                .into_any_element()
            }
            "basic/diff" | "basic/diff-row" => {
                let before = prop_str(node, "before").unwrap_or_else(|| "Before".into());
                let after = prop_str(node, "after").unwrap_or_else(|| "After".into());
                let ba =
                    BeforeAfter::new(eid, Label::new(before), Label::new(after)).into_any_element();
                if let Some(lbl) = prop_str(node, "label").filter(|s| !s.is_empty()) {
                    let status = prop_str(node, "status").unwrap_or_default();
                    let header = if status.is_empty() {
                        lbl
                    } else {
                        format!("{lbl} ({status})")
                    };
                    v_stack()
                        .gap_1()
                        .child(Caption::new(header))
                        .child(ba)
                        .into_any_element()
                } else {
                    ba
                }
            }
            "basic/field" => {
                let lbl = non_empty_or(&best_label(node), "Field");
                let mut ff = FormField::new(eid.clone(), lbl);
                for child in &node.children {
                    ff = ff.child(self.render_node(child, &eid, window, cx, view));
                }
                ff.into_any_element()
            }
            "dashboard/AlertList" => {
                let now = Timestamp::UNIX_EPOCH;
                let items: Vec<MonitorAlert> = extract_item_objects(node)
                    .into_iter()
                    .enumerate()
                    .map(|(i, m)| MonitorAlert {
                        key: format!("alert-{i}").into(),
                        title: m
                            .get("title")
                            .or_else(|| m.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or("Alert")
                            .to_owned()
                            .into(),
                        source: m
                            .get("source")
                            .and_then(Value::as_str)
                            .unwrap_or("system")
                            .to_owned()
                            .into(),
                        severity: Severity::Warning,
                        state: AlertState::Firing,
                        since: now,
                    })
                    .collect();
                AlertList::new(eid, items, now).into_any_element()
            }
            "dashboard/EventStream" => {
                let now = Timestamp::UNIX_EPOCH;
                let events: Vec<StreamEvent> = extract_item_objects(node)
                    .into_iter()
                    .enumerate()
                    .map(|(i, m)| StreamEvent {
                        key: format!("ev-{i}").into(),
                        at: now,
                        kind: m
                            .get("kind")
                            .or_else(|| m.get("source"))
                            .and_then(Value::as_str)
                            .unwrap_or("app")
                            .to_owned()
                            .into(),
                        text: m
                            .get("text")
                            .or_else(|| m.get("message"))
                            .or_else(|| m.get("title"))
                            .and_then(Value::as_str)
                            .unwrap_or("Event")
                            .to_owned()
                            .into(),
                        tone: Tone::Info,
                    })
                    .collect();
                EventStream::new(eid, events, now).into_any_element()
            }
            "charts/RadarChart"
            | "charts/FunnelChart"
            | "charts/Bullet Chart"
            | "charts/WaterfallChart"
            | "charts/Histogram" => render_ely_chart(kind, node, &eid, cx),
            "project/Burndown Chart" => {
                let first = prop_str(node, "start")
                    .and_then(|value| value.trim().parse::<Date>().ok())
                    .unwrap_or_else(|| jiff::civil::date(2026, 11, 1));
                let last = prop_str(node, "end")
                    .and_then(|value| value.trim().parse::<Date>().ok())
                    .filter(|end| *end > first)
                    .unwrap_or_else(|| first.checked_add(9_i32.days()).expect("valid sprint end"));
                let remaining_limit = last
                    .since(first)
                    .ok()
                    .map(|span| span.get_days().saturating_add(1) as usize)
                    .unwrap_or(1);
                let remaining: Vec<f64> = node
                    .props
                    .get("remaining")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_f64)
                    .filter(|value| {
                        value.is_finite()
                            && *value >= 0.0
                            && *value <= ely_gpui_component::charts::LIMIT
                    })
                    .collect();
                if remaining.len() > remaining_limit {
                    return Some(
                        v_stack()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("burndown-{id}")
                            })
                            .gap_2()
                            .child(Heading::new(
                                2,
                                prop_str(node, "title").unwrap_or_else(|| "Sprint burndown".into()),
                            ))
                            .child(Caption::new(
                                "Burndown remaining observations exceed sprint days.",
                            ))
                            .into_any_element(),
                    );
                }
                let scope = prop_f64(node, "scope")
                    .or_else(|| prop_f64(node, "max"))
                    .or_else(|| remaining.iter().copied().reduce(f64::max))
                    .filter(|value| {
                        value.is_finite()
                            && *value > 0.0
                            && *value <= ely_gpui_component::charts::LIMIT
                    })
                    .unwrap_or(30.0);
                let mut chart = BurndownChart::new(eid, first, last, scope).left(remaining);
                if let Some(today) =
                    prop_str(node, "today").and_then(|value| value.trim().parse::<Date>().ok())
                {
                    chart = chart.today(today);
                }
                let title = prop_str(node, "title").unwrap_or_else(|| "Sprint burndown".into());
                let node_id = node.id.clone();
                let mut host = v_stack()
                    .debug_selector({
                        let id = node.id.clone();
                        move || format!("burndown-{id}")
                    })
                    .gap_2()
                    .child(
                        div()
                            .debug_selector({
                                let id = node_id.clone();
                                move || format!("burndown-title-{id}")
                            })
                            .child(Heading::new(2, title)),
                    )
                    .when_some(prop_str(node, "content"), |host, content| {
                        host.child(
                            div()
                                .debug_selector({
                                    let id = node_id.clone();
                                    move || format!("burndown-content-{id}")
                                })
                                .child(Paragraph::new(content)),
                        )
                    })
                    .child(chart);
                if let Some(value) = prop_str(node, "value") {
                    host = host.child(
                        div()
                            .debug_selector({
                                let id = node_id.clone();
                                move || format!("burndown-value-{id}")
                            })
                            .child(Caption::new(format!("Current remaining: {value}"))),
                    );
                }
                host.when(disabled, |host| host.opacity(0.5))
                    .into_any_element()
            }
            "feedback/SavingIndicator" => {
                let saving = prop_bool(node, "saving") || prop_bool(node, "loading");
                SavingIndicator::new(
                    eid,
                    if saving {
                        SaveState::Saving
                    } else {
                        SaveState::Saved
                    },
                )
                .into_any_element()
            }
            "motion/ProgressRing" => {
                let val = prop_f64(node, "value").unwrap_or(0.6).clamp(0.0, 1.0) as f32;
                ProgressRing::new(eid, val).into_any_element()
            }
            "motion/Skeleton" => SkeletonText::new(eid, 3).into_any_element(),
            "forms/EyeDropper" => {
                color_sampling::render(self, node, &eid, &state_key, window, cx, view)
            }
            "forms/ColorSwatch" => {
                let raw_sel = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "value"))
                    .unwrap_or_default();
                let choices = extract_choices(node);
                if choices.is_empty() {
                    let swatches = node.props.get("swatches").and_then(Value::as_array)
                        .filter(|items| !items.is_empty()).cloned()
                        .unwrap_or_else(|| vec![json!({"value":raw_sel,"label":prop_str(node,"label").unwrap_or_default(),"selected":prop_bool(node,"selected")})]);
                    let mut row = h_stack().gap_2().flex_wrap();
                    for (index, item) in swatches.iter().enumerate() {
                        let value = item
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        let label = item
                            .get("label")
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty())
                            .unwrap_or(value);
                        let selected = item
                            .get("selected")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        row = row.child(
                            div()
                                .id(SharedString::from(format!("{eid}-static-{index}")))
                                .role(gpui::Role::Image)
                                .aria_label(label.to_owned())
                                .aria_description(if selected { "Selected color" } else { "Color" })
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("cat-static-swatch-{id}-{index}")
                                })
                                .size(px(32.))
                                .rounded_full()
                                .bg(parse_color_hsla(value, Hsla::default()))
                                .when(selected, |cell| {
                                    cell.border_2().border_color(cx.theme().colors.fg)
                                }),
                        );
                    }
                    return Some(
                        v_stack()
                            .gap_2()
                            .child(row)
                            .when_some(prop_str(node, "caption"), |host, caption| {
                                host.child(Caption::new(caption))
                            })
                            .into_any_element(),
                    );
                }
                let mut row = h_stack().gap_2().flex_wrap();
                for (ix, ch) in choices.into_iter().enumerate() {
                    let val = ch.value.to_string();
                    let selected = raw_sel.eq_ignore_ascii_case(&val);
                    let color = parse_color_hsla(&val, Hsla::default());
                    let swatch_disabled = disabled;
                    let v = view.clone();
                    let sk = state_key.clone();
                    let ntype = node.node_type.clone();
                    row = row.child(
                        div()
                            .debug_selector({
                                let id = node.id.clone();
                                move || format!("cat-color-swatch-{id}-{ix}")
                            })
                            .child(
                                ColorSwatch::new(
                                    SharedString::from(format!("{eid}-sw-{ix}")),
                                    color,
                                )
                                .selected(selected)
                                .disabled(swatch_disabled)
                                .tooltip(ch.label)
                                .on_click(move |_, cx| {
                                    let _ = v.update(cx, |this, cx| {
                                        this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                                    });
                                }),
                            ),
                    );
                }
                v_stack()
                    .gap_2()
                    .child(row)
                    .when_some(prop_str(node, "caption"), |host, caption| {
                        host.child(Caption::new(caption))
                    })
                    .into_any_element()
            }
            "forms/InlineForm" => {
                let mut form = InlineForm::new();
                let fields = node
                    .props
                    .get("fields")
                    .or_else(|| {
                        node.props
                            .get("items")
                            .filter(|_| node.node_type == "forms/InlineForm")
                    })
                    .and_then(Value::as_array);
                for (index, field) in fields.into_iter().flatten().enumerate() {
                    let field_key = format!("{}:field-{index}", node.id);
                    let label = field
                        .get("label")
                        .and_then(Value::as_str)
                        .or_else(|| field.get("name").and_then(Value::as_str))
                        .unwrap_or("Field");
                    let field_disabled = disabled
                        || readonly
                        || field.get("disabled").and_then(Value::as_bool) == Some(true)
                        || field.get("readonly").and_then(Value::as_bool) == Some(true);
                    let mut control =
                        FormField::new(SharedString::from(format!("{eid}-field-{index}")), label);
                    if field.get("required").and_then(Value::as_bool) == Some(true) {
                        control = control.required();
                    }
                    if let Some(description) = field
                        .get("description")
                        .or_else(|| field.get("hint"))
                        .and_then(Value::as_str)
                    {
                        control = control.description(description);
                    }
                    if let Some(error) = field.get("error").and_then(Value::as_str) {
                        control = control.error(error);
                    }
                    if let Some(input_entity) = self.inputs.get(&field_key) {
                        control = control.child(
                            div()
                                .debug_selector({
                                    let id = node.id.clone();
                                    move || format!("inline-form-{id}-input-{index}")
                                })
                                .child(Input::new(input_entity)),
                        );
                    } else if field_disabled {
                        control = control.child(Caption::new(
                            self.values
                                .get(&field_key)
                                .and_then(Value::as_str)
                                .unwrap_or_default(),
                        ));
                    }
                    form = form.child(
                        div()
                            .debug_selector({
                                let selector = format!("inline-form-{}-field-{index}", node.id);
                                move || selector
                            })
                            .child(control),
                    );
                }
                let label = prop_str(node, "actionLabel").unwrap_or_else(|| "Apply".into());
                let v = view.clone();
                let nid = node.id.clone();
                form.child(
                    Button::new(eid, label)
                        .primary()
                        .disabled(disabled || readonly)
                        .on_click(move |_, _, cx| {
                            let _ = v.update(cx, |this, cx| this.submit(&nid, cx));
                        }),
                )
                .into_any_element()
            }
            "forms/UnitInput" => {
                return crate::catalogue_ext::remaining_aliases::render(
                    "forms/CurrencyInput",
                    node,
                    &eid,
                    &state_key,
                    self,
                    window,
                    cx,
                    view,
                );
            }
            "forms/PathInput" => {
                if let Some(input_entity) = self.inputs.get(&state_key) {
                    div().w_full().min_w_0().max_w_full().child(
                        PathInput::new(eid, input_entity).disabled(disabled),
                    )
                    .into_any_element()
                } else {
                    Label::new(prop_str(node, "value").unwrap_or_else(|| "/".into()))
                        .into_any_element()
                }
            }
            "lists/TreeSelect" => {
                let nodes = parse_tree_nodes(
                    node.props
                        .get("items")
                        .and_then(Value::as_array)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                );
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                TreeSelect::new(eid, nodes)
                    .on_change(move |picked, _, cx| {
                        let val = picked.to_string();
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(val), cx);
                        });
                    })
                    .into_any_element()
            }
            "lists/SelectableList"
            | "lists/List"
            | "lists/DirectoryListing"
            | "lists/GroupedList"
            | "lists/Outline" => list_family::render(kind, node, eid, &state_key, self, view),
            "navigation/BackForwardNavigation" => {
                let choices = extract_choices(node);
                let safe = if choices.is_empty() {
                    vec![Choice::new("home", "Home"), Choice::new("next", "Detail")]
                } else {
                    choices
                };
                let seeded = extract_item_objects(node)
                    .iter()
                    .position(|o| o.get("selected").and_then(Value::as_bool) == Some(true))
                    .unwrap_or(0);
                let cur = self
                    .values
                    .get(&state_key)
                    .and_then(value_to_f64)
                    .map(|n| n as usize)
                    .unwrap_or(seeded)
                    .min(safe.len().saturating_sub(1));
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                BackForwardNavigation::new(eid, safe, cur)
                    .disabled(prop_disabled(node))
                    .on_go(move |ix, _, cx| {
                        let _ = v.update(cx, |this, cx| {
                            this.trigger_event(&sk, &ntype, "change", json!(ix), cx);
                        });
                    })
                    .into_any_element()
            }
            "navigation/LoadMore" | "motion/LoadMore" => {
                return Some(crate::catalogue_ext::paging::more(
                    node, &eid, &state_key, self, window, cx, view,
                ));
            }
            "project/PriorityIndicator" => PriorityIndicator::new(eid, Priority::High)
                .labeled()
                .into_any_element(),
            "shell/StatusBar" => StatusBar::new()
                .left(
                    StatusBarItem::new(eid)
                        .label(prop_str(node, "status").unwrap_or_else(|| "Ready".into())),
                )
                .into_any_element(),
            "shell/TitleBar" => TitleBar::new(eid)
                .title(non_empty_or(&best_title(node), "Window"))
                .into_any_element(),
            "shell/TabBar" => {
                let disabled = prop_disabled(node);
                let mut bar = TabBar::new(eid);
                for ch in extract_choices(node) {
                    bar = bar.tab(WindowTab::new(ch.value, ch.label));
                }
                let selected = self
                    .values
                    .get(&state_key)
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or_else(|| prop_str(node, "selected"))
                    .or_else(|| {
                        extract_item_objects(node).iter().find_map(|item| {
                            (item.get("selected").and_then(Value::as_bool) == Some(true))
                                .then(|| {
                                    item.get("value")
                                        .or_else(|| item.get("id"))
                                        .or_else(|| item.get("label"))
                                        .and_then(Value::as_str)
                                        .map(ToOwned::to_owned)
                                })
                                .flatten()
                        })
                    });
                if let Some(sel) = selected {
                    bar = bar.selected(sel.to_owned());
                }
                bar = bar.disabled(disabled);
                let v1 = view.clone();
                let sk1 = state_key.clone();
                let nt1 = node.node_type.clone();
                let v2 = view.clone();
                let nid2 = node.id.clone();
                let nt2 = node.node_type.clone();
                bar.on_select(move |key, _, cx| {
                    let _ = v1.update(cx, |this, cx| {
                        this.trigger_event(&sk1, &nt1, "change", json!(key.to_string()), cx);
                    });
                })
                .on_close(move |key, _, cx| {
                    let _ = v2.update(cx, |this, cx| {
                        this.trigger_event(
                            &nid2,
                            &nt2,
                            "ely:action",
                            json!({"close": key.as_ref()}),
                            cx,
                        );
                    });
                })
                .into_any_element()
            }
            "terminal/AnsiText" => {
                let spans = node
                    .props
                    .get("ansiSpans")
                    .and_then(Value::as_array)
                    .filter(|spans| !spans.is_empty());
                let source = spans.map_or_else(
                    || {
                        prop_str(node, "output")
                            .or_else(|| best_body(node))
                            .or_else(|| prop_str(node, "value"))
                            .unwrap_or_default()
                    },
                    |spans| {
                        let mut source = String::new();
                        for span in spans {
                            let Some(text) = span.get("text").and_then(Value::as_str) else {
                                continue;
                            };
                            let tone = span
                                .get("tone")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .trim()
                                .to_ascii_lowercase();
                            let mut codes = match tone.as_str() {
                                "0" => "30".to_owned(),
                                "1" | "red" => "31".to_owned(),
                                "2" | "green" => "32".to_owned(),
                                "3" => "33".to_owned(),
                                "4" => "34".to_owned(),
                                "5" => "35".to_owned(),
                                "6" => "36".to_owned(),
                                "7" => "37".to_owned(),
                                "8" => "90".to_owned(),
                                "9" => "91".to_owned(),
                                "10" => "92".to_owned(),
                                "11" => "93".to_owned(),
                                "12" => "94".to_owned(),
                                "13" => "95".to_owned(),
                                "14" => "96".to_owned(),
                                "15" => "97".to_owned(),
                                "bold" => "1".to_owned(),
                                "dim" => "2".to_owned(),
                                "italic" => "3".to_owned(),
                                "underline" => "4".to_owned(),
                                "inverse" => "7".to_owned(),
                                "struck" => "9".to_owned(),
                                "pass" => "38;2;23;33;28;48;2;117;183;152".to_owned(),
                                "fail" => "38;2;255;255;255;48;2;204;119;113".to_owned(),
                                "skip" => "38;2;39;33;22;48;2;213;184;120".to_owned(),
                                _ => String::new(),
                            };
                            if let Some(color) = span.get("color").and_then(Value::as_str) {
                                if color.len() == 7
                                    && color.starts_with('#')
                                    && color[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
                                {
                                    if let (Ok(red), Ok(green), Ok(blue)) = (
                                        u8::from_str_radix(&color[1..3], 16),
                                        u8::from_str_radix(&color[3..5], 16),
                                        u8::from_str_radix(&color[5..7], 16),
                                    ) {
                                        codes = format!("38;2;{red};{green};{blue}");
                                    }
                                }
                            }
                            if !codes.is_empty() {
                                source.push_str("\x1b[");
                                source.push_str(&codes);
                                source.push('m');
                            }
                            source.push_str(text);
                            if !codes.is_empty() {
                                source.push_str("\x1b[0m");
                            }
                        }
                        source
                    },
                );
                div()
                    .id(eid.clone())
                    .role(gpui::Role::Group)
                    .aria_label("ANSI output")
                    .debug_selector(|| "terminal-ansi-text".into())
                    .child(AnsiText::new(source))
                    .into_any_element()
            }
            "typography/Heading" => {
                let headings = typography_headings(node);
                if headings.is_empty() {
                    Heading::new(
                        typography_heading_level(node.props.get("level")),
                        non_empty_or(&typography_text(node), "Heading"),
                    )
                    .into_any_element()
                } else {
                    v_stack()
                        .children(
                            headings
                                .into_iter()
                                .map(|(level, text)| Heading::new(level, text)),
                        )
                        .into_any_element()
                }
            }
            "typography/Title" => v_stack()
                .gap_1()
                .child(Title::new(non_empty_or(
                    &prop_str(node, "value").unwrap_or_default(),
                    "Title",
                )))
                .children(
                    prop_str(node, "text")
                        .filter(|text| !text.is_empty())
                        .map(Subtitle::new),
                )
                .into_any_element(),
            "typography/Subtitle" => {
                Subtitle::new(non_empty_or(&typography_text(node), "Subtitle")).into_any_element()
            }
            "typography/Label" => {
                if let Some(labels) = node.props.get("labels").and_then(Value::as_array) {
                    v_stack()
                        .gap_1()
                        .children(labels.iter().filter_map(Value::as_str).enumerate().map(
                            |(index, label)| {
                                div()
                                    .debug_selector({
                                        let selector =
                                            format!("typography-label-{}-{index}-{label}", node.id);
                                        move || selector
                                    })
                                    .child(Label::new(label))
                            },
                        ))
                        .into_any_element()
                } else {
                    return Some(self.render_text_input_node(
                        node, &eid, &state_key, disabled, readonly, cx, view,
                    ));
                }
            }
            "typography/Caption" => Caption::new(typography_text(node)).into_any_element(),
            "typography/Overline" => {
                Overline::new(non_empty_or(&typography_label(node), "SECTION")).into_any_element()
            }
            "typography/Paragraph" => Paragraph::new(typography_text(node)).into_any_element(),
            "typography/Blockquote" => Blockquote::new()
                .child(Paragraph::new(typography_text(node)))
                .into_any_element(),
            "typography/ExternalLink" | "typography/Link" => {
                let label = non_empty_or(&best_label(node), "Open");
                let before = prop_str(node, "before").filter(|text| !text.is_empty());
                let after = prop_str(node, "after").filter(|text| !text.is_empty());
                let v = view.clone();
                let nid = node.id.clone();
                let ntype = node.node_type.clone();
                let target = prop_str(node, "href").unwrap_or_else(|| label.clone());
                let link = Link::new(eid, label, move |_, _, cx| {
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&nid, &ntype, "click", json!(target), cx);
                    });
                })
                .disabled(disabled)
                .debug_selector({
                    let selector = format!("typography-link-{}", node.id);
                    move || selector
                });
                let before = before.map(|text| {
                    let selector = format!("typography-link-before-{}", node.id);
                    div()
                        .debug_selector(move || selector.clone())
                        .flex_none()
                        .max_w_full()
                        .child(Paragraph::new(text))
                });
                let after = after.map(|text| {
                    let selector = format!("typography-link-after-{}", node.id);
                    div()
                        .debug_selector(move || selector.clone())
                        .flex_none()
                        .max_w_full()
                        .child(Paragraph::new(text))
                });
                let link_selector = format!("typography-link-fragment-{}", node.id);
                h_stack()
                    .flex_wrap()
                    .gap_1()
                    .items_center()
                    .children(before)
                    .child(
                        div()
                            .debug_selector(move || link_selector.clone())
                            .flex_none()
                            .max_w_full()
                            .child(link),
                    )
                    .children(after)
                    .into_any_element()
            }
            "typography/Latex" => {
                if let Some(latexes) = node.props.get("latexes").and_then(Value::as_array) {
                    let mut stack = v_stack().gap_2();
                    for (index, latex) in latexes.iter().enumerate() {
                        let value = latex
                            .get("value")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        let label = latex
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        stack = stack.child(
                            div()
                                .debug_selector({
                                    let selector =
                                        format!("typography-latex-{}-{index}-{label}", node.id);
                                    move || selector
                                })
                                .child(render_latex(value))
                                .child(Caption::new(label)),
                        );
                    }
                    if let Some(source) =
                        prop_str(node, "latexSource").filter(|source| !source.is_empty())
                    {
                        stack = stack.child(Code::new(source));
                    }
                    stack.into_any_element()
                } else {
                    render_latex(
                        &best_body(node)
                            .or_else(|| prop_str(node, "value"))
                            .unwrap_or_else(|| "x^2".into()),
                    )
                }
            }
            "typography/AnimatedNumber" => {
                if let Some(numbers) = node.props.get("animatedNumbers").and_then(Value::as_array) {
                    let mut stack = ely_gpui_component::layout::v_stack().gap_2();
                    for (index, number) in numbers.iter().enumerate() {
                        let value = number.get("value").and_then(value_to_f64).unwrap_or(0.0);
                        let decimals = number
                            .get("decimals")
                            .and_then(value_to_f64)
                            .unwrap_or(0.0)
                            .clamp(0.0, 12.0) as usize;
                        let count_up = number.get("mode").and_then(Value::as_str) == Some("count");
                        let from = number.get("from").and_then(value_to_f64);
                        let duration =
                            number.get("duration").and_then(value_to_f64).map(|millis| {
                                Duration::from_millis(millis.clamp(0.0, 10_000.0) as u64)
                            });
                        let values = number.get("values").and_then(Value::as_str).map(|raw| {
                            raw.split(',')
                                .filter_map(|value| value.trim().parse::<f64>().ok())
                                .collect::<Vec<_>>()
                        });
                        let label = number
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        stack = stack.child(
                            div()
                                .debug_selector({
                                    let selector =
                                        format!("typography-animated-{}-{index}-{label}", node.id);
                                    move || selector
                                })
                                .flex()
                                .gap_2()
                                .child({
                                    let mut animated = AnimatedNumber::new(
                                        gpui::ElementId::from(format!("{eid}-animated-{index}")),
                                        value,
                                    )
                                    .decimals(decimals);
                                    if count_up {
                                        animated = animated.count_up();
                                    }
                                    if let Some(from) = from {
                                        animated = animated.from(from);
                                    }
                                    if let Some(duration) = duration {
                                        animated = animated.duration(duration);
                                    }
                                    if let Some(values) = values {
                                        animated = animated.values(values);
                                    }
                                    animated
                                })
                                .child(Label::new(label)),
                        );
                    }
                    stack.into_any_element()
                } else {
                    let value = prop_f64(node, "value").unwrap_or(0.0);
                    let mut animated = AnimatedNumber::new(eid, value).decimals(
                        prop_f64(node, "decimals").unwrap_or(0.0).clamp(0.0, 12.0) as usize,
                    );
                    if prop_str(node, "mode").as_deref() == Some("count") {
                        animated = animated.count_up();
                    }
                    if let Some(from) = prop_f64(node, "from") {
                        animated = animated.from(from);
                    }
                    if let Some(duration) = prop_f64(node, "duration") {
                        animated = animated
                            .duration(Duration::from_millis(duration.clamp(0.0, 10_000.0) as u64));
                    }
                    if let Some(values) = prop_str(node, "values") {
                        animated = animated.values(
                            values
                                .split(',')
                                .filter_map(|value| value.trim().parse::<f64>().ok()),
                        );
                    }
                    animated.into_any_element()
                }
            }
            "typography/Highlight" => {
                let query = prop_str(node, "query").unwrap_or_default();
                if let Some(text) = best_body(node) {
                    Highlight::matching(text, &query).into_any_element()
                } else {
                    let value = prop_str(node, "value").unwrap_or_default();
                    let marked = if query.is_empty() {
                        Highlight::new(value.clone(), vec![0..value.len()])
                    } else {
                        Highlight::matching(value, &query)
                    };
                    h_stack()
                        .gap_1()
                        .items_center()
                        .child(Label::new(best_label(node)))
                        .child(marked)
                        .into_any_element()
                }
            }
            "typography/Emoji" => {
                if let Some(emojis) = node.props.get("emojis").and_then(Value::as_array) {
                    v_stack()
                        .gap_2()
                        .children(emojis.iter().enumerate().map(|(index, emoji)| {
                            let value = emoji
                                .get("value")
                                .and_then(Value::as_str)
                                .unwrap_or_default();
                            let text = emoji
                                .get("text")
                                .and_then(Value::as_str)
                                .unwrap_or_default();
                            let alt = emoji.get("alt").and_then(Value::as_str).unwrap_or(text);
                            let size = emoji_size(emoji.get("size").and_then(Value::as_str));
                            div()
                                .id(gpui::ElementId::from(format!("{eid}-emoji-{index}")))
                                .aria_label(alt)
                                .debug_selector({
                                    let selector =
                                        format!("typography-emoji-{}-{index}-{text}", node.id);
                                    move || selector
                                })
                                .flex()
                                .gap_2()
                                .items_center()
                                .child(Emoji::new(value).size(size))
                                .child(Caption::new(text))
                        }))
                        .into_any_element()
                } else {
                    let text = prop_str(node, "text").unwrap_or_default();
                    let alt = prop_str(node, "alt").unwrap_or_else(|| text.clone());
                    h_stack()
                        .id(gpui::ElementId::from(format!("{eid}-emoji")))
                        .aria_label(alt)
                        .gap_2()
                        .items_center()
                        .child(
                            Emoji::new(prop_str(node, "value").unwrap_or_else(|| "✨".into()))
                                .size(emoji_size(prop_str(node, "size").as_deref())),
                        )
                        .children(
                            prop_str(node, "text")
                                .filter(|text| !text.is_empty())
                                .map(Caption::new),
                        )
                        .into_any_element()
                }
            }
            "misc/Clock" => Clock::new(eid).into_any_element(),
            "misc/Stopwatch" => Stopwatch::new(eid).disabled(disabled).into_any_element(),
            "misc/Calculator" => Calculator::new(eid).disabled(disabled).into_any_element(),
            "misc/Poll" => {
                let q = non_empty_or(&best_title(node), "Poll");
                let opts: Vec<String> = extract_choices(node)
                    .into_iter()
                    .map(|c| c.label.to_string())
                    .collect();
                let opts = if opts.is_empty() {
                    vec!["Yes".into(), "No".into()]
                } else {
                    opts
                };
                let v = view.clone();
                let sk = state_key.clone();
                let ntype = node.node_type.clone();
                Poll::new(eid, q, opts, move |idx, _, cx| {
                    if disabled {
                        return;
                    }
                    let _ = v.update(cx, |this, cx| {
                        this.trigger_event(&sk, &ntype, "change", json!(idx), cx);
                    });
                })
                .disabled(disabled)
                .into_any_element()
            }
            _ => {
                return crate::catalogue_ext::render(
                    kind, node, &eid, &state_key, self, window, cx, view,
                );
            }
        };
        Some(el)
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

struct HeldTableSearch {
    entity: Entity<TextInput>,
    _subscription: Subscription,
}

#[derive(Clone, Default)]
struct TableUiState {
    filter: String,
    page_size: usize,
    selected: Vec<SharedString>,
    hidden_columns: Vec<SharedString>,
    compact: bool,
}

fn held_table_search(
    window_key: impl Into<SharedString>,
    table_state_key: &str,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Entity<TextInput> {
    let window_key = window_key.into();
    let table_state_key = table_state_key.to_owned();
    let owner = view.clone();
    let held = window.use_keyed_state(window_key, cx, |window, cx| {
        let entity = cx.new(|cx| {
            let mut input = TextInput::new(window, cx)
                .label("Search rows")
                .placeholder("Search");
            input.set_disabled(disabled, cx);
            input
        });
        let subscription = cx.subscribe(&entity, move |_, input, event: &InputEvent, cx| {
            if *event == InputEvent::Changed {
                let _ = owner.update(cx, |this, cx| {
                    if !table_interactions_enabled(this, &table_state_key) {
                        return;
                    }
                    // Search is native-local table state, not a submitted value.
                    cx.notify();
                });
            }
        });
        HeldTableSearch {
            entity,
            _subscription: subscription,
        }
    });
    let entity = held.read(cx).entity.clone();
    if entity.read(cx).is_disabled() != disabled {
        entity.update(cx, |input, cx| input.set_disabled(disabled, cx));
    }
    entity
}

pub(crate) fn render_data_table(
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let col_labels: Vec<String> = node
        .props
        .get("columns")
        .and_then(Value::as_array)
        .map(|cols| {
            cols.iter()
                .enumerate()
                .map(|(i, c)| {
                    c.as_str()
                        .map(ToOwned::to_owned)
                        .or_else(|| {
                            c.get("label")
                                .or_else(|| c.get("title"))
                                .or_else(|| c.get("name"))
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                        })
                        .unwrap_or_else(|| format!("Column {}", i + 1))
                })
                .collect()
        })
        .filter(|cols: &Vec<String>| !cols.is_empty())
        .unwrap_or_else(|| vec!["Item".into(), "Value".into()]);

    let columns: Vec<Column> = col_labels
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let column = Column::new(format!("col-{i}"), title.clone());
            if disabled { column.unsorted() } else { column }
        })
        .collect();
    let col_count = columns.len();
    let toolbar_columns: Vec<(SharedString, SharedString)> = col_labels
        .iter()
        .enumerate()
        .map(|(index, label)| (format!("col-{index}").into(), label.clone().into()))
        .collect();

    let rows: Vec<Row> = node
        .props
        .get("rows")
        .and_then(Value::as_array)
        .map(|raw_rows| {
            let mut used_keys = BTreeSet::new();
            raw_rows
                .iter()
                .enumerate()
                .map(|(r_idx, r)| {
                    let mut cells: Vec<Cell> = if let Some(arr) = r.as_array() {
                        arr.iter().map(json_to_data_table_cell).collect()
                    } else if let Some(arr) = r.get("cells").and_then(Value::as_array) {
                        arr.iter().map(json_to_data_table_cell).collect()
                    } else {
                        vec![json_to_data_table_cell(r)]
                    };
                    cells.resize(col_count, Cell::Empty);
                    if let Some(row) = r.as_object() {
                        apply_table_row_cells(row, &mut cells);
                    }
                    if prop_bool(node, "paged")
                        && let Some(Cell::Text(status)) = cells.get(1)
                        && !status.is_empty()
                    {
                        let tone = match status.as_ref() {
                            "Live" => Tone::Success,
                            "Review" => Tone::Warning,
                            _ => Tone::Neutral,
                        };
                        cells[1] = Cell::Tag(status.clone(), tone);
                    }
                    let key = stable_table_row_key(r, r_idx, &mut used_keys);
                    Row::new(key, cells)
                })
                .collect()
        })
        .unwrap_or_default();

    let paged = prop_bool(node, "paged");
    if !paged {
        let table_id = SharedString::from(format!("{eid}-table"));
        return div()
            .id((gpui::ElementId::from(table_id.clone()), "scroll"))
            .debug_selector(|| "data-table-scroll".into())
            .w_full()
            .min_w_0()
            .overflow_x_scroll()
            .child(
                DataTable::new(table_id, columns)
                    .rows(rows)
                    .fit_content(true)
                    .disabled(disabled),
            )
            .into_any_element();
    }

    let source_page_size = prop_f64(node, "pageSize")
        .and_then(table_positive_usize)
        .unwrap_or(8);
    let ui = window.use_keyed_state(SharedString::from(format!("{eid}-table-ui")), cx, |_, _| {
        TableUiState {
            page_size: source_page_size,
            ..Default::default()
        }
    });
    let ui_state = ui.read(cx).clone();
    let search = held_table_search(
        SharedString::from(format!("{eid}-search-state")),
        state_key,
        disabled,
        window,
        cx,
        view,
    );
    let filter = ui_state.filter;
    let page_size = ui_state.page_size;
    let selected = ui_state.selected;
    let hidden_columns = ui_state.hidden_columns;
    let filter_column = table_filter_column(node, col_count);
    let primary_filter_column = node.props.get("filterColumn").cloned().unwrap_or(json!(1));
    let filter_options = table_filter_choices(node.props.get("filterOptions"));
    let query = search.read(cx).text().to_owned();
    let compact = ui_state.compact;
    let mut table = DataTable::new(SharedString::from(format!("{eid}-table")), columns)
        .rows(rows)
        .fit_content(true);

    table = table.query(query);
    table = table.density(if compact {
        ely_gpui_component::theme::Density::Compact
    } else {
        ely_gpui_component::theme::Density::Standard
    });
    table = table
        .paged(page_size)
        .selected(selected)
        .hidden(hidden_columns.clone())
        .natural_text_sort(true)
        .disabled(disabled);
    if let Some(footer) = node.props.get("footer").and_then(Value::as_array) {
        let mut footer_cells = vec![Cell::Empty; col_count];
        for (index, value) in footer.iter().enumerate() {
            let Some(cell) = footer_cells.get_mut(index + 3) else {
                break;
            };
            // Primary footer values are caller text, not computed aggregates.
            *cell = Cell::Text(json_to_display_text(value).into());
        }
        table = table.footer_cells(footer_cells);
    }
    let filter_match = filter.trim();
    if let Some(filter_column) = filter_column.filter(|_| !filter_match.is_empty()) {
        table = table.filters(
            [FilterRule {
                column: format!("col-{filter_column}").into(),
                test: TableTest::Contains,
                value: filter_match.to_owned().into(),
            }],
            false,
        );
    } else if !filter_match.is_empty() {
        // Browser rows expose the selection checkbox at cell zero. A nonempty
        // filter at zero, fractional, or absent DOM cell index matches nothing.
        table = table.rows(Vec::<Row>::new());
    }
    let owner = view.clone();
    let selection_ui = ui.clone();
    let event_node_id = node.id.clone();
    let event_type = node.node_type.clone();
    let event_state_key = state_key.to_owned();
    table = table.on_select(move |keys, _, cx| {
        let _ = owner.update(cx, |this, cx| {
            if !table_interactions_enabled(this, &event_state_key) {
                return;
            }
            selection_ui.update(cx, |state, cx| {
                state.selected = keys.to_vec();
                cx.notify();
            });
            emit_table_change(
                this,
                &event_node_id,
                &event_type,
                json!({"action": "select-rows", "count": keys.len()}),
                cx,
            );
        });
    });
    let page_owner = view.clone();
    let page_node_id = node.id.clone();
    let page_type = node.node_type.clone();
    let page_state_key = state_key.to_owned();
    table = table.on_page_change(move |page, page_size, _, cx| {
        let _ = page_owner.update(cx, |this, cx| {
            if !table_interactions_enabled(this, &page_state_key) {
                return;
            }
            emit_table_change(
                this,
                &page_node_id,
                &page_type,
                json!({"action": "page", "page": page, "pageSize": page_size}),
                cx,
            );
        });
    });

    let mut controls = h_stack().w_full().min_w_0().flex_wrap().gap_2();
    controls = controls.child(
        div()
            .debug_selector(|| "data-table-search".into())
            .w(gpui::rems(16.0))
            .min_w_0()
            .max_w_full()
            .child(SearchInput::new(
                (gpui::ElementId::from(eid.clone()), "search"),
                &search,
            )),
    );
    let owner = view.clone();
    let density_ui = ui.clone();
    let density_state_key = state_key.to_owned();
    controls = controls.child(
        Button::new((gpui::ElementId::from(eid.clone()), "density"), "Density")
            .debug_selector(|| "data-table-density".into())
            .disabled(disabled)
            .on_click(move |_, _, cx| {
                let _ = owner.update(cx, |this, cx| {
                    if !table_interactions_enabled(this, &density_state_key) {
                        return;
                    }
                    let next = !density_ui.read(cx).compact;
                    // Primary density is a local visual toggle, with no changed event.
                    density_ui.update(cx, |state, cx| {
                        state.compact = next;
                        cx.notify();
                    });
                    cx.notify();
                });
            }),
    );
    let mut choices = vec![Choice::new("", "All statuses")];
    choices.extend(filter_options);
    let owner = view.clone();
    let filter_ui = ui.clone();
    let event_node_id = node.id.clone();
    let event_type = node.node_type.clone();
    let event_state_key = state_key.to_owned();
    controls = controls.child(
        div()
            .debug_selector(|| "data-table-status-filter".into())
            .min_w_0()
            .max_w_full()
            .child(
                Select::new(
                    (gpui::ElementId::from(eid.clone()), "status-filter"),
                    choices,
                )
                .label("Status")
                .selected(filter)
                .disabled(disabled)
                .on_change(move |value, _, cx| {
                    let _ = owner.update(cx, |this, cx| {
                        if !table_interactions_enabled(this, &event_state_key) {
                            return;
                        }
                        let value = value.to_string();
                        filter_ui.update(cx, |state, cx| {
                            state.filter = value.clone();
                            cx.notify();
                        });
                        emit_table_change(
                            this,
                            &event_node_id,
                            &event_type,
                            json!({
                                "action": "filter",
                                "column": primary_filter_column,
                                "value": value,
                            }),
                            cx,
                        );
                    });
                }),
            ),
    );
    let owner = view.clone();
    let page_size_ui = ui.clone();
    let page_size_state_key = state_key.to_owned();
    controls = controls.child(
        div()
            .debug_selector(|| "data-table-page-size".into())
            .min_w_0()
            .max_w_full()
            .child(
                Select::new(
                    (gpui::ElementId::from(eid.clone()), "page-size"),
                    [
                        Choice::new("8", "8"),
                        Choice::new("16", "16"),
                        Choice::new("24", "24"),
                    ],
                )
                .label("Rows per page")
                .selected(page_size.to_string())
                .disabled(disabled)
                .on_change(move |value, _, cx| {
                    let Ok(size) = value.parse::<usize>() else {
                        return;
                    };
                    let _ = owner.update(cx, |this, cx| {
                        if !table_interactions_enabled(this, &page_size_state_key) {
                            return;
                        }
                        // Page size is primary-local table state, not an SDUI change event.
                        page_size_ui.update(cx, |state, cx| {
                            state.page_size = size;
                            cx.notify();
                        });
                        cx.notify();
                    });
                }),
            ),
    );
    let owner = view.clone();
    let hidden_columns_ui = ui.clone();
    let hidden_state_key = state_key.to_owned();
    controls = controls.child(
        TableToolbar::new((gpui::ElementId::from(eid.clone()), "columns"))
            .columns(toolbar_columns, hidden_columns, move |hidden, _, cx| {
                let _ = owner.update(cx, |this, cx| {
                    if !table_interactions_enabled(this, &hidden_state_key) {
                        return;
                    }
                    hidden_columns_ui.update(cx, |state, cx| {
                        state.hidden_columns = hidden.to_vec();
                        cx.notify();
                    });
                    cx.notify();
                });
            })
            .disabled(disabled),
    );

    v_stack()
        .w_full()
        .gap_2()
        .child(controls)
        .child(
            div()
                .debug_selector(|| "data-table-paged".into())
                .child(table),
        )
        .into_any_element()
}

/// Emits the primary `ely:change` contract without treating table-local state
/// as the node's submitted value.
fn emit_table_change(
    view: &mut CatalogueView,
    node_id: &str,
    component_type: &str,
    value: Value,
    cx: &mut Context<CatalogueView>,
) {
    if !table_interactions_enabled(view, node_id) {
        return;
    }
    view.push_event(CatalogueEvent {
        node_id: node_id.to_owned(),
        component_type: component_type.to_owned(),
        event: "ely:change".into(),
        value: value.clone(),
    });
    view.dispatch_actions(node_id, "ely:change", &value, cx);
    cx.notify();
}

fn table_positive_usize(value: f64) -> Option<usize> {
    if !value.is_finite() || value <= 0. {
        return None;
    }
    // Float-to-integer conversion is bounded before the cast. Fractions retain
    // the primary integer conversion and then gain the native table minimum.
    let value = value.trunc().min(usize::MAX as f64) as usize;
    Some(value.max(1))
}

fn table_interactions_enabled(view: &CatalogueView, state_key: &str) -> bool {
    let key = view.control_key(state_key);
    view.screen
        .as_ref()
        .and_then(|screen| runtime::find_node(&screen.root, &key))
        .is_some_and(|node| !view.control_is_disabled(node, &key))
}

fn table_filter_column(node: &ScreenNode, col_count: usize) -> Option<usize> {
    let raw = prop_f64(node, "filterColumn")
        .filter(|column| column.is_finite())
        // The primary non-paged toolbar filters the Status column.
        .unwrap_or(1.);
    // The primary paged template has a selection cell before data cells.
    (raw.fract() == 0. && (1.0..=col_count as f64).contains(&raw)).then(|| raw as usize - 1)
}

fn table_filter_choices(values: Option<&Value>) -> Vec<Choice> {
    values
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| {
            value
                .as_str()
                .map(|value| Choice::new(value, value))
                .or_else(|| {
                    let value = value.as_object()?;
                    let label = value
                        .get("label")
                        .or_else(|| value.get("title"))
                        .or_else(|| value.get("value"))
                        .and_then(Value::as_str)?;
                    let key = value
                        .get("value")
                        .or_else(|| value.get("id"))
                        .or_else(|| value.get("label"))
                        .and_then(Value::as_str)
                        .unwrap_or(label);
                    Some(Choice::new(key.to_owned(), label.to_owned()))
                })
        })
        .collect()
}

fn stable_table_row_key(row: &Value, index: usize, used: &mut BTreeSet<String>) -> String {
    let raw = row
        .get("key")
        .or_else(|| row.get("id"))
        .or_else(|| row.get("value"))
        .and_then(|value| {
            value
                .as_str()
                .map(ToOwned::to_owned)
                .or_else(|| value.as_i64().map(|value| value.to_string()))
        })
        .or_else(|| {
            row.get("cells")
                .and_then(Value::as_array)
                .and_then(|cells| cells.first())
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .filter(|key| !key.is_empty())
        .unwrap_or_else(|| format!("row-{index}"));
    if used.insert(raw.clone()) {
        raw
    } else {
        let mut collision = 0usize;
        loop {
            let key = if collision == 0 {
                format!("{raw}-{index}")
            } else {
                format!("{raw}-{index}-{collision}")
            };
            if used.insert(key.clone()) {
                return key;
            }
            collision = collision.saturating_add(1);
        }
    }
}

fn apply_table_row_cells(row: &serde_json::Map<String, Value>, cells: &mut [Cell]) {
    if let (Some(initials), Some(name)) = (
        row.get("initials").and_then(Value::as_str),
        row.get("cells")
            .and_then(Value::as_array)
            .and_then(|cells| cells.first())
            .map(json_to_display_text),
    ) && !initials.is_empty()
        && !name.is_empty()
    {
        cells[0] = Cell::PersonWithInitials {
            name: name.into(),
            initials: initials.into(),
        };
    }
    if let Some(tone) = row.get("growthTone").and_then(Value::as_str)
        && let Some(Cell::Text(value)) = cells.get(4)
    {
        cells[4] = Cell::Tag(value.clone(), data_tone(Some(tone)));
    }
    if let Some(points) = row.get("trend").and_then(Value::as_str) {
        if let Some(points) = table_svg_coordinates(points)
            && !points.is_empty()
            && cells.len() > 5
        {
            cells[5] = Cell::SvgCoordinateSpark(points);
        }
    }
    if let Some(quota) = row.get("quota").and_then(value_to_f64)
        && quota.is_finite()
        && quota != 0.
        && cells.len() > 6
    {
        cells[6] = Cell::ProgressPercent(quota);
    }
}

fn table_svg_coordinates(points: &str) -> Option<Vec<(f32, f32)>> {
    let values: Vec<f32> = points
        .split(|character: char| character == ',' || character.is_whitespace())
        .filter(|token| !token.is_empty())
        .map(str::parse::<f32>)
        .collect::<Result<_, _>>()
        .ok()?;
    if values.len() % 2 != 0 || values.iter().any(|value| !value.is_finite()) {
        return None;
    }
    Some(
        values
            .chunks_exact(2)
            .map(|pair| (pair[0], pair[1]))
            .collect(),
    )
}

fn json_to_display_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(value) => value.clone(),
        Value::Number(value) => value.to_string(),
        Value::Bool(value) => value.to_string(),
        Value::Object(values) => values
            .get("label")
            .or_else(|| values.get("text"))
            .or_else(|| values.get("value"))
            .map(json_to_display_text)
            .unwrap_or_default(),
        Value::Array(values) => format!("{} items", values.len()),
    }
}

fn render_data_table_static(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let labels = node
        .props
        .get("columns")
        .and_then(Value::as_array)
        .map(|columns| {
            columns
                .iter()
                .enumerate()
                .map(|(index, column)| {
                    column
                        .as_str()
                        .map(ToOwned::to_owned)
                        .or_else(|| {
                            column
                                .get("label")
                                .or_else(|| column.get("title"))
                                .or_else(|| column.get("name"))
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                        })
                        .unwrap_or_else(|| format!("Column {}", index + 1))
                })
                .collect::<Vec<_>>()
        })
        .filter(|columns| !columns.is_empty())
        .unwrap_or_else(|| vec!["Item".into(), "Value".into()]);
    let count = labels.len();
    let columns = labels
        .iter()
        .enumerate()
        .map(|(index, label)| Column::new(format!("col-{index}"), label.clone()))
        .collect::<Vec<_>>();
    let rows = node
        .props
        .get("rows")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .enumerate()
                .map(|(index, row)| {
                    let mut cells = row
                        .get("cells")
                        .and_then(Value::as_array)
                        .or_else(|| row.as_array())
                        .map(|cells| cells.iter().map(json_to_cell).collect::<Vec<_>>())
                        .unwrap_or_else(|| vec![json_to_cell(row)]);
                    cells.resize(count, Cell::Empty);
                    Row::new(format!("row-{index}"), cells)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    DataTable::new(SharedString::from(format!("{eid}-table")), columns)
        .rows(rows)
        .disabled(prop_bool(node, "disabled") || prop_bool(node, "readonly"))
        .into_any_element()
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
        Value::Object(map) => {
            let label = map
                .get("label")
                .or_else(|| map.get("text"))
                .or_else(|| map.get("value"))
                .and_then(Value::as_str)
                .unwrap_or("");
            Cell::Text(label.to_owned().into())
        }
        Value::Array(arr) => Cell::Text(format!("{} items", arr.len()).into()),
    }
}

/// DataTable cells follow the primary string renderer. In particular, JSON
/// numbers keep their caller-written decimal representation instead of the
/// native table's default whole-number formatting.
fn json_to_data_table_cell(v: &Value) -> Cell {
    match v {
        Value::Number(number) => Cell::Text(number.to_string().into()),
        _ => json_to_cell(v),
    }
}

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
            node.props.get("items").filter(|_| node.node_type == "forms/InlineForm")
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
    form.children.iter().chain(form.slots.values().flatten()).find_map(|node| {
        match node.node_type.as_str() {
            "form" | "basic/form" => None,
            "buttons/SubmitButton" => Some(node),
            kind if (matches!(kind, "button" | "basic/button") || kind.ends_with("Button"))
                && prop_str(node, "type").as_deref() == Some("submit") => Some(node),
            _ => default_submit_button(node),
        }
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

pub(crate) fn render_ely_chart(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    cx: &App,
) -> AnyElement {
    let svg = chart_svg_document(kind, node, &chart_palette(cx));
    let selector = chart_debug_selector(kind);
    let caption = prop_str(node, "caption").unwrap_or_default();
    let aria_label = prop_str(node, "ariaLabel")
        .filter(|label| !label.is_empty())
        .unwrap_or_else(|| caption.clone());
    let description = ["segments", "points", "items", "nodes"]
        .into_iter()
        .filter_map(|key| node.props.get(key).and_then(Value::as_array))
        .flatten()
        .filter_map(|item| item.get("label").and_then(Value::as_str))
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    let plot = div().w_full().aspect_ratio(320. / 180.).child(
        img(ImageSource::Image(Arc::new(Image::from_bytes(
            ImageFormat::Svg,
            svg.into_bytes(),
        ))))
        .size_full(),
    );
    let content = if caption.is_empty() {
        v_stack().w_full().child(plot)
    } else {
        v_stack()
            .w_full()
            .gap_1()
            .child(
                div()
                    .debug_selector(|| "chart-caption".into())
                    .child(Caption::new(caption)),
            )
            .child(plot)
    };
    div()
        .id(eid.clone())
        .role(gpui::Role::Image)
        .aria_label(aria_label)
        .aria_description(description)
        .debug_selector(move || selector.into())
        .w_full()
        .flex()
        .flex_col()
        .child(content)
        .into_any_element()
}

fn chart_debug_selector(kind: &str) -> &'static str {
    match kind {
        "charts/PieChart" => "chart-pie",
        "charts/ScatterChart" => "chart-scatter",
        "charts/BarChart" => "chart-bar",
        "charts/AreaChart" => "chart-area",
        "charts/RadarChart" => "chart-radar",
        "charts/FunnelChart" | "charts/SankeyChart" => "chart-funnel",
        "charts/Bullet Chart" | "charts/ProgressChart" => "chart-bullet",
        "charts/WaterfallChart" => "chart-waterfall",
        "charts/Histogram" | "charts/BoxPlot" | "charts/ViolinPlot" => "chart-histogram",
        "charts/Treemap" | "charts/Sunburst" => "chart-treemap",
        _ => "chart-line",
    }
}

#[derive(Clone)]
struct ChartPalette {
    primary: String,
    border: String,
    surface: String,
    foreground: String,
    chart: [String; 8],
}

fn chart_palette(cx: &App) -> ChartPalette {
    let colors = &cx.theme().colors;
    let theme_palette = cx.theme().palette();
    ChartPalette {
        primary: svg_color(colors.accent),
        border: svg_color(colors.border),
        surface: svg_color(colors.surface),
        foreground: svg_color(colors.fg),
        chart: std::array::from_fn(|index| svg_color(theme_palette.hue(index, "chart SVG"))),
    }
}

fn svg_color(color: Hsla) -> String {
    let rgba = Rgba::from(color);
    format!(
        "#{:02x}{:02x}{:02x}",
        (rgba.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba.b.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn chart_svg_document(kind: &str, node: &ScreenNode, palette: &ChartPalette) -> String {
    let view_box = chart_view_box(prop_str(node, "viewBox").as_deref());
    let body = match kind {
        "charts/PieChart" => chart_paths(node, "segments", palette),
        "charts/ScatterChart" => chart_circles(node, palette),
        "charts/BarChart" => chart_bars(node, palette),
        "charts/AreaChart" => chart_area(node, palette),
        "charts/RadarChart" => chart_radar(node, palette),
        "charts/FunnelChart" | "charts/SankeyChart" => chart_funnel(node, palette),
        "charts/Bullet Chart" | "charts/ProgressChart" => chart_bullet(node, palette),
        "charts/WaterfallChart" => chart_bars(node, palette),
        "charts/Histogram" | "charts/BoxPlot" | "charts/ViolinPlot" => chart_bars(node, palette),
        "charts/Treemap" | "charts/Sunburst" => chart_treemap(node, palette),
        _ => chart_line(node, palette),
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="540" viewBox="{view_box}">{body}</svg>"#
    )
}

fn chart_view_box(raw: Option<&str>) -> String {
    let values: Vec<f64> = raw
        .into_iter()
        .flat_map(|value| value.split(|ch: char| ch == ',' || ch.is_whitespace()))
        .filter(|value| !value.is_empty())
        .filter_map(|value| value.parse::<f64>().ok())
        .collect();
    if values.len() == 4
        && values
            .iter()
            .all(|value| value.is_finite() && (*value as f32).is_finite())
        && values[2] as f32 > 0.0
        && values[3] as f32 > 0.0
    {
        values
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        "0 0 320 180".into()
    }
}

fn chart_paths(node: &ScreenNode, key: &str, palette: &ChartPalette) -> String {
    node.props
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("path").and_then(Value::as_str))
        .filter(|path| !path.trim().is_empty())
        .enumerate()
        .map(|(index, path)| {
            format!(
                r##"<path d="{}" fill="{}" stroke="{}" stroke-width="1"/>"##,
                escape_svg_attr(path),
                chart_color(index, palette),
                palette.surface,
            )
        })
        .collect()
}

fn chart_circles(node: &ScreenNode, palette: &ChartPalette) -> String {
    node.props
        .get("points")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|point| {
            let x = point.get("x").and_then(value_to_f64).unwrap_or(0.0);
            let y = point.get("y").and_then(value_to_f64).unwrap_or(0.0);
            let r = point.get("r").and_then(value_to_f64).unwrap_or(0.0);
            (x.is_finite() && y.is_finite() && r.is_finite() && r >= 0.0).then(|| (x, y, r))
        })
        .enumerate()
        .map(|(index, (x, y, r))| {
            format!(
                r##"<circle cx="{x}" cy="{y}" r="{r}" fill="{}"/>"##,
                chart_color(index, palette)
            )
        })
        .collect()
}

fn chart_bars(node: &ScreenNode, palette: &ChartPalette) -> String {
    node.props
        .get("bars")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|bar| {
            let x = bar.get("x").and_then(value_to_f64).unwrap_or(0.0);
            let y = bar.get("y").and_then(value_to_f64).unwrap_or(0.0);
            let width = bar.get("width").and_then(value_to_f64).unwrap_or(0.0);
            let height = bar.get("height").and_then(value_to_f64).unwrap_or(0.0);
            (x.is_finite()
                && y.is_finite()
                && width.is_finite()
                && height.is_finite()
                && width >= 0.0
                && height >= 0.0)
                .then(|| (x, y, width, height))
        })
        .enumerate()
        .map(|(index, (x, y, width, height))| {
            format!(
                r##"<rect x="{x}" y="{y}" width="{width}" height="{height}" fill="{}"/>"##,
                chart_color(index, palette)
            )
        })
        .collect()
}

fn chart_radar(node: &ScreenNode, palette: &ChartPalette) -> String {
    let polygon = |key: &str,
                   class: &str,
                   fill: &str,
                   fill_opacity: Option<f32>,
                   stroke: &str,
                   stroke_width: u8| {
        prop_str(node, key)
            .filter(|points| !points.trim().is_empty())
            .map(|points| {
                format!(
                    r##"<polygon class="{class}" points="{}" fill="{fill}"{} stroke="{stroke}" stroke-width="{stroke_width}"/>"##,
                    escape_svg_attr(&points),
                    fill_opacity
                        .map(|opacity| format!(r##" fill-opacity="{opacity}""##))
                        .unwrap_or_default(),
                )
            })
            .unwrap_or_default()
    };
    format!(
        "{}{}",
        polygon(
            "gridPoints",
            "ely-data__radar-grid",
            "none",
            None,
            &palette.border,
            1,
        ),
        polygon(
            "points",
            "ely-data__radar",
            &palette.primary,
            Some(0.22),
            &palette.primary,
            2,
        )
    )
}

fn chart_funnel(node: &ScreenNode, palette: &ChartPalette) -> String {
    let links = node
        .props
        .get("links")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|link| link.get("path").and_then(Value::as_str))
        .filter(|path| !path.trim().is_empty())
        .map(|path| {
            format!(
                r##"<path class="ely-data__flow" d="{}" fill="none" stroke="{}"/>"##,
                escape_svg_attr(path),
                palette.primary
            )
        })
        .collect::<String>();
    let nodes = node
        .props
        .get("nodes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let x = item.get("x").and_then(value_to_f64).unwrap_or(0.0);
            let y = item.get("y").and_then(value_to_f64).unwrap_or(0.0);
            let width = item.get("width").and_then(value_to_f64).unwrap_or(0.0);
            let height = item.get("height").and_then(value_to_f64).unwrap_or(0.0);
            let label_y = item.get("labelY").and_then(value_to_f64).unwrap_or(0.0);
            (x.is_finite() && y.is_finite() && width.is_finite() && height.is_finite() && label_y.is_finite() && width >= 0.0 && height >= 0.0).then(|| {
                let label = item.get("label").and_then(Value::as_str).unwrap_or_default();
                format!(r##"<rect class="ely-data__node" x="{x}" y="{y}" width="{width}" height="{height}" fill="{}"/><text x="{x}" y="{label_y}" fill="{}">{}</text>"##, palette.primary, palette.foreground, escape_svg_attr(label))
            })
        })
        .collect::<String>();
    format!("{links}{nodes}")
}

fn chart_treemap(node: &ScreenNode, palette: &ChartPalette) -> String {
    node.props
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(index, item)| {
            let x = item.get("x").and_then(value_to_f64).unwrap_or(0.0);
            let y = item.get("y").and_then(value_to_f64).unwrap_or(0.0);
            let width = item.get("width").and_then(value_to_f64).unwrap_or(0.0);
            let height = item.get("height").and_then(value_to_f64).unwrap_or(0.0);
            let text_x = item.get("textX").and_then(value_to_f64).unwrap_or(0.0);
            let text_y = item.get("textY").and_then(value_to_f64).unwrap_or(0.0);
            (x.is_finite() && y.is_finite() && width.is_finite() && height.is_finite() && text_x.is_finite() && text_y.is_finite() && width >= 0.0 && height >= 0.0).then(|| {
                let label = item.get("label").and_then(Value::as_str).unwrap_or_default();
                format!(r##"<rect class="ely-data__tile" x="{x}" y="{y}" width="{width}" height="{height}" fill="{}"/><text x="{text_x}" y="{text_y}" fill="{}">{}</text>"##, chart_color(index, palette), palette.foreground, escape_svg_attr(label))
            })
        })
        .collect()
}

fn chart_bullet(node: &ScreenNode, palette: &ChartPalette) -> String {
    let max = prop_f64(node, "max")
        .filter(|max| *max > 0.0)
        .unwrap_or(0.0);
    let value = prop_f64(node, "value").filter(|value| *value >= 0.0);
    let target = prop_f64(node, "target").filter(|target| *target >= 0.0);
    if max == 0.0 || (value.is_none() && target.is_none()) {
        return String::new();
    }
    let width = 320.0;
    let value_width = value.unwrap_or(0.0).min(max) / max * width;
    let target_x = target.unwrap_or(0.0).min(max) / max * width;
    format!(
        r##"<rect x="0" y="40" width="{width}" height="40" fill="{}"/><rect x="0" y="50" width="{value_width}" height="20" fill="{}"/><line x1="{target_x}" x2="{target_x}" y1="32" y2="88" stroke="{}" stroke-width="3"/>"##,
        palette.border, palette.primary, palette.foreground,
    )
}

fn chart_area(node: &ScreenNode, palette: &ChartPalette) -> String {
    prop_str(node, "areaPath")
        .filter(|path| !path.trim().is_empty())
        .map(|path| {
            format!(
                r##"<path d="{}" fill="{}" fill-opacity="0.22" stroke="{}" stroke-width="2"/>"##,
                escape_svg_attr(&path),
                palette.primary,
                palette.primary,
            )
        })
        .unwrap_or_else(|| chart_bars(node, palette))
}

fn chart_line(node: &ScreenNode, palette: &ChartPalette) -> String {
    let grid = prop_str(node, "gridPath")
        .filter(|path| !path.trim().is_empty())
        .map(|path| {
            format!(
                r##"<path d="{}" fill="none" stroke="{}" stroke-width="1"/>"##,
                escape_svg_attr(&path),
                palette.border
            )
        })
        .unwrap_or_default();
    let points = prop_str(node, "points")
        .filter(|points| !points.trim().is_empty())
        .map(|points| {
            format!(
                r##"<polyline points="{}" fill="none" stroke="{}" stroke-width="2"/>"##,
                escape_svg_attr(&points),
                palette.primary
            )
        })
        .unwrap_or_default();
    format!("{grid}{points}")
}

fn chart_color(index: usize, palette: &ChartPalette) -> &str {
    &palette.chart[index % palette.chart.len()]
}

fn escape_svg_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\'', "&apos;")
}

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

    #[test]
    fn table_svg_coordinates_preserve_pairs_and_reject_invalid_paths() {
        assert_eq!(
            table_svg_coordinates("0,0,80,20"),
            Some(vec![(0., 0.), (80., 20.)])
        );
        assert_eq!(
            table_svg_coordinates("1.5,19 17,4.25"),
            Some(vec![(1.5, 19.), (17., 4.25)])
        );
        for invalid in ["0,0 broken 80,20", "0,0,80", "0,NaN 80,20", "0,0 1e100,20"] {
            assert_eq!(table_svg_coordinates(invalid), None, "{invalid}");
        }
        assert_eq!(table_svg_coordinates(""), Some(Vec::new()));
    }

    #[test]
    fn table_page_size_handles_fractional_and_extreme_values() {
        assert_eq!(table_positive_usize(0.01), Some(1));
        assert_eq!(table_positive_usize(16.9), Some(16));
        assert_eq!(table_positive_usize(f64::MAX), Some(usize::MAX));
        for invalid in [0., -1., f64::NAN, f64::INFINITY] {
            assert_eq!(table_positive_usize(invalid), None);
        }
    }
    use ely_gpui_component::init_for_tests;
    use gpui::{AppContext, TestAppContext, point, px, size};

    #[gpui::test]
    fn chart_svg_documents_decode_with_the_native_renderer(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let palette = cx.update(|cx| chart_palette(cx));
        let cases = [
            (
                "charts/PieChart",
                json!({"viewBox": "0 0 100 100", "segments": [{"label": "A", "path": "M50 50 L50 0 A50 50 0 1 1 0 50 Z"}]}),
            ),
            (
                "charts/ScatterChart",
                json!({"viewBox": "0 0 100 100", "points": [{"label": "A", "x": 10, "y": 20, "r": 5}]}),
            ),
            (
                "charts/BarChart",
                json!({"viewBox": "0 0 100 100", "bars": [{"x": 10, "y": 20, "width": 30, "height": 40}]}),
            ),
            (
                "charts/AreaChart",
                json!({"viewBox": "0 0 100 100", "areaPath": "M0 100 L50 20 L100 100 Z"}),
            ),
            (
                "charts/LineChart",
                json!({"viewBox": "0 0 100 100", "gridPath": "M0 50H100", "points": "0,90 50,10 100,70"}),
            ),
            (
                "charts/RadarChart",
                json!({"viewBox": "0 0 100 100", "gridPoints": "50,5 95,40 78,95 22,95 5,40", "points": "50,20 80,42 70,80 30,75 20,45"}),
            ),
            (
                "charts/FunnelChart",
                json!({"viewBox": "0 0 100 100", "links": [{"path": "M10 20H90V80H10Z"}], "nodes": [{"label": "In", "x": 10, "y": 20, "width": 10, "height": 60, "labelY": 15}]}),
            ),
            (
                "charts/Bullet Chart",
                json!({"max": 100, "value": "72", "target": "85"}),
            ),
            (
                "charts/WaterfallChart",
                json!({"viewBox": "0 0 100 100", "bars": [{"x": 10, "y": 20, "width": 30, "height": 40}]}),
            ),
            (
                "charts/Histogram",
                json!({"viewBox": "0 0 100 100", "bars": [{"x": 10, "y": 20, "width": 30, "height": 40}]}),
            ),
            (
                "charts/Treemap",
                json!({"viewBox": "0 0 100 100", "items": [{"label": "Alpha", "x": 0, "y": 0, "width": 50, "height": 100, "textX": 5, "textY": 20}]}),
            ),
        ];
        for (kind, props) in cases {
            let node: ScreenNode = serde_json::from_value(json!({
                "id": "chart",
                "type": kind,
                "props": props,
            }))
            .expect("valid chart node");
            let document = chart_svg_document(kind, &node, &palette);
            Image::from_bytes(ImageFormat::Svg, document.into_bytes())
                .to_image_data(gpui::SvgRenderer::new(Arc::new(())))
                .expect("declared chart geometry must decode as native SVG");
        }
    }

    #[gpui::test]
    fn static_chart_svg_keeps_every_accepted_array_entry(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let palette = cx.update(|cx| chart_palette(cx));
        const COUNT: usize = 2049;
        let links = (0..COUNT)
            .map(|index| json!({"path": format!("M{index} 0H{index}")}))
            .collect::<Vec<_>>();
        let items = (0..COUNT)
            .map(|index| json!({"label": format!("Tile {index}"), "x": index, "y": 0, "width": 1, "height": 1, "textX": index, "textY": 1}))
            .collect::<Vec<_>>();

        let funnel: ScreenNode = serde_json::from_value(json!({
            "id": "funnel", "type": "charts/FunnelChart", "props": {"links": links}
        }))
        .unwrap();
        let treemap: ScreenNode = serde_json::from_value(json!({
            "id": "treemap", "type": "charts/Treemap", "props": {"items": items}
        }))
        .unwrap();

        assert_eq!(
            chart_svg_document("charts/FunnelChart", &funnel, &palette)
                .matches("class=\"ely-data__flow\"")
                .count(),
            COUNT
        );
        assert_eq!(
            chart_svg_document("charts/Treemap", &treemap, &palette)
                .matches("class=\"ely-data__tile\"")
                .count(),
            COUNT
        );
    }

    #[gpui::test]
    fn static_chart_svg_defaults_omitted_optional_coordinates_to_zero(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let palette = cx.update(|cx| chart_palette(cx));
        let funnel: ScreenNode = serde_json::from_value(json!({
            "id": "funnel", "type": "charts/FunnelChart", "props": {"nodes": [{"label": "Source"}]}
        }))
        .unwrap();
        let treemap: ScreenNode = serde_json::from_value(json!({
            "id": "treemap", "type": "charts/Treemap", "props": {"items": [{"label": "Tile"}]}
        }))
        .unwrap();

        assert!(
            chart_svg_document("charts/FunnelChart", &funnel, &palette)
                .contains("x=\"0\" y=\"0\" width=\"0\" height=\"0\"")
        );
        assert!(
            chart_svg_document("charts/Treemap", &treemap, &palette)
                .contains("x=\"0\" y=\"0\" width=\"0\" height=\"0\"")
        );
    }

    #[gpui::test]
    fn chart_viewbox_boundaries_do_not_control_raster_allocation(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let palette = cx.update(|cx| chart_palette(cx));
        for view_box in [
            "0 0 100000000 100000000",
            "0 0 1e308 1e308",
            "0 0 1e-308 1e-308",
            "0 0 0 0",
        ] {
            let node: ScreenNode = serde_json::from_value(json!({"id":"bounded-chart","type":"charts/LineChart","props":{"viewBox":view_box,"points":"0,0 10,10"}})).unwrap();
            let svg = chart_svg_document("charts/LineChart", &node, &palette);
            assert!(
                svg.contains("width=\"960\" height=\"540\""),
                "viewBox must not set raster allocation"
            );
            let image = Image::from_bytes(ImageFormat::Svg, svg.into_bytes())
                .to_image_data(gpui::SvgRenderer::new(Arc::new(())))
                .expect("bounded SVG");
            // GPUI oversamples SVG images by two for display quality.
            assert!(i32::from(image.size(0).width) > 0 && i32::from(image.size(0).width) <= 1920);
            assert!(i32::from(image.size(0).height) > 0 && i32::from(image.size(0).height) <= 1080);
        }
    }

    #[gpui::test]
    fn chart_svg_uses_light_and_dark_theme_palette_without_changing_geometry(
        cx: &mut TestAppContext,
    ) {
        use ely_gpui_component::theme::{Mode, Theme};

        cx.update(init_for_tests);
        let node: ScreenNode = serde_json::from_value(json!({
            "id": "radar",
            "type": "charts/RadarChart",
            "props": {
                "viewBox": "0 0 100 100",
                "gridPoints": "50,5 95,40 78,95 22,95 5,40",
                "points": "50,20 80,42 70,80 30,75 20,45"
            }
        }))
        .unwrap();
        let pie: ScreenNode = serde_json::from_value(json!({
            "id": "pie",
            "type": "charts/PieChart",
            "props": {"viewBox": "0 0 100 100", "segments": [{"path": "M0 0H100V100Z"}]}
        }))
        .unwrap();

        let light = cx.update(|cx| {
            Theme::set_mode_now(Mode::Light, cx);
            let palette = chart_palette(cx);
            (
                chart_svg_document("charts/RadarChart", &node, &palette),
                chart_svg_document("charts/PieChart", &pie, &palette),
                palette,
            )
        });
        let dark = cx.update(|cx| {
            Theme::set_mode_now(Mode::Dark, cx);
            let palette = chart_palette(cx);
            (
                chart_svg_document("charts/RadarChart", &node, &palette),
                chart_svg_document("charts/PieChart", &pie, &palette),
                palette,
            )
        });

        for (radar, paths, palette) in [&light, &dark] {
            assert!(radar.contains(&format!(
                r#"class="ely-data__radar-grid" points="50,5 95,40 78,95 22,95 5,40" fill="none" stroke="{}" stroke-width="1""#,
                palette.border
            )));
            assert!(radar.contains(&format!(
                r#"class="ely-data__radar" points="50,20 80,42 70,80 30,75 20,45" fill="{}" fill-opacity="0.22" stroke="{}" stroke-width="2""#,
                palette.primary, palette.primary
            )));
            assert!(paths.contains(&format!(
                r#"d="M0 0H100V100Z" fill="{}" stroke="{}""#,
                palette.chart[0], palette.surface
            )));
            assert!(radar.contains("viewBox=\"0 0 100 100\""));
        }
        assert_ne!(light.0, dark.0);
        assert_ne!(light.1, dark.1);
    }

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
