//! Runs the production SDUI renderer on the pinned UIKit/Metal backend.
use ely_gpui_component::{
    Assets,
    buttons::{IconButton, ButtonVariant},
    primitives::IconName,
    theme::{ActiveTheme, ControlSize, Mode, Theme},
};
use elysdui_gpui::{
    catalogue::{CatalogueView, RenderSurfaceFrame, RenderSurfaceRequest},
    dashboard::{Screen, ScreenNode},
    runtime::ActionRequest,
};
use gpui::{
    App, AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, StatefulInteractiveElement, Styled, Subscription, TaskExt, Window,
    WindowOptions, div, px, canvas, rgb,
};
use gpui::prelude::FluentBuilder;
use gpui_mobile::mobile_events::{MobileEvent, TouchDeliveryPolicy, WindowInsets};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    ffi::CString,
    fs::OpenOptions,
    io::{Read, Write},
    path::PathBuf,
    rc::Rc,
};

mod asset_path;
mod native_scenes;
mod scenarios;

type Layout = Rc<RefCell<BTreeMap<String, Bounds<Pixels>>>>;

#[derive(rust_embed::RustEmbed)]
#[folder = "../../../../ui/gohtmx/assets"]
struct CatalogueMedia;

#[derive(rust_embed::RustEmbed)]
#[folder = "../../../../internal/gallery/assets"]
struct GalleryMedia;

impl gpui::AssetSource for CatalogueMedia {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        if path.starts_with("icons/") {
            return gpui_kit::assets::Assets.load(path);
        }
        let root = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Documents/catalogue-assets");
        let Some(path) = asset_path::asset_key(path, &root) else { return Ok(None) };
        Ok(Self::get(path).or_else(|| GalleryMedia::get(path)).map(|asset| asset.data))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        let mut paths = gpui_kit::assets::Assets.list(path)?;
        let media = Self::iter().chain(GalleryMedia::iter())
            .map(|name| format!("/assets/{name}"))
            .collect::<std::collections::BTreeSet<_>>();
        paths.extend(media.into_iter().filter(|name| name.starts_with(path)).map(gpui::SharedString::from));
        Ok(paths)
    }
}

unsafe extern "C" {
    fn sdui_validation_set_state(json: *const std::ffi::c_char);
}

#[derive(Deserialize)]
struct Fixture {
    #[serde(default)]
    children: Vec<ScreenNode>,
    name: String,
    props: BTreeMap<String, Value>,
}

#[derive(Deserialize)]
struct ReviewCommand {
    sequence: u64,
    fixture_index: usize,
    props: Option<BTreeMap<String, Value>>,
    #[serde(default)]
    scroll_y: f32,
}

struct ValidationHost {
    catalogue: Entity<CatalogueView>,
    scene: Option<native_scenes::NativeScene>,
    scene_frames: usize,
    scene_reported: bool,
    debug_a11y: bool,
    debug_a11y_frames: usize,
    debug_a11y_activation_seen: bool,
    debug_a11y_follow_up: bool,
    input_registration_ready: bool,
    input_registration_barrier_pending: bool,
    _scene_subscription: Option<Subscription>,
    layouts: Layout,
    actions: Rc<RefCell<Vec<ActionRequest>>>,
    observed_actions: Vec<Value>,
    surface_host_requests: Rc<RefCell<Vec<Value>>>,
    surface_host_test_mode: bool,
    insets: WindowInsets,
    lifecycle: String,
    mode: String,
    font_scale: f32,
    fixtures: Vec<Fixture>,
    next_fixture: usize,
    fixture_frames: usize,
    fixture_loaded: bool,
    review_control: bool,
    review_sequence: u64,
    review_frames: usize,
    review_props: Option<BTreeMap<String, Value>>,
    review_error: Option<String>,
    review_resources: Vec<gpui::Resource>,
    capture_marker_bounds: Option<Bounds<Pixels>>,
    completed: bool,
    passed: usize,
    failed: usize,
    scroll: gpui::ScrollHandle,
    _subscription: Subscription,
    _appearance: Subscription,
}

fn validation_surface_frame(
    mode: &str,
    request: RenderSurfaceRequest,
) -> Result<RenderSurfaceFrame, String> {
    if mode == "failure" {
        return Err("Caller rendering failed".into());
    }

    const MAX_FIXTURE_BYTES: usize = 16 * 1024 * 1024;
    let width = usize::try_from(request.width)
        .map_err(|_| "Surface width does not fit the host address space".to_string())?;
    let height = usize::try_from(request.height)
        .map_err(|_| "Surface height does not fit the host address space".to_string())?;
    let byte_len = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| "Surface frame byte size overflow".to_string())?;
    if byte_len > MAX_FIXTURE_BYTES {
        return Err("Surface frame exceeds 16MiB fixture cap".into());
    }

    let mut pixels = Vec::with_capacity(byte_len);
    for _ in 0..height {
        for x in 0..width {
            if x < width / 2 {
                pixels.extend_from_slice(&[255, 0, 0, 255]);
            } else {
                pixels.extend_from_slice(&[0, 0, 255, 255]);
            }
        }
    }
    if mode == "invalid-pixels" {
        pixels
            .pop()
            .ok_or_else(|| "Cannot remove a byte from an empty surface frame".to_string())?;
    }

    Ok(RenderSurfaceFrame {
        width: if mode == "invalid-dimensions" {
            request
                .width
                .checked_add(1)
                .ok_or_else(|| "Surface width overflow".to_string())?
        } else {
            request.width
        },
        height: request.height,
        pixels,
    })
}

fn report(value: Value) {
    eprintln!("SDUI_VALIDATION {}", value);
    let root =
        PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into())).join("Documents");
    let _ = std::fs::create_dir_all(&root);
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("validation.jsonl"))
    {
        let _ = writeln!(file, "{value}");
    }
}

fn controls() -> Screen {
    serde_json::from_value(json!({"version":"1","id":"ios-controls","root":{"id":"main-region","type":"region","children":[
        {"id":"form","type":"form","event":{"on":"submit","action":"save","target":"main-region"},"children":[
            {"id":"name","type":"input","props":{"name":"displayName","label":"Name","value":"Ada","placeholder":"Edit name"}},
            {"id":"password","type":"input","props":{"name":"secret","label":"Password","type":"password","value":"test-secret"}},
            {"id":"readonly","type":"input","props":{"name":"readonly","label":"Read only","readonly":true,"value":"locked"}},
            {"id":"disabled","type":"input","props":{"name":"disabled","label":"Disabled","disabled":true,"value":"disabled-value"}},
            {"id":"checkbox","type":"checkbox","props":{"name":"notify","label":"Notifications","checked":false}},
            {"id":"select","type":"select","props":{"name":"color","label":"Color","value":"red","options":[{"value":"red","label":"Red"},{"value":"blue","label":"Blue"}]}},
            {"id":"tag-a","type":"input","props":{"name":"tag","label":"First tag","value":"a"}},
            {"id":"tag-b","type":"input","props":{"name":"tag","label":"Second tag","value":"b"}},
            {"id":"save","type":"button","props":{"label":"Save","type":"submit","variant":"primary","name":"intent","value":"save"}}
        ]},
        {"id":"reload","type":"button","props":{"label":"Reload"},"event":{"on":"click","action":"reload","target":"main-region"}},
        {"id":"fail","type":"button","props":{"label":"Fail action"},"event":{"on":"click","action":"fail","target":"main-region"}}
    ]}})).unwrap()
}

fn description_columns() -> Screen {
    serde_json::from_value(json!({"version":"1","id":"ios-description-columns","root":{
        "id":"details","type":"data/DescriptionList","props":{"columns":[
            {"layout":"stacked","items":[{"label":"Owner","value":"Ada"}]},
            {"layout":"lined","items":[{"label":"Status","value":"Ready"}]}
        ]}
    }})).unwrap()
}

fn choice_submission() -> Screen {
    serde_json::from_value(json!({"version":"1","id":"ios-choice-submission","root":{
        "id":"main-region","type":"region","children":[{
            "id":"choice-form","type":"form","event":{"on":"submit","action":"save","target":"main-region"},"children":[
                {"id":"plan","type":"forms/Select","props":{"name":"plan","label":"Plan","options":[{"label":"Pro","value":"pro","selected":true}]}},
                {"id":"city","type":"forms/Combobox","props":{"name":"city","label":"City","options":[{"label":"Lisbon","value":"lis","selected":true}]}},
                {"id":"audiences","type":"forms/MultiSelect","props":{"name":"audiences","label":"Audiences","options":[{"label":"Members","value":"members","selected":true},{"label":"Guests","value":"guests","selected":true},{"label":"Blocked","value":"blocked","selected":true,"disabled":true}]}},
                {"id":"save-choices","type":"button","props":{"label":"Save choices","type":"submit"}}
            ]
        }]
    }})).unwrap()
}

fn apply_system_preferences(
    preferences: gpui_mobile::mobile_events::SystemPreferences,
    cx: &mut App,
) -> f32 {
    use gpui_mobile::mobile_events::DynamicType::*;
    // Ratios follow the default body text sizes relative to the Large category.
    let points = match preferences.dynamic_type {
        ExtraSmall => 14.0,
        Small => 15.0,
        Medium => 16.0,
        Large | Unspecified => 17.0,
        ExtraLarge => 19.0,
        ExtraExtraLarge => 21.0,
        ExtraExtraExtraLarge => 23.0,
        AccessibilityMedium => 28.0,
        AccessibilityLarge => 33.0,
        AccessibilityExtraLarge => 40.0,
        AccessibilityExtraExtraLarge => 47.0,
        AccessibilityExtraExtraExtraLarge => 53.0,
    };
    Theme::update(cx, |theme| {
        theme.font_scale = 1.0;
        if std::env::var("SDUI_REDUCED_MOTION").is_err() {
            theme.reduced_motion = preferences.reduce_motion;
        }
    });
    points / 17.0
}

fn behavior_screen(mode: &str) -> Screen {
    let children = if mode == "file-picker" {
        json!([
            {"id":"file-input","type":"forms/Input","props":{"name":"files","label":"Select text files","type":"file","accept":".txt","multiple":true}},
            {"id":"save","type":"button","props":{"label":"Save","type":"submit"}}
        ])
    } else {
        json!([
            {"id":"first","type":"forms/Input","props":{"name":"first","label":"First","value":"a","enterKeyHint":"next","tabIndex":"1","maxLength":"3"}},
            {"id":"second","type":"forms/Input","props":{"name":"second","label":"Second","value":"b","enterKeyHint":"previous","tabIndex":"2"}},
            {"id":"invalid","type":"forms/Input","props":{"name":"code","label":"Code","value":"bad","pattern":"[A-Z]{3}","minLength":"3","maxLength":"3"}},
            {"id":"hidden-value","type":"forms/Input","props":{"name":"token","type":"hidden","value":"secret"}},
            {"id":"hidden-control","type":"forms/Input","props":{"name":"hidden","hidden":true,"value":"hidden"}},
            {"id":"typed-check","type":"forms/Input","props":{"name":"typed-check","label":"Typed checkbox","type":"checkbox","checked":false}},
            {"id":"date","type":"forms/Input","props":{"name":"date","label":"Date","type":"date","value":"2026-12-03","min":"2026-12-01","max":31}},
            {"id":"save","type":"button","props":{"label":"Save","type":"submit"}}
        ])
    };
    // basic/input accepts date bounds as strings; forms/Input's inherited max is an integer.
    let mut children = children;
    if mode != "file-picker" {
        children[6]["type"] = json!("basic/input");
        children[6]["props"]["max"] = json!("2026-12-31");
        children[6]["props"]
            .as_object_mut()
            .unwrap()
            .remove("label");
        children[6]["props"]["ariaLabel"] = json!("Date");
    }
    serde_json::from_value(json!({"version":"1","id":"input-behavior","root":{"id":"main-region","type":"region","children":[{"id":"form","type":"form","event":{"on":"submit","action":"save","target":"main-region"},"children":children}]}})).unwrap()
}

fn settings_screen() -> Screen {
    let props: Value =
        serde_json::from_str(&std::env::var("SDUI_INPUT_PROPS").unwrap_or_else(|_| "{}".into()))
            .expect("valid settings props");
    let node_type = std::env::var("SDUI_INPUT_TYPE").unwrap_or_else(|_| "forms/Input".into());
    serde_json::from_value(json!({"version":"1","id":"ios-settings","root":{"id":"settings-input","type":node_type,"props":props}})).unwrap()
}

fn fixture_screen(index: usize, fixture: &Fixture) -> Screen {
    let mut props = serde_json::to_value(&fixture.props).unwrap();
    resolve_fixture_media(&mut props);
    let node: ScreenNode =
        serde_json::from_value(json!({"id":"fixture","type":fixture.name,"props":props,"children":fixture.children}))
            .unwrap();
    serde_json::from_value(json!({"version":"1","id":format!("ios-fixture-{index}"),"root":{"id":"root","type":"basic/stack","children":[node]}})).unwrap()
}

// Native hosts resolve server-relative media links before passing file paths to Ely.
fn resolve_fixture_media(value: &mut Value) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                if matches!(key.as_str(), "src" | "url" | "imageURL" | "beforeURL" | "afterURL" | "coverURL" | "frameURL") {
                    if let Some(name) = value.as_str().and_then(|src| src.strip_prefix("/assets/")) {
                        if let Some(asset) = CatalogueMedia::get(name).or_else(|| GalleryMedia::get(name)) {
                            let path = PathBuf::from(std::env::var("HOME").unwrap_or_default())
                                .join("Documents/catalogue-assets").join(name);
                            let result = path.parent().map(std::fs::create_dir_all).transpose()
                                .and_then(|_| std::fs::write(&path, asset.data.as_ref()));
                            match result {
                                Ok(()) => *value = json!(path.to_string_lossy()),
                                Err(error) => report(json!({"kind":"asset-resolution","status":"failed","asset":name,"error":error.to_string()})),
                            }
                        }
                    }
                } else {
                    resolve_fixture_media(value);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(resolve_fixture_media),
        _ => {}
    }
}

fn fixture_media_resources(screen: &Screen) -> Vec<gpui::Resource> {
    fn collect(value: &Value, prefix: &str, paths: &mut std::collections::BTreeSet<String>) {
        match value {
            Value::String(path) if path.starts_with(prefix) => { paths.insert(path.clone()); }
            Value::Array(items) => items.iter().for_each(|item| collect(item, prefix, paths)),
            Value::Object(object) => object.values().for_each(|item| collect(item, prefix, paths)),
            _ => {}
        }
    }
    let prefix = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Documents/catalogue-assets");
    let mut paths = std::collections::BTreeSet::new();
    if let Ok(value) = serde_json::to_value(screen) {
        collect(&value, &prefix.to_string_lossy(), &mut paths);
    }
    paths.into_iter().map(|path| gpui::Resource::Path(PathBuf::from(path).into())).collect()
}

impl ValidationHost {
    fn review_fixture(&mut self, offset: isize, cx: &mut Context<Self>) {
        self.mode = "catalogue-review".into();
        self.review_props = None;
        self.next_fixture = self.next_fixture.saturating_add_signed(offset).min(self.fixtures.len().saturating_sub(1));
        self.fixture_loaded = false;
        self.completed = false;
        self.layouts.borrow_mut().clear();
        self.scroll.set_offset(gpui::point(px(0.), px(0.)));
        cx.notify();
    }

    fn step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.review_control && self.mode == "catalogue-review" {
            let command = PathBuf::from(std::env::var("HOME").unwrap_or_default())
                .join("Documents/review-command.json");
            if let Ok(bytes) = std::fs::read(command) {
                if let Ok(command) = serde_json::from_slice::<ReviewCommand>(&bytes) {
                    if command.sequence > self.review_sequence && command.fixture_index < self.fixtures.len() && command.scroll_y.is_finite() {
                        let changed = command.fixture_index != self.next_fixture || command.props != self.review_props;
                        self.review_sequence = command.sequence;
                        self.review_frames = 0;
                        self.review_props = command.props;
                        if changed {
                            self.review_error = None;
                            self.next_fixture = command.fixture_index;
                            self.fixture_loaded = false;
                            self.layouts.borrow_mut().clear();
                        }
                        self.scroll.set_offset(gpui::point(px(0.), px(-command.scroll_y.max(0.))));
                    }
                }
            }
            self.review_frames = self.review_frames.saturating_add(1);
        }
        let requests: Vec<_> = self.actions.borrow_mut().drain(..).collect();
        for request in requests {
            self.layouts.borrow_mut().clear();
            self.observed_actions
                .push(serde_json::to_value(&request).unwrap());
            report(json!({"kind":"action","request":request}));
            self.catalogue
                .update(cx, |view, cx| match request.action.as_str() {
                    "reload" => {
                        let _ = view.load_screen(controls(), window, cx);
                    }
                    "fail" => {
                        view.fail_action(&request, "Test action failed", cx);
                    }
                    _ => {
                        let mut region = controls().root;
                        region.children.insert(
                            0,
                            serde_json::from_value(
                                json!({"id":"saved","type":"text","props":{"text":"Saved"}}),
                            )
                            .unwrap(),
                        );
                        if let Err(error) = view.apply_action_response(&request, region, window, cx)
                        {
                            report(
                                json!({"kind":"response","status":"failed","detail":error.message}),
                            );
                        }
                    }
                });
        }
        if !matches!(self.mode.as_str(), "catalogue" | "catalogue-review") || self.completed {
            return;
        }
        if self.fixture_loaded {
            if self.mode == "catalogue-review" { return; }
            self.fixture_frames += 1;
            if self.fixture_frames < 3 {
                return;
            }
            let fixture = &self.fixtures[self.next_fixture];
            self.passed += 1;
            report(
                json!({"kind":"fixture","index":self.next_fixture,"name":fixture.name,"status":"rendered"}),
            );
            self.next_fixture += 1;
            self.fixture_loaded = false;
        }
        if self.next_fixture >= self.fixtures.len() {
            self.completed = true;
            report(
                json!({"kind":"catalogue-summary","total":self.fixtures.len(),"passed":self.passed,"failed":self.failed}),
            );
            return;
        }
        self.layouts.borrow_mut().clear();
        let fixture = &self.fixtures[self.next_fixture];
        let screen = if let Some(props) = &self.review_props {
            fixture_screen(self.next_fixture, &Fixture { children: fixture.children.clone(), name: fixture.name.clone(), props: props.clone() })
        } else {
            fixture_screen(self.next_fixture, fixture)
        };
        self.review_resources = fixture_media_resources(&screen);
        let result = self
            .catalogue
            .update(cx, |view, cx| view.load_screen(screen, window, cx));
        match result {
            Ok(()) => {
                self.fixture_loaded = true;
                self.fixture_frames = 0;
            }
            Err(error) => {
                self.failed += 1;
                report(
                    json!({"kind":"fixture","index":self.next_fixture,"name":fixture.name,"status":"failed","detail":error.message}),
                );
                if self.mode == "catalogue-review" {
                    self.review_error = Some(error.message);
                    self.fixture_loaded = true;
                } else {
                    self.next_fixture += 1;
                }
            }
        }
    }
}

impl Render for ValidationHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(px(16.0 * self.font_scale));
        self.step(window, cx);
        let mut media_pending = 0;
        let mut media_errors = Vec::new();
        for resource in &self.review_resources {
            match window.use_asset::<gpui::ImgResourceLoader>(resource, cx) {
                None => media_pending += 1,
                Some(Err(error)) => media_errors.push(error.to_string()),
                Some(Ok(_)) => {}
            }
        }
        let a11y_debug = if self.debug_a11y {
            self.debug_a11y_frames += 1;
            let active = window.is_a11y_active();
            if active && !self.debug_a11y_activation_seen {
                // The current state is captured before this frame's tree is
                // finalized. Request exactly one more frame to publish it.
                self.debug_a11y_activation_seen = true;
                self.debug_a11y_follow_up = true;
            }
            Some(json!({
                "active": active,
                "frame_count": self.debug_a11y_frames,
                "tree": window.debug_a11y_tree_json().map(|tree| {
                    serde_json::from_str::<Value>(&tree).unwrap_or_else(|error| {
                        json!({"parse_error": error.to_string(), "raw": tree})
                    })
                }),
            }))
        } else {
            None
        };
        if let Some(scene) = &self.scene {
            if !self.scene_reported {
                self.scene_frames += 1;
                if self.scene_frames >= 3 {
                    report(
                        json!({"kind":"native-scene","mode":self.mode,"status":"rendered","state":scene.snapshot(cx)}),
                    );
                    self.scene_reported = true;
                } else {
                    window.request_animation_frame();
                    cx.notify();
                }
            }
        }
        let viewport = window.viewport_size();
        let safe = &self.insets.safe_area;
        let keyboard = self
            .insets
            .keyboard
            .filter(|_| self.insets.keyboard_visible.unwrap_or(true));
        let occluded = keyboard
            .filter(|bounds| {
                bounds.right() >= viewport.width - safe.right
                    && bounds.left() <= safe.left
                    && bounds.bottom() >= viewport.height
            })
            .map_or(px(0.), |bounds| {
                (viewport.height - bounds.top()).max(px(0.))
            });
        let focused_field = self
            .catalogue
            .read(cx)
            .focused_text_input_bounds(window, cx)
            .or_else(|| {
                self.catalogue
                    .read(cx)
                    .focused_input(window, cx)
                    .and_then(|id| self.layouts.borrow().get(id).copied())
            });
        if let Some(field) = focused_field {
            let bottom = viewport.height - safe.bottom.max(occluded) - px(12.);
            if field.bottom() > bottom {
                let offset = self.scroll.offset();
                self.scroll
                    .set_offset(gpui::point(offset.x, offset.y - (field.bottom() - bottom)));
                window.request_animation_frame();
                cx.notify();
            }
        }
        let bounds: BTreeMap<_,_> = self.layouts.borrow().iter().map(|(id,bounds)| (id.clone(),json!({"x":f32::from(bounds.origin.x),"y":f32::from(bounds.origin.y),"width":f32::from(bounds.size.width),"height":f32::from(bounds.size.height)}))).collect();
        let state = json!({"build_id":option_env!("SDUI_VALIDATION_BUILD_ID").unwrap_or("unversioned"),"capture_marker":format!("{:016x}",self.review_sequence),"capture_marker_bounds":self.capture_marker_bounds.map(|b|json!({"x":f32::from(b.origin.x),"y":f32::from(b.origin.y),"width":f32::from(b.size.width),"height":f32::from(b.size.height)})),"review_sequence":self.review_sequence,"review_error":self.review_error,"media_pending":media_pending,"media_errors":media_errors,"review_ready":self.review_frames>=4 && media_pending==0,"input_registration_ready":self.input_registration_ready,"scroll":{"x":f32::from(self.scroll.offset().x),"y":f32::from(self.scroll.offset().y),"max_y":f32::from(self.scroll.max_offset().y),"left":f32::from(self.scroll.bounds().origin.x),"top":f32::from(self.scroll.bounds().origin.y),"width":f32::from(self.scroll.bounds().size.width),"height":f32::from(self.scroll.bounds().size.height)},"mode":self.mode,"scene_rendered":self.scene_reported,"safe_area":{"top":f32::from(safe.top),"right":f32::from(safe.right),"bottom":f32::from(safe.bottom),"left":f32::from(safe.left)},"scene_state":self.scene.as_ref().map(|scene|scene.snapshot(cx)),"events":self.catalogue.read(cx).events(),"values":self.catalogue.read(cx).values(),"focused_input":self.catalogue.read(cx).focused_input(window,cx),"actions":self.observed_actions,"surface_host_requests":self.surface_host_requests.borrow().as_slice(),"bounds":bounds,"viewport":{"width":f32::from(viewport.width),"height":f32::from(viewport.height)},"keyboard_visible":self.insets.keyboard_visible,"keyboard":keyboard.map(|b|json!({"x":f32::from(b.origin.x),"y":f32::from(b.origin.y),"width":f32::from(b.size.width),"height":f32::from(b.size.height)})),"lifecycle":self.lifecycle,"kit_theme":if gpui_kit::component::theme::Theme::global(cx).is_dark(){"dark"}else{"light"},"theme":if cx.theme().is_dark(){"dark"}else{"light"},"reduced_motion":cx.theme().reduced_motion,"font_scale":self.font_scale,"fixture_index":self.next_fixture,"fixture_name":self.fixtures.get(self.next_fixture).map(|fixture|fixture.name.as_str()),"completed":self.completed,"error":self.catalogue.read(cx).last_error().or_else(||self.catalogue.read(cx).validation_error()),"a11y_debug":a11y_debug});
        let mut state = state;
        state["menu_refresh_count"] = json!(REFRESH_COUNT.with(|count| count.get()));
        if self.surface_host_test_mode {
            state["surface_host_requests"] =
                Value::Array(self.surface_host_requests.borrow().iter().cloned().collect());
        } else {
            state
                .as_object_mut()
                .expect("validation state is an object")
                .remove("surface_host_requests");
        }
        if let Ok(encoded) = CString::new(state.to_string()) {
            unsafe {
                sdui_validation_set_state(encoded.as_ptr());
            }
        }
        if (self.mode == "catalogue" && !self.completed) || self.review_control {
            window.request_animation_frame();
            cx.notify();
        }
        if self.debug_a11y_follow_up {
            self.debug_a11y_follow_up = false;
            window.request_animation_frame();
            cx.notify();
        }
        let reviewing = matches!(self.mode.as_str(), "catalogue" | "catalogue-review");
        let label = if reviewing {
            format!("{} / {} · {}", (self.next_fixture + 1).min(self.fixtures.len()), self.fixtures.len(), self.fixtures.get(self.next_fixture).map(|fixture|fixture.name.as_str()).unwrap_or("Complete"))
        } else {
            "SDUI iOS validation".into()
        };
        let marker = self.review_control.then(|| {
            let value = self.review_sequence;
            let measured = cx.weak_entity();
            div().relative().flex().w(px(256.)).h(px(4.))
                .children((0..64).map(move |bit| {
                    div().flex_none().w(px(4.)).h(px(4.))
                        .bg(rgb(if value & (1_u64 << (63 - bit)) == 0 { 0x000000 } else { 0xffffff }))
                }))
                .child(canvas(move |bounds, _, app| {
                    let _ = measured.update(app, |host, cx| {
                        if host.capture_marker_bounds != Some(bounds) {
                            host.capture_marker_bounds = Some(bounds);
                            cx.notify();
                        }
                    });
                }, |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        });
        let root = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(cx.theme().colors.bg)
            .text_color(cx.theme().colors.fg)
            .pt(safe.top)
            .pb(safe.bottom.max(occluded))
            .pl(safe.left)
            .pr(safe.right)
            .child(div().p(px(8.)).flex().flex_col().gap(px(4.)).text_size(px(12.)).line_height(px(16.)).flex_shrink_0().child(label).children(marker).when(reviewing, |header| header.child(
                div().flex().flex_wrap().gap(px(8.))
                    .child(IconButton::new("review-previous", IconName::ChevronLeft).size(ControlSize::Sm).variant(ButtonVariant::Secondary).tooltip("Previous fixture").on_click(cx.listener(|this, _, _, cx| this.review_fixture(-1, cx))))
                    .child(IconButton::new("review-next", IconName::ChevronRight).size(ControlSize::Sm).variant(ButtonVariant::Secondary).tooltip("Next fixture").on_click(cx.listener(|this, _, _, cx| this.review_fixture(1, cx))))
                    .child(IconButton::new("review-pause", if self.mode == "catalogue" { IconName::Pause } else { IconName::Play }).size(ControlSize::Sm).variant(ButtonVariant::Secondary).tooltip(if self.mode == "catalogue" { "Pause" } else { "Run audit" }).on_click(cx.listener(|this, _, _, cx| {
                        if this.mode == "catalogue" { this.review_fixture(0, cx); }
                        else {
                            this.mode = "catalogue".into(); this.next_fixture = 0;
                            this.review_props = None;
                            this.fixture_loaded = false; this.fixture_frames = 0;
                            this.passed = 0; this.failed = 0; this.completed = false;
                            report(json!({"kind":"run-start","mode":"catalogue","platform":"ios-simulator"}));
                            for result in scenarios::semantic_checks() { report(result); }
                            cx.notify();
                        }
                    })))
            )))
            .child(
                ely_gpui_component::layout::on_axis(div()
                    .id("validation-scroll")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(div().p_3().child(if let Some(scene) = &self.scene {
                        scene.element()
                    } else {
                        self.catalogue.clone().into_any_element()
                    }))),
            );
        if !self.input_registration_ready && !self.input_registration_barrier_pending {
            self.input_registration_barrier_pending = true;
            cx.on_next_frame(window, |this, _, cx| {
                this.input_registration_barrier_pending = false;
                this.input_registration_ready = true;
                cx.notify();
            });
        }
        root
    }
}

use elysdui_gpui::set_design_mode;

gpui::actions!(validation, [Refresh]);
thread_local! { static REFRESH_COUNT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }

fn open_window(cx: &mut App) {
    elysdui_gpui::init(cx).expect("initialize Ely and Kit");
    if std::env::var("SDUI_NATIVE_CASES").as_deref() == Ok("1") {
        cx.on_action(|_: &Refresh, cx| {
            REFRESH_COUNT.with(|count| count.set(count.get() + 1));
            cx.refresh_windows();
        });
        gpui_kit::base::GlobalState::global_mut(cx).set_app_menus(vec![gpui::OwnedMenu {
            name: "File".into(),
            disabled: false,
            items: vec![gpui::OwnedMenuItem::Action {
                name: "Refresh".into(),
                action: Box::new(Refresh),
                os_action: None,
                checked: false,
                disabled: false,
            }],
        }]);
    }
    Theme::update(cx, |theme| {
        theme.touch_mode = true;
        theme.reduced_motion = std::env::var("SDUI_REDUCED_MOTION").is_ok_and(|value| value == "1");
    });
    let font_scale = apply_system_preferences(gpui_mobile::ios::system_preferences(), cx);
    if let Ok(theme) = std::env::var("SDUI_THEME") {
        set_design_mode(
            if theme == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            cx,
        );
    }
    ely_gpui_component::forms::set_input_owner_reporter(
        |owner| {
            gpui_mobile::mobile_events::report_text_input_owner(
                gpui_mobile::mobile_events::TextInputOwner {
                    window: owner.window.as_u64(),
                    editor: owner.editor.as_u64(),
                    activation: owner.activation,
                },
                owner.focused,
                owner.disabled,
            );
        },
        cx,
    );
    let native_touch = std::env::var("SDUI_NATIVE_CASES").as_deref() == Ok("1");
    gpui_mobile::mobile_events::set_touch_delivery_policy(if native_touch {
        TouchDeliveryPolicy::RawOnly
    } else {
        TouchDeliveryPolicy::LegacyCompatible
    });
    let mode = std::env::var("SDUI_VALIDATION_MODE").unwrap_or_else(|_| "controls".into());
    let surface_host_mode = std::env::var("SDUI_SURFACE_HOST_TEST_MODE").ok();
    let surface_host_test_mode = surface_host_mode.is_some();
    report(json!({"kind":"run-start","mode":mode,"platform":"ios-simulator"}));
    for result in scenarios::semantic_checks() {
        report(result);
    }
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(
        &include_bytes!("../../../gohtmx/testdata/catalogue_fixtures.json.gz")[..],
    )
    .read_to_end(&mut raw)
    .unwrap();
    // Load a new batch without rebuilding or restarting between cases.
    if mode == "catalogue-review" && std::env::var("SDUI_NATIVE_CASES").as_deref() == Ok("1") {
        let path = std::path::PathBuf::from(std::env::var_os("HOME").unwrap())
            .join("Documents/native-cases.json");
        raw = std::fs::read(path).expect("read native review cases");
    }
    let mut fixtures: Vec<Fixture> = serde_json::from_slice(&raw).unwrap();
    let initial_fixture = if mode == "catalogue-review" {
        std::env::var("SDUI_FIXTURE_INDEX").ok().and_then(|value|value.parse::<usize>().ok())
            .or_else(|| std::env::var("SDUI_FIXTURE_NAME").ok().and_then(|name|fixtures.iter().position(|fixture|fixture.name==name)))
            .unwrap_or(0).min(fixtures.len().saturating_sub(1))
    } else { 0 };
    if mode == "catalogue-review" {
        if let Ok(overrides) = std::env::var("SDUI_FIXTURE_PROPS") {
            let overrides: BTreeMap<String, Value> =
                serde_json::from_str(&overrides).expect("SDUI_FIXTURE_PROPS must be a JSON object");
            if let Some(fixture) = fixtures.get_mut(initial_fixture) {
                fixture.props.extend(overrides);
            }
        }
        if let Ok(children) = std::env::var("SDUI_FIXTURE_CHILDREN") {
            let children: Vec<ScreenNode> = serde_json::from_str(&children)
                .expect("SDUI_FIXTURE_CHILDREN must be a JSON array of screen nodes");
            if let Some(fixture) = fixtures.get_mut(initial_fixture) {
                fixture.children = children;
            }
        }
    }
    cx.open_window(WindowOptions::default(), move |window, cx| {
            let layouts: Layout = Rc::new(RefCell::new(BTreeMap::new()));
            let actions = Rc::new(RefCell::new(Vec::new()));
            let surface_host_requests = Rc::new(RefCell::new(Vec::new()));
            let positions = layouts.clone();
            let requests = actions.clone();
            let mode_for_view = mode.clone();
            let surface_host_mode_for_view = surface_host_mode.clone();
            let surface_host_requests_for_view = surface_host_requests.clone();
            let catalogue = cx.new(|cx| {
                let mut view = CatalogueView::new()
                    .on_file_picker(|request, cx| {
                        report(json!({"kind":"file-picker-request","accept":request.accept,"capture":request.capture,"multiple":request.multiple}));
                        use gpui_mobile::ios::{CaptureSource, FilePickerOptions, pick_files};
                        let receiver = pick_files(FilePickerOptions {
                            accept_types: request
                                .accept
                                .split(',')
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(str::to_owned)
                                .collect(),
                            multiple: request.multiple,
                            capture: request.capture.map(|value| {
                                if value == "library" {
                                    CaptureSource::PhotoLibrary
                                } else if value == "user" {
                                    CaptureSource::FrontCamera
                                } else {
                                    CaptureSource::Camera
                                }
                            }),
                        });
                        cx.foreground_executor().spawn(async move {
                            let result = receiver.await.map_err(|e| e.to_string())?.map_err(|e| e.to_string());
                            report(json!({"kind":"file-picker-result","result":result}));
                            result
                        })
                    })
                    .on_color_picker(|request, cx| {
                        let receiver = gpui_mobile::ios::pick_color(request.initial);
                        cx.foreground_executor().spawn(async move {
                            receiver.await.map_err(|error| error.to_string())?.map_err(|error| error.to_string())
                        })
                    });
                if let Some(surface_host_mode) = surface_host_mode_for_view {
                    view = view.on_render_surface(move |request, _| {
                        surface_host_requests_for_view.borrow_mut().push(json!({
                            "nodeId": request.node_id.clone(),
                            "componentType": request.component_type.clone(),
                            "action": request.action.clone(),
                            "requestId": request.request_id,
                            "width": request.width,
                            "height": request.height,
                            "revision": request.revision.clone(),
                        }));
                        gpui::Task::ready(validation_surface_frame(&surface_host_mode, request))
                    });
                }
                view = view.on_action(move |request, _| requests.borrow_mut().push(request.clone()));
                view = view.on_layout(move |id, bounds| {
                    let mut positions = positions.borrow_mut();
                    if positions.get(id) == Some(&bounds) { false }
                    else { positions.insert(id.to_owned(), bounds); true }
                });
                let loaded = view.load_screen(
                    if mode_for_view == "input-settings" {
                        settings_screen()
                    } else if mode_for_view == "description-columns" {
                        description_columns()
                    } else if mode_for_view == "choice-submission" {
                        choice_submission()
                    } else if matches!(mode_for_view.as_str(), "input-behavior" | "file-picker") {
                        behavior_screen(&mode_for_view)
                    } else {
                        controls()
                    },
                    window,
                    cx,
                );
                if let Err(error) = loaded { report(json!({"kind":"host-screen-error","mode":mode,"error":error.message})); }
                view
            });
            let scene = native_scenes::create(&mode, window, cx);
            if matches!(mode.as_str(), "profile" | "dashboard") {
                assert!(scene.is_some(), "native scene fixture must initialize");
            }
            let host = cx.new(|cx| {
                let sub = cx.observe(&catalogue, |_, _, cx| cx.notify());
                let scene_subscription = match &scene {
                    Some(native_scenes::NativeScene::Profile(entity)) => {
                        Some(cx.observe(entity, |_, _, cx| cx.notify()))
                    }
                    Some(native_scenes::NativeScene::Dashboard(entity)) => {
                        Some(cx.observe(entity, |_, _, cx| cx.notify()))
                    }
                    None => None,
                };
                let sync_system_chrome = |cx: &gpui::App| {
                    gpui_mobile::set_system_chrome(&gpui_mobile::SystemChromeStyle {
                        status_bar_style: if cx.theme().is_dark() {
                            gpui_mobile::StatusBarContentStyle::Light
                        } else {
                            gpui_mobile::StatusBarContentStyle::Dark
                        },
                        ..Default::default()
                    });
                };
                let appearance = cx.observe_window_appearance(window, move |_, window, cx| {
                    if std::env::var("SDUI_THEME").is_err() {
                        set_design_mode(window.appearance().into(), cx);
                    }
                    sync_system_chrome(cx);
                    cx.notify();
                });
                if std::env::var("SDUI_THEME").is_err() {
                    set_design_mode(window.appearance().into(), cx);
                }
                sync_system_chrome(cx);
                ValidationHost {
                    catalogue,
                    scene,
                    scene_frames: 0,
                    scene_reported: false,
                    debug_a11y: std::env::var("SDUI_DEBUG_A11Y").as_deref() == Ok("1"),
                    debug_a11y_frames: 0,
                    debug_a11y_activation_seen: false,
                    debug_a11y_follow_up: false,
                    input_registration_ready: false,
                    input_registration_barrier_pending: false,
                    _scene_subscription: scene_subscription,
                    layouts,
                    actions,
                    observed_actions: Vec::new(),
                    surface_host_requests,
                    surface_host_test_mode,
                    insets: WindowInsets::default(),
                    lifecycle: "resumed".into(),
                    mode,
                    font_scale,
                    fixtures,
                    next_fixture: initial_fixture,
                    fixture_frames: 0,
                    fixture_loaded: false,
                    review_control: std::env::var("SDUI_REVIEW_CONTROL").as_deref() == Ok("1"),
                    review_sequence: 0,
                    review_error: None,
                    review_resources: Vec::new(),
                    review_frames: 0,
                    review_props: None,
                    capture_marker_bounds: None,
                    completed: false,
                    passed: 0,
                    failed: 0,
                    scroll: gpui::ScrollHandle::new(),
                    _subscription: sub,
                    _appearance: appearance,
                }
            });
            let handle = window.window_handle();
            let weak = host.downgrade();
            let app = cx.to_async();
            let executor = cx.foreground_executor().clone();
            gpui_mobile::mobile_events::set_mobile_event_handler(Some(Box::new(
                move |_, event| {
                    if let MobileEvent::Touch { event, .. } = event {
                        if native_touch {
                            let event = event.clone();
                            let mut app = app.clone();
                            executor.spawn(async move {
                                let _ = handle.update(&mut app, |_, window, cx| {
                                    window.dispatch_event(gpui::PlatformInput::Touch(event), cx);
                                });
                            }).detach();
                        }
                        return;
                    }
                    if matches!(event, MobileEvent::Pinch { .. }) {
                        return;
                    }
                    let event = event.clone();
                    let weak = weak.clone();
                    let mut app = app.clone();
                    executor
                        .spawn(async move {
                            let _ = weak.update(&mut app, |host, cx| {
                                match event {
                                    MobileEvent::Insets(insets) => host.insets = insets,
                                    MobileEvent::SystemPreferences(preferences) => {
                                        host.font_scale = apply_system_preferences(preferences, cx);
                                    }
                                    MobileEvent::Lifecycle(lifecycle) => {
                                        host.lifecycle = format!("{lifecycle:?}").to_lowercase()
                                    }
                                    _ => {}
                                };
                                cx.notify();
                            });
                        })
                        .detach();
                },
            )));
            cx.new(|cx| gpui_kit::component::Root::new(host, window, cx))
        })
        .detach_and_log_err(cx);
}

#[cfg(target_os = "ios")]
struct SelectionDiagnostics;

#[cfg(target_os = "ios")]
impl log::Log for SelectionDiagnostics {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            let message = record.args().to_string();
            if message.starts_with("IOS_SELECTION_SYNC ") {
                eprintln!("{message}");
            }
        }
    }

    fn flush(&self) {}
}

#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn gpui_ios_register_app() {
    if std::env::var("SDUI_SELECTION_DIAGNOSTICS").as_deref() == Ok("1") {
        static LOGGER: SelectionDiagnostics = SelectionDiagnostics;
        if log::set_logger(&LOGGER).is_ok() {
            log::set_max_level(log::LevelFilter::Warn);
        }
    }
    gpui_mobile::ios::ffi::set_app_callback(Box::new(open_window));
}
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn gpui_ios_run_sdui() {
    gpui_mobile::ios::ffi::run_app_with_assets(Assets::before(CatalogueMedia));
}
