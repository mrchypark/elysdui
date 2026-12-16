use gpui::prelude::FluentBuilder as _;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, ConfirmButton, ConfirmMode, IconButton, SegmentedControl},
    charts::LIMIT as CHART_LIMIT,
    data_display::Meter,
    feedback::Suspense,
    forms::{
        Checkbox, Choice, ColorPicker, Input, InputEvent, Select, Switch, TextInput, Upload,
        UploadList, UploadState,
    },
    generative::{
        AudioGenerationPlayer, Download, DownloadState, Embedded, EmbeddingVisualizer,
        FineTuneJobCard, GenerationGrid, GenerationQueue, InpaintCanvas, Job, JobState, MaskStroke,
        ModelCard, ModelDownloadManager, ModelState, ModelStatus, Outcome, PromptDiff,
        PromptPlayground, PromptVersion, PromptVersionHistory, Shot, TTSVoicePicker, TunePhase,
        VariationPicker, VideoGenerationTimeline, Voice,
    },
    layout::{Card, CardHeader, h_stack, v_stack},
    media::{
        AudioPlayer, AudioSpectrum, AudioWaveform, CameraPreview, Crop, Cue, Device, DeviceKind,
        DeviceSelector, ImageAnnotator, ImageCropper, ImageThumbnail, ImageUpload, ImageViewer,
        Mark, MediaControls, MicLevelMeter, PlaybackSpeedControl, Playlist, Recording, Repeat,
        SPEEDS, ScreenRecorderControls, SubtitleEditor, Track, VideoPlayer, VideoThumbnailStrip,
        VolumeControl,
    },
    misc::{
        Captcha, CaptchaState, CsvImporter, ExportDialog, ExportFormat, Flashcards, IframeEmbed,
        ImportDialog, ImportField, LicenseViewer, Package, QrCodeScanner, Quiz, QuizQuestion,
        WebSource, WebView,
    },
    motion::{
        AnimatePresence, AnimatedGradient, Blink, Confetti, Entrance, Flash, Flip, Glow, LazyLoad,
        LoadingOverlay, Marquee, ParticleBackground, Pulse, Refresh, RefreshIndicator, Reorder,
        Ripple, Shake, Shimmer, SkeletonCard, Stagger, Transition, TypingIndicator,
    },
    primitives::{Icon, IconName},
    settings::{
        AccentColorPicker, FontSizeControl, KeyboardShortcutsList, Proxy, ProxySettings,
        SettingEntry, SettingsLayout, SettingsRow, SettingsSearch, SettingsSection, Shortcut,
        SyntaxThemePicker, ThemeDraft, ThemeEditor, ThemeImporter,
    },
    shell::{
        AboutDialog, ActivityBar, ActivityItem, ColumnShell, Connectivity, CrashReporter,
        OfflineIndicator, ShellColumn, SplashScreen, TabBar, Toolbar, ToolbarGroup,
        ToolbarSeparator, UpdateBanner, UpdateDialog, UpdateState, WindowControls, WindowSwitcher,
        WindowSwitcherItem, WindowTab, ZoomControl, ZoomStep,
    },
    theme::{
        ActiveTheme, ControlSize, Density, Elevation, IconSize, Mode, Platform, Radius, TextSize,
        syntax_themes,
    },
    tooling::{A11yChecker, DesignTokenViewer, EventLogger, FpsMeter, RenderCounter},
    typography::{Caption, Label, Paragraph},
};
use gpui::{
    AnyElement, App, AppContext, DevicePixels, FontStyle, HighlightStyle, Hsla, ImageSource,
    InteractiveElement, IntoElement, ParentElement, RenderImage, Resource, Rgba, Role,
    SharedString, SharedUri, Size, StatefulInteractiveElement, Styled, StyledText, Subscription,
    WeakEntity, Window, div, px, rgb,
};
use jiff::Timestamp;
use serde_json::{Value, json};

use crate::{
    catalogue::{
        CatalogueView, best_body, best_label, best_title, extract_choices, extract_item_objects,
        non_empty_or, prop_bool, prop_disabled, prop_f64, prop_str, value_to_f64,
    },
    dashboard::ScreenNode,
};

const MAX_INPAINT_STROKES: usize = 128;
const MAX_INPAINT_POINTS_PER_STROKE: usize = 512;
const MAX_ANIMATE_PRESENCE_ROWS: usize = 64;
const MAX_CONVERTER_UNITS: usize = 64;
const MAX_CONVERTER_CATEGORIES: usize = 16;

#[derive(Clone, Debug, PartialEq)]
struct ConversionUnit {
    key: String,
    label: String,
    symbol: String,
    scale: f64,
    offset: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct ConversionCategory {
    key: String,
    label: String,
    units: Vec<ConversionUnit>,
    from: String,
    to: String,
}

fn conversion_field<'a>(value: &'a Value, lower: &str, upper: &str) -> Option<&'a Value> {
    value.get(lower).or_else(|| value.get(upper))
}

fn conversion_json(value: &Value) -> Option<Value> {
    match value.as_str() {
        Some(text) => serde_json::from_str(text).ok(),
        None => Some(value.clone()),
    }
}

fn conversion_option<'a>(node: &'a ScreenNode, side: &str, key: &str) -> Option<&'a Value> {
    node.props
        .get(&format!("{side}Options"))?
        .as_array()?
        .iter()
        .take(MAX_CONVERTER_UNITS)
        .find(|option| {
            conversion_field(option, "value", "Value").and_then(Value::as_str) == Some(key)
        })
}

fn conversion_selected_option(node: &ScreenNode, side: &str) -> Option<String> {
    let options = node.props.get(&format!("{side}Options"))?.as_array()?;
    options
        .iter()
        .take(MAX_CONVERTER_UNITS)
        .find(|option| {
            conversion_field(option, "selected", "Selected").and_then(Value::as_bool) == Some(true)
        })
        .and_then(|option| conversion_field(option, "value", "Value"))?
        .as_str()
        .map(ToOwned::to_owned)
}

fn conversion_choice(node: &ScreenNode, side: &str, key: &str, label: &str) -> Choice {
    let option = conversion_option(node, side, key);
    let label = option
        .and_then(|option| conversion_field(option, "label", "Label"))
        .and_then(Value::as_str)
        .unwrap_or(label);
    let mut choice = Choice::new(key.to_owned(), label.to_owned());
    choice.disabled = option
        .and_then(|option| conversion_field(option, "disabled", "Disabled"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    choice
}

fn default_conversion_categories() -> Vec<ConversionCategory> {
    // These definitions match unitCategories in ely-api-native-misc.js.
    let category = |key: &str, from: usize, to: usize, entries: &[(&str, &str, f64)]| {
        let units: Vec<_> = entries
            .iter()
            .map(|(key, symbol, scale)| ConversionUnit {
                key: (*key).into(),
                label: (*key).into(),
                symbol: (*symbol).into(),
                scale: *scale,
                offset: 0.0,
            })
            .collect();
        ConversionCategory {
            key: key.into(),
            label: key.into(),
            from: units[from].key.clone(),
            to: units[to].key.clone(),
            units,
        }
    };
    let mut categories = vec![
        category(
            "Length",
            2,
            5,
            &[
                ("Millimeter", "mm", 0.001),
                ("Centimeter", "cm", 0.01),
                ("Meter", "m", 1.0),
                ("Kilometer", "km", 1000.0),
                ("Inch", "in", 0.0254),
                ("Foot", "ft", 0.3048),
                ("Yard", "yd", 0.9144),
                ("Mile", "mi", 1609.344),
            ],
        ),
        category(
            "Area",
            0,
            3,
            &[
                ("Square meter", "m²", 1.0),
                ("Hectare", "ha", 1e4),
                ("Square kilometer", "km²", 1e6),
                ("Square foot", "ft²", 0.09290304),
                ("Acre", "ac", 4046.8564224),
                ("Square mile", "mi²", 2589988.110336),
            ],
        ),
        category(
            "Volume",
            1,
            6,
            &[
                ("Milliliter", "mL", 0.001),
                ("Liter", "L", 1.0),
                ("Cubic meter", "m³", 1000.0),
                ("US fluid ounce", "fl oz", 0.0295735295625),
                ("US cup", "cup", 0.2365882365),
                ("US pint", "pt", 0.473176473),
                ("US gallon", "gal", 3.785411784),
            ],
        ),
        category(
            "Mass",
            2,
            5,
            &[
                ("Milligram", "mg", 1e-6),
                ("Gram", "g", 0.001),
                ("Kilogram", "kg", 1.0),
                ("Tonne", "t", 1000.0),
                ("Ounce", "oz", 0.028349523125),
                ("Pound", "lb", 0.45359237),
                ("Stone", "st", 6.35029318),
            ],
        ),
        category(
            "Temperature",
            0,
            1,
            &[
                ("Celsius", "°C", 1.0),
                ("Fahrenheit", "°F", 5.0 / 9.0),
                ("Kelvin", "K", 1.0),
            ],
        ),
        category(
            "Speed",
            1,
            2,
            &[
                ("Meter per second", "m/s", 1.0),
                ("Kilometer per hour", "km/h", 1.0 / 3.6),
                ("Mile per hour", "mph", 0.44704),
                ("Knot", "kn", 1852.0 / 3600.0),
            ],
        ),
        category(
            "Data",
            4,
            8,
            &[
                ("Bit", "b", 0.125),
                ("Byte", "B", 1.0),
                ("Kilobyte", "kB", 1e3),
                ("Megabyte", "MB", 1e6),
                ("Gigabyte", "GB", 1e9),
                ("Terabyte", "TB", 1e12),
                ("Kibibyte", "KiB", 1024.0),
                ("Mebibyte", "MiB", 1048576.0),
                ("Gibibyte", "GiB", 1073741824.0),
            ],
        ),
    ];
    categories[4].units[0].offset = 273.15;
    categories[4].units[1].offset = 273.15 - 32.0 * 5.0 / 9.0;
    categories
}

fn conversion_categories(node: &ScreenNode) -> Option<Vec<ConversionCategory>> {
    if let Some(raw) = node.props.get("rates") {
        let raw = conversion_json(raw)?;
        let rates = raw.as_object()?;
        if rates.is_empty() || rates.len() > MAX_CONVERTER_UNITS {
            return None;
        }
        let units: Option<Vec<_>> = rates
            .iter()
            .map(|(key, value)| {
                let rate = value_to_f64(value)?;
                let scale = 1.0 / rate;
                if key.is_empty()
                    || key.len() > 128
                    || rate <= 0.0
                    || !scale.is_finite()
                    || scale <= 0.0
                {
                    return None;
                }
                let label = ["from", "to"]
                    .iter()
                    .find_map(|side| conversion_option(node, side, key))
                    .and_then(|option| conversion_field(option, "label", "Label"))
                    .and_then(Value::as_str)
                    .unwrap_or(key)
                    .to_owned();
                Some(ConversionUnit {
                    key: key.clone(),
                    label,
                    symbol: key.clone(),
                    scale,
                    offset: 0.0,
                })
            })
            .collect();
        let units = units?;
        let first_option = |side| {
            node.props
                .get(&format!("{side}Options"))?
                .as_array()?
                .first()
                .and_then(|option| conversion_field(option, "value", "Value"))?
                .as_str()
                .map(ToOwned::to_owned)
        };
        let from = conversion_selected_option(node, "from")
            .or_else(|| first_option("from"))
            .unwrap_or_else(|| units[0].key.clone());
        let to = conversion_selected_option(node, "to")
            .or_else(|| first_option("to"))
            .unwrap_or_else(|| units[0].key.clone());
        return Some(vec![ConversionCategory {
            key: "custom".into(),
            label: "Units".into(),
            units,
            from,
            to,
        }]);
    }
    let Some(raw) = node.props.get("categories").and_then(conversion_json) else {
        return Some(default_conversion_categories());
    };
    let Some(categories) = raw.as_array().filter(|categories| !categories.is_empty()) else {
        return Some(default_conversion_categories());
    };
    if categories.len() > MAX_CONVERTER_CATEGORIES {
        return None;
    }
    let mut keys = HashSet::new();
    categories
        .iter()
        .map(|category| {
            let key = conversion_field(category, "value", "Value")?.as_str()?;
            if key.is_empty() || key.len() > 128 || !keys.insert(key) {
                return None;
            }
            let raw_units = conversion_field(category, "units", "Units")?.as_array()?;
            if raw_units.is_empty() || raw_units.len() > MAX_CONVERTER_UNITS {
                return None;
            }
            let mut unit_keys = HashSet::new();
            let units: Option<Vec<_>> = raw_units
                .iter()
                .map(|unit| {
                    let key = conversion_field(unit, "value", "Value")?.as_str()?;
                    let scale = conversion_field(unit, "scale", "Scale").and_then(value_to_f64)?;
                    let offset = match conversion_field(unit, "offset", "Offset") {
                        Some(value) => value_to_f64(value)?,
                        None => 0.0,
                    };
                    if key.is_empty() || key.len() > 128 || !unit_keys.insert(key) || scale == 0.0 {
                        return None;
                    }
                    Some(ConversionUnit {
                        key: key.into(),
                        label: conversion_field(unit, "label", "Label")
                            .and_then(Value::as_str)
                            .unwrap_or(key)
                            .into(),
                        symbol: conversion_field(unit, "symbol", "Symbol")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .into(),
                        scale,
                        offset,
                    })
                })
                .collect();
            let units = units?;
            Some(ConversionCategory {
                key: key.into(),
                label: conversion_field(category, "label", "Label")
                    .and_then(Value::as_str)
                    .unwrap_or(key)
                    .into(),
                from: conversion_field(category, "from", "From")
                    .and_then(Value::as_str)
                    .unwrap_or(&units[0].key)
                    .into(),
                to: conversion_field(category, "to", "To")
                    .and_then(Value::as_str)
                    .unwrap_or(&units[0].key)
                    .into(),
                units,
            })
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
struct ConversionSelection {
    category: String,
    from: String,
    to: String,
}

fn initial_conversion_selection(
    node: &ScreenNode,
    categories: &[ConversionCategory],
) -> ConversionSelection {
    let category = prop_str(node, "category")
        .filter(|value| !value.is_empty())
        .or_else(|| conversion_selected_option(node, "category"))
        .unwrap_or_else(|| categories[0].key.clone());
    let selected = categories.iter().find(|item| item.key == category);
    let from = prop_str(node, "from")
        .filter(|value| !value.is_empty())
        .or_else(|| conversion_selected_option(node, "from"))
        .unwrap_or_else(|| selected.map(|item| item.from.clone()).unwrap_or_default());
    let to = prop_str(node, "to")
        .filter(|value| !value.is_empty())
        .or_else(|| conversion_selected_option(node, "to"))
        .unwrap_or_else(|| selected.map(|item| item.to.clone()).unwrap_or_default());
    ConversionSelection { category, from, to }
}

#[derive(Clone)]
struct ConversionState {
    categories: Vec<ConversionCategory>,
    selected: ConversionSelection,
    initial: ConversionSelection,
}

impl ConversionState {
    fn new(node: &ScreenNode) -> Option<Self> {
        let categories = conversion_categories(node)?;
        let initial = initial_conversion_selection(node, &categories);
        Some(Self {
            categories,
            selected: initial.clone(),
            initial,
        })
    }

    fn sync(&mut self, next: Self) {
        if self.categories != next.categories || self.initial != next.initial {
            *self = next;
        }
    }

    fn select_category(&mut self, key: &str) {
        if let Some(category) = self.categories.iter().find(|category| category.key == key) {
            self.selected = ConversionSelection {
                category: key.into(),
                from: category.from.clone(),
                to: category.to.clone(),
            };
        }
    }

    fn units(&self) -> &[ConversionUnit] {
        self.categories
            .iter()
            .find(|category| category.key == self.selected.category)
            .map(|category| category.units.as_slice())
            .unwrap_or_default()
    }

    fn swap(&mut self) {
        std::mem::swap(&mut self.selected.from, &mut self.selected.to);
    }

    fn payload(&self, input: &str) -> Value {
        json!({"input": input, "value": conversion_value(input, &self.selected.from, &self.selected.to, self.units()),
            "from": self.selected.from, "to": self.selected.to, "category": self.selected.category})
    }
}

fn conversion_value(input: &str, from: &str, to: &str, units: &[ConversionUnit]) -> Option<f64> {
    let amount: f64 = input
        .trim()
        .replace('−', "-")
        .replace(',', "")
        .parse()
        .ok()?;
    let source = units.iter().find(|unit| unit.key == from)?;
    let target = units.iter().find(|unit| unit.key == to)?;
    let value = (amount * source.scale + source.offset - target.offset) / target.scale;
    (amount.is_finite() && value.is_finite()).then_some(value)
}

fn conversion_output(value: Option<f64>, symbol: &str) -> String {
    value
        .map(|value| {
            // Match the web converter's six significant display digits, retaining full precision in events.
            let rounded = format!("{value:.5e}").parse::<f64>().unwrap_or(value);
            let rounded = if rounded == 0.0 { 0.0 } else { rounded };
            format!("{rounded} {symbol}").trim().to_owned()
        })
        .unwrap_or_else(|| "—".into())
}

struct ConversionInput {
    input: gpui::Entity<TextInput>,
    initial: String,
    _subscription: gpui::Subscription,
}

#[cfg(test)]
mod conversion_tests {
    use super::*;

    fn converter(props: Value) -> ScreenNode {
        serde_json::from_value(
            json!({"id": "converter", "type": "misc/UnitConverter", "props": props}),
        )
        .unwrap()
    }

    #[test]
    fn caller_rates_and_selected_options_produce_the_expected_result() {
        for rates in [
            json!({"meter": 1, "foot": 3.28084}),
            json!(r#"{"meter":1,"foot":3.28084}"#),
        ] {
            let node = converter(json!({"rates": rates,
                "fromOptions": [{"value": "meter", "label": "Metres", "selected": true}],
                "toOptions": [{"value": "foot", "label": "Feet", "selected": true}]}));
            let state = ConversionState::new(&node).unwrap();
            let units = state.units();
            let (from, to) = (&state.selected.from, &state.selected.to);
            let value = conversion_value("3", from, to, units).unwrap();
            assert!((value - 9.84252).abs() < 1e-10);
            assert!((conversion_value("3.28084", to, from, units).unwrap() - 1.0).abs() < 1e-10);
            assert_eq!(
                units.iter().find(|unit| unit.key == "meter").unwrap().label,
                "Metres"
            );
        }
    }

    #[test]
    fn invalid_and_excessive_rates_do_not_create_a_converter() {
        for rates in [
            json!({}),
            json!({"unit": 0}),
            json!({"unit": -1}),
            json!({"unit": "NaN"}),
            json!("invalid"),
        ] {
            assert!(ConversionState::new(&converter(json!({"rates": rates}))).is_none());
        }
        let rates: serde_json::Map<String, Value> = (0..=MAX_CONVERTER_UNITS)
            .map(|index| (format!("unit-{index}"), json!(1)))
            .collect();
        assert!(ConversionState::new(&converter(json!({"rates": rates}))).is_none());
    }

    #[test]
    fn conversion_reports_invalid_input_and_overflow_as_null() {
        let state =
            ConversionState::new(&converter(json!({"rates": {"meter": 1, "foot": 3.28084},
            "from": "meter", "to": "foot"})))
            .unwrap();
        let units = state.units();
        for input in ["", "words", "NaN", "inf", "1e308"] {
            assert_eq!(state.payload(input)["value"], Value::Null);
        }
        assert_eq!(conversion_value("3", "unknown", "foot", &units), None);
        assert!(
            (conversion_value("−1,000", "meter", "foot", &units).unwrap() + 3280.84).abs() < 1e-10
        );
    }

    #[test]
    fn no_rates_props_control_default_categories_and_affine_conversion() {
        let node = converter(
            json!({"category": "Temperature", "from": "Fahrenheit", "to": "Celsius", "value": 32}),
        );
        let state = ConversionState::new(&node).unwrap();
        assert_eq!(state.categories.len(), 7);
        assert_eq!(state.selected.category, "Temperature");
        let payload = state.payload(&prop_str(&node, "value").unwrap());
        assert!(payload["value"].as_f64().unwrap().abs() < 1e-10);
        assert_eq!(payload["category"], "Temperature");
        assert_eq!(payload["from"], "Fahrenheit");
        assert_eq!(payload["to"], "Celsius");
        assert_eq!(conversion_output(Some(32.0), "°F"), "32 °F");
        assert_eq!(conversion_output(Some(1.23456789123), "m"), "1.23457 m");
    }

    #[test]
    fn default_unit_pairs_and_category_switch_swap_and_payload_are_consistent() {
        let mut state = ConversionState::new(&converter(json!({}))).unwrap();
        assert_eq!(state.selected.from, "Meter");
        assert_eq!(state.selected.to, "Foot");
        state.select_category("Temperature");
        assert_eq!(state.selected.from, "Celsius");
        assert_eq!(state.selected.to, "Fahrenheit");
        assert!((state.payload("0")["value"].as_f64().unwrap() - 32.0).abs() < 1e-10);
        state.swap();
        assert!(state.payload("32")["value"].as_f64().unwrap().abs() < 1e-10);
        state.select_category("Data");
        assert_eq!(state.selected.from, "Gigabyte");
        assert_eq!(state.selected.to, "Gibibyte");
        assert_eq!(state.payload("1")["value"], json!(1e9 / 1073741824.0));
    }

    #[test]
    fn custom_categories_accept_json_text_and_typed_lower_camel_keys() {
        for categories in [
            json!([{"Value": "custom", "Label": "Caller category", "From": "a", "To": "b",
                "Units": [{"Value": "a", "Label": "Source", "Symbol": "A", "Scale": 2, "Offset": 10},
                    {"Value": "b", "Label": "Target", "Symbol": "B", "Scale": 5}]}]).to_string().into(),
            json!([{"value": "custom", "label": "Caller category", "from": "a", "to": "b",
                "units": [{"value": "a", "label": "Source", "symbol": "A", "scale": 2, "offset": 10},
                    {"value": "b", "label": "Target", "symbol": "B", "scale": 5}]}]),
        ] {
            let state = ConversionState::new(&converter(json!({"categories": categories}))).unwrap();
            assert_eq!(state.categories[0].label, "Caller category");
            assert_eq!(state.units()[1].symbol, "B");
            assert_eq!(state.payload("0")["value"], json!(2.0));
            assert_eq!(state.payload("5")["value"], json!(4.0));
        }
        let state = ConversionState::new(&converter(json!({"categories": [{
        "value": "reverse", "from": "a", "to": "b", "units": [
            {"value": "a", "scale": -2, "offset": 10}, {"value": "b", "scale": 5}
        ]}]})))
        .unwrap();
        assert_eq!(state.payload("3")["value"], json!(0.8));
    }

    #[test]
    fn category_options_and_explicit_selection_have_defined_precedence() {
        let node = converter(
            json!({"categoryOptions": [{"value": "Temperature", "label": "Heat", "selected": true}],
            "fromOptions": [{"value": "Kelvin", "selected": true}]}),
        );
        let state = ConversionState::new(&node).unwrap();
        assert_eq!(state.selected.category, "Temperature");
        assert_eq!(state.selected.from, "Kelvin");
        let explicit = converter(json!({"category": "Length", "from": "Inch", "to": "Meter",
            "categoryOptions": [{"value": "Temperature", "selected": true}]}));
        let state = ConversionState::new(&explicit).unwrap();
        assert_eq!(state.selected.category, "Length");
        assert_eq!(state.payload("1")["value"], json!(0.0254));
    }

    #[test]
    fn rates_override_categories_and_use_option_defaults() {
        let node = converter(
            json!({"rates": {"a": 1, "b": 2}, "categories": [{"invalid": true}],
            "fromOptions": [{"value": "a"}], "toOptions": [{"value": "b"}]}),
        );
        let state = ConversionState::new(&node).unwrap();
        assert_eq!(state.categories.len(), 1);
        assert_eq!(state.payload("3")["category"], "custom");
        assert_eq!(state.payload("3")["value"], json!(6.0));
    }

    #[test]
    fn unchanged_props_preserve_local_selection_and_changed_props_replace_it() {
        let node = converter(json!({}));
        let mut state = ConversionState::new(&node).unwrap();
        state.select_category("Mass");
        state.swap();
        let selected = state.selected.clone();
        state.sync(ConversionState::new(&node).unwrap());
        assert_eq!(state.selected, selected);
        let next = converter(json!({"category": "Temperature", "from": "Kelvin", "to": "Celsius"}));
        state.sync(ConversionState::new(&next).unwrap());
        assert_eq!(state.selected.from, "Kelvin");
        assert_eq!(state.selected.to, "Celsius");
        assert_eq!(state.selected.category, "Temperature");
    }

    #[test]
    fn invalid_or_unknown_selection_produces_null_instead_of_a_false_result() {
        let state = ConversionState::new(&converter(json!({"category": "missing"}))).unwrap();
        assert!(state.units().is_empty());
        assert_eq!(state.payload("1")["value"], Value::Null);
        let state = ConversionState::new(&converter(json!({"from": "missing"}))).unwrap();
        assert_eq!(state.payload("1")["value"], Value::Null);
        assert_eq!(conversion_output(None, ""), "—");
    }

    #[test]
    fn malformed_duplicate_and_excessive_category_definitions_are_rejected() {
        let category = json!({"value": "custom", "units": [{"value": "a", "scale": 1}]});
        for categories in [
            json!([{"value": "custom", "units": []}]),
            json!([{"value": "custom", "units": [{"value": "a", "scale": 0}]}]),
            json!([{"value": "custom", "units": [{"value": "a", "scale": 1, "offset": "NaN"}]}]),
            json!([{"value": "custom", "units": [{"value": "a", "scale": 1}, {"value": "a", "scale": 2}]}]),
            json!([category.clone(), category.clone()]),
            json!(vec![category; MAX_CONVERTER_CATEGORIES + 1]),
        ] {
            assert!(ConversionState::new(&converter(json!({"categories": categories}))).is_none());
        }
        let units: Vec<_> = (0..=MAX_CONVERTER_UNITS)
            .map(|index| json!({"value": format!("u-{index}"), "scale": 1}))
            .collect();
        assert!(
            ConversionState::new(&converter(
                json!({"categories": [{"value": "large", "units": units}]})
            ))
            .is_none()
        );
        for categories in [json!([]), json!("invalid JSON"), Value::Null] {
            assert_eq!(
                ConversionState::new(&converter(json!({"categories": categories})))
                    .unwrap()
                    .categories
                    .len(),
                7
            );
        }
    }

    #[test]
    fn caller_option_labels_and_disabled_state_reach_native_choices() {
        let node = converter(
            json!({"categoryOptions": [{"value": "Temperature", "label": "Heat", "disabled": true}],
            "fromOptions": [{"value": "Celsius", "label": "Caller degrees"}]}),
        );
        let category = conversion_choice(&node, "category", "Temperature", "Temperature");
        assert_eq!(category.label.as_ref(), "Heat");
        assert!(category.disabled);
        let unit = conversion_choice(&node, "from", "Celsius", "Celsius");
        assert_eq!(unit.label.as_ref(), "Caller degrees");
        assert!(!unit.disabled);
    }

    #[gpui::test]
    fn native_converter_input_swap_category_and_disabled_state(cx: &mut gpui::TestAppContext) {
        use gpui::Modifiers;
        cx.update(ely_gpui_component::init_for_tests);
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        let screen: crate::dashboard::Screen = serde_json::from_value(json!({
            "version": "1", "id": "converter-test",
            "root": {"id": "converter", "type": "misc/UnitConverter",
                "props": {"category": "Temperature", "from": "Celsius", "to": "Fahrenheit", "value": "0"}}
        })).unwrap();
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen.clone(), window, cx).unwrap()
            })
        });
        vcx.run_until_parked();
        let input = vcx
            .debug_bounds("unit-converter-converter-input")
            .expect("rendered value input");
        vcx.simulate_click(input.center(), Modifiers::none());
        vcx.simulate_keystrokes("secondary-a 1 0 0");
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            let event = view.events().last().expect("input change");
            assert_eq!(event.value["input"], "100");
            assert!((event.value["value"].as_f64().unwrap() - 212.0).abs() < 1e-10);
        });
        let swap = vcx
            .debug_bounds("unit-converter-converter-swap")
            .expect("rendered swap");
        vcx.simulate_click(swap.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            let event = view.events().last().expect("swap change");
            assert_eq!(event.value["from"], "Fahrenheit");
            assert_eq!(event.value["to"], "Celsius");
            assert!((event.value["value"].as_f64().unwrap() - 37.77777777777778).abs() < 1e-10);
        });
        let category = vcx
            .debug_bounds("unit-converter-converter-category")
            .expect("rendered category");
        vcx.simulate_click(category.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.simulate_keystrokes("end enter");
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            let event = view.events().last().expect("category change");
            assert_eq!(event.value["category"], "Data");
            assert_eq!(event.value["from"], "Gigabyte");
            assert_eq!(event.value["to"], "Gibibyte");
            assert_eq!(event.value["value"], json!(100.0 * 1e9 / 1073741824.0));
        });
        let mut disabled_screen = screen;
        disabled_screen
            .root
            .props
            .insert("disabled".into(), json!(true));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(disabled_screen, window, cx).unwrap();
                view.drain_events();
            })
        });
        vcx.run_until_parked();
        for selector in [
            "unit-converter-converter-input",
            "unit-converter-converter-swap",
            "unit-converter-converter-category",
        ] {
            let bounds = vcx.debug_bounds(selector).unwrap();
            vcx.simulate_click(bounds.center(), Modifiers::none());
            vcx.simulate_keystrokes("9 enter");
            vcx.run_until_parked();
        }
        vcx.read_entity(&view, |view, _| {
            assert!(view.events().is_empty(), "disabled controls emitted events")
        });
    }

    #[gpui::test]
    fn native_converter_custom_categories_options_and_prop_updates(cx: &mut gpui::TestAppContext) {
        use gpui::Modifiers;
        cx.update(ely_gpui_component::init_for_tests);
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        let categories = json!([
            {"Value": "plain", "From": "a", "To": "b",
                "Units": [{"Value": "a", "Scale": 2}, {"Value": "b", "Scale": 4}]},
            {"Value": "offset", "From": "c", "To": "k",
                "Units": [{"Value": "c", "Symbol": "°C", "Scale": 1, "Offset": 273.15},
                    {"Value": "k", "Symbol": "K", "Scale": 1}]}
        ]);
        let mut screen: crate::dashboard::Screen = serde_json::from_value(json!({
            "version": "1", "id": "custom-converter-test",
            "root": {"id": "converter", "type": "misc/UnitConverter", "props": {
                "categories": categories.to_string(), "value": "0",
                "categoryOptions": [{"value": "plain", "label": "Ratios"},
                    {"value": "offset", "label": "Caller temperature", "selected": true}]
            }}
        }))
        .unwrap();
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen.clone(), window, cx).unwrap()
            })
        });
        vcx.run_until_parked();
        let swap = vcx
            .debug_bounds("unit-converter-converter-swap")
            .expect("custom category rendered");
        vcx.simulate_click(swap.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            let payload = &view.events().last().expect("custom swap change").value;
            assert_eq!(payload["category"], "offset");
            assert_eq!(payload["from"], "k");
            assert_eq!(payload["to"], "c");
            assert_eq!(payload["value"], json!(-273.15));
        });
        screen.root.props = serde_json::from_value(json!({
            "category": "Temperature", "from": "Fahrenheit", "to": "Celsius", "value": "32"
        }))
        .unwrap();
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
        });
        vcx.run_until_parked();
        let swap = vcx.debug_bounds("unit-converter-converter-swap").unwrap();
        vcx.simulate_click(swap.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            let payload = &view
                .events()
                .last()
                .expect("updated props swap change")
                .value;
            assert_eq!(payload["input"], "32");
            assert_eq!(payload["category"], "Temperature");
            assert_eq!(payload["from"], "Celsius");
            assert_eq!(payload["to"], "Fahrenheit");
            assert!((payload["value"].as_f64().unwrap() - 89.6).abs() < 1e-10);
        });
    }
}

fn clamp01(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn norm_share(v: f64) -> f32 {
    if !v.is_finite() {
        return 0.0;
    }
    if v > 1.0 {
        clamp01((v / 100.0) as f32)
    } else {
        clamp01(v as f32)
    }
}

fn img_source(text: &str) -> ImageSource {
    if text.starts_with("http://") || text.starts_with("https://") {
        SharedUri::from(text.to_owned()).into()
    } else {
        PathBuf::from(text).into()
    }
}

fn res_source(text: &str) -> Resource {
    if text.starts_with("http://") || text.starts_with("https://") {
        Resource::Uri(SharedUri::from(text.to_owned()))
    } else {
        Resource::Path(Arc::from(std::path::Path::new(text)))
    }
}

fn parse_ratio_value(v: &Value) -> Option<f32> {
    if let Some(n) = value_to_f64(v) {
        let r = n as f32;
        if r.is_finite() && r > 0.0 {
            return Some(r);
        }
    }
    if let Some(s) = v.as_str() {
        let trimmed = s.trim();
        if let Some((w, h)) = trimmed.split_once(':')
            && let (Ok(wn), Ok(hn)) = (w.trim().parse::<f32>(), h.trim().parse::<f32>())
            && wn.is_finite()
            && hn.is_finite()
            && wn > 0.0
            && hn > 0.0
        {
            return Some(wn / hn);
        }
        if let Ok(r) = trimmed.parse::<f32>()
            && r.is_finite()
            && r > 0.0
        {
            return Some(r);
        }
    }
    None
}

fn parse_ratio(node: &ScreenNode, fallback: f32) -> f32 {
    node.props
        .get("ratio")
        .or_else(|| node.props.get("aspectRatio"))
        .and_then(parse_ratio_value)
        .filter(|r| r.is_finite() && *r > 0.0)
        .unwrap_or(fallback)
}

fn parse_duration_val(v: &Value) -> Option<Duration> {
    if let Some(n) = value_to_f64(v)
        && n.is_finite()
        && n >= 0.0
    {
        return Some(Duration::from_secs_f64(n.min(86_400.0)));
    }
    if let Some(s) = v.as_str() {
        let text = s.trim();
        if let Ok(secs) = text.parse::<f64>()
            && secs.is_finite()
            && secs >= 0.0
        {
            return Some(Duration::from_secs_f64(secs.min(86_400.0)));
        }
        let (clock, frac) = text.split_once('.').unwrap_or((text, ""));
        let parts: Option<Vec<u64>> = clock.split(':').map(|p| p.parse().ok()).collect();
        if let Some(parts) = parts {
            let secs = match parts.as_slice() {
                [m, s] => m.saturating_mul(60).saturating_add(*s),
                [h, m, s] => h
                    .saturating_mul(3600)
                    .saturating_add(m.saturating_mul(60))
                    .saturating_add(*s),
                _ => return None,
            };
            let millis = match frac.len() {
                0 => 0u64,
                1..=3 if frac.chars().all(|c| c.is_ascii_digit()) => {
                    format!("{frac:0<3}").parse().unwrap_or(0)
                }
                _ => 0,
            };
            return Some(Duration::from_millis(
                secs.saturating_mul(1000).saturating_add(millis),
            ));
        }
    }
    None
}

fn parse_peaks(node: &ScreenNode) -> Vec<f32> {
    let raw_vals: Vec<f32> = if let Some(arr) = node.props.get("samples").and_then(Value::as_array)
    {
        arr.iter()
            .filter_map(|item| {
                item.get("height")
                    .and_then(value_to_f64)
                    .or_else(|| value_to_f64(item))
                    .map(|v| v.max(0.0) as f32)
            })
            .collect()
    } else if let Some(arr) = node.props.get("peaks").and_then(Value::as_array) {
        arr.iter()
            .filter_map(|v| value_to_f64(v).map(|n| n.max(0.0) as f32))
            .collect()
    } else if let Some(s) = prop_str(node, "peaks")
        && let Ok(arr) = serde_json::from_str::<Vec<f64>>(&s)
    {
        arr.into_iter()
            .filter(|n| n.is_finite())
            .map(|n| n.max(0.0) as f32)
            .collect()
    } else {
        Vec::new()
    };
    if raw_vals.is_empty() {
        return vec![0.2, 0.5, 0.85, 0.4, 0.7, 0.55, 0.9, 0.35];
    }
    let max_val = raw_vals.iter().copied().fold(0.0_f32, f32::max);
    if max_val > 1.0 {
        let scale = max_val.max(1.0);
        raw_vals.into_iter().map(|v| clamp01(v / scale)).collect()
    } else {
        raw_vals.into_iter().map(clamp01).collect()
    }
}

fn parse_icon(name: Option<&str>, fallback: IconName) -> IconName {
    match name.unwrap_or("") {
        "folder" => IconName::Folder,
        "search" => IconName::Search,
        "git-branch" => IconName::GitBranch,
        "bug" => IconName::Bug,
        "puzzle" => IconName::Puzzle,
        "user" => IconName::User,
        "settings" => IconName::Settings,
        "palette" => IconName::Palette,
        "keyboard" => IconName::Keyboard,
        "globe" => IconName::Globe,
        "shield" => IconName::Shield,
        "bell" => IconName::Bell,
        "power" => IconName::Power,
        "hard-drive" => IconName::HardDrive,
        "wrench" => IconName::Wrench,
        "undo-2" | "undo" => IconName::Undo2,
        "redo-2" | "redo" => IconName::Redo2,
        "bold" => IconName::Bold,
        "italic" => IconName::Italic,
        "underline" => IconName::Underline,
        "align-left" => IconName::AlignLeft,
        "align-center" => IconName::AlignCenter,
        "align-right" => IconName::AlignRight,
        "share-2" | "share" => IconName::Share2,
        "panel-left" => IconName::PanelLeft,
        "panel-right" => IconName::PanelRight,
        "arrow-left" => IconName::ArrowLeft,
        "arrow-right" => IconName::ArrowRight,
        "info" => IconName::Info,
        "square-pen" => IconName::SquarePen,
        "inbox" => IconName::Inbox,
        "mic" => IconName::Mic,
        "video" => IconName::Video,
        "volume-2" => IconName::Volume2,
        "play" => IconName::Play,
        "pause" => IconName::Pause,
        "plus" => IconName::Plus,
        "sparkles" => IconName::Sparkles,
        _ => fallback,
    }
}

fn snap_speed(raw: f64) -> f32 {
    if !raw.is_finite() {
        return 1.0;
    }
    let target = raw as f32;
    SPEEDS
        .iter()
        .copied()
        .min_by(|a, b| (a - target).abs().total_cmp(&(b - target).abs()))
        .unwrap_or(1.0)
}

fn parse_hex_color(s: &str) -> Option<Hsla> {
    let hex = s.trim().strip_prefix('#')?;
    if hex.len() == 6
        && let Ok(val) = u32::from_str_radix(hex, 16)
    {
        return Some(rgb(val).into());
    }
    None
}

const THEME_PALETTE_KEYS: [&str; 12] = [
    "bg",
    "surface",
    "border",
    "fg",
    "fg_muted",
    "accent",
    "on_accent",
    "focus",
    "link",
    "success",
    "warning",
    "danger",
];

#[derive(Clone)]
struct ThemeCustomColor {
    label: String,
    token: String,
    color: Hsla,
}

#[derive(Clone)]
struct ThemeEditorForm {
    draft: ThemeDraft,
    tokens: String,
    custom_colors: Vec<ThemeCustomColor>,
}

struct HeldThemeTokens {
    field: gpui::Entity<TextInput>,
    _subscription: Subscription,
}

fn valid_theme_token(token: &str) -> bool {
    let Some(rest) = token.strip_prefix("--") else {
        return false;
    };
    let mut characters = rest.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    first.is_ascii_alphabetic()
        && characters.all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-'
        })
}

fn theme_slider_seed(value: Option<f64>, min: f64, max: f64) -> Option<f32> {
    value
        .filter(|value| value.is_finite())
        .map(|value| value.clamp(min, max) as f32)
}

fn theme_editor_seed(node: &ScreenNode, mut draft: ThemeDraft) -> ThemeEditorForm {
    let density = prop_str(node, "density").and_then(|density| match density.as_str() {
        "compact" => Some(Density::Compact),
        "standard" => Some(Density::Standard),
        "comfortable" => Some(Density::Comfortable),
        _ => None,
    });
    let radius = prop_f64(node, "radius");
    let font_scale = prop_f64(node, "fontScale");
    let high_contrast = node.props.get("highContrast").and_then(Value::as_bool);
    let reduced_motion = node.props.get("reducedMotion").and_then(Value::as_bool);
    let mut custom_colors = Vec::new();
    if let Some(colors_prop) = node.props.get("colors").and_then(Value::as_array) {
        for color in colors_prop {
            let token = color
                .get("token")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let value = color
                .get("color")
                .and_then(Value::as_str)
                .and_then(parse_hex_color);
            if let (Some(token), Some(value)) = (token, value) {
                let palette_token = token.trim_start_matches("--").replace('-', "_");
                if THEME_PALETTE_KEYS.contains(&palette_token.as_str()) {
                    *draft.colors.token_mut(&palette_token) = value;
                } else if valid_theme_token(&token) {
                    custom_colors.push(ThemeCustomColor {
                        label: color
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or(&token)
                            .to_owned(),
                        token,
                        color: value,
                    });
                }
            }
        }
    }
    if let Some(density) = density {
        draft.density = density;
    }
    if let Some(radius) = theme_slider_seed(radius, 0.0, 2.0) {
        draft.radius_scale = radius;
    }
    if let Some(font_scale) = theme_slider_seed(font_scale, 0.85, 1.3) {
        draft.font_scale = font_scale;
    }
    if let Some(high_contrast) = high_contrast {
        draft.high_contrast = high_contrast;
    }
    if let Some(reduced_motion) = reduced_motion {
        draft.reduced_motion = reduced_motion;
    }
    ThemeEditorForm {
        draft,
        tokens: prop_str(node, "tokens")
            .filter(|tokens| !tokens.is_empty())
            .or_else(|| prop_str(node, "value"))
            .unwrap_or_default(),
        custom_colors,
    }
}

fn theme_hex(color: Hsla) -> String {
    let rgb = color.to_rgb();
    format!(
        "#{:02X}{:02X}{:02X}",
        (rgb.r * 255.).round() as u8,
        (rgb.g * 255.).round() as u8,
        (rgb.b * 255.).round() as u8
    )
}

fn theme_draft_value(draft: &ThemeDraft, tokens: &str) -> Value {
    let colors = THEME_PALETTE_KEYS
        .into_iter()
        .map(|key| {
            (
                key.to_owned(),
                Value::String(theme_hex(draft.colors.token(key))),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    json!({
        "density": format!("{:?}", draft.density).to_ascii_lowercase(),
        "radiusScale": draft.radius_scale,
        "fontScale": draft.font_scale,
        "highContrast": draft.high_contrast,
        "reducedMotion": draft.reduced_motion,
        "colors": colors,
        "tokens": tokens,
    })
}

fn theme_form_data(form: &ThemeEditorForm) -> serde_json::Map<String, Value> {
    let draft = &form.draft;
    let mut data = serde_json::Map::from_iter([
        (
            "density".into(),
            Value::String(format!("{:?}", draft.density).to_ascii_lowercase()),
        ),
        (
            "radius".into(),
            Value::String(draft.radius_scale.to_string()),
        ),
        (
            "fontScale".into(),
            Value::String(draft.font_scale.to_string()),
        ),
        ("tokens".into(), Value::String(form.tokens.clone())),
    ]);
    if draft.high_contrast {
        data.insert("highContrast".into(), Value::String("on".into()));
    }
    if draft.reduced_motion {
        data.insert("reducedMotion".into(), Value::String("on".into()));
    }
    data
}

fn theme_form_values(data: &serde_json::Map<String, Value>) -> Value {
    let names = [
        "density",
        "radius",
        "fontScale",
        "highContrast",
        "reducedMotion",
        "tokens",
    ];
    Value::Array(
        names
            .into_iter()
            .filter_map(|name| data.get(name).cloned().map(|value| json!([name, value])))
            .collect(),
    )
}

fn replace_theme_token(tokens: &str, token: &str, value: &str) -> String {
    let mut replaced = false;
    let mut result = String::with_capacity(tokens.len() + token.len() + value.len() + 4);
    for segment in tokens.split_inclusive('\n') {
        let (line, ending) = if let Some(line) = segment.strip_suffix("\r\n") {
            (line, "\r\n")
        } else if let Some(line) = segment.strip_suffix('\n') {
            (line, "\n")
        } else {
            (segment, "")
        };
        if line
            .split_once(':')
            .is_some_and(|(name, _)| name.trim() == token)
        {
            replaced = true;
            result.push_str(&format!("{token}: {value};"));
            result.push_str(ending);
        } else {
            result.push_str(segment);
        }
    }
    if replaced {
        return result;
    }
    if !tokens.is_empty() {
        if !tokens.trim_end().ends_with(';') {
            result.push(';');
        }
        result.push('\n');
    }
    result.push_str(&format!("{token}: {value};"));
    result
}

fn theme_tokens_input(
    eid: &SharedString,
    state: &gpui::Entity<ThemeEditorForm>,
    disabled: bool,
    state_key: &str,
    node_type: &str,
    view: &WeakEntity<CatalogueView>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<TextInput> {
    let (state, key, node_type, view) = (
        state.clone(),
        state_key.to_owned(),
        node_type.to_owned(),
        view.clone(),
    );
    let initial = state.read(cx).tokens.clone();
    let held = window.use_keyed_state(
        (gpui::ElementId::from(eid.clone()), "theme-tokens"),
        cx,
        move |window, cx| {
            let field = cx.new(|cx| {
                let mut field = TextInput::new(window, cx)
                    .placeholder("Theme tokens")
                    .multi_line(4, 12);
                if !initial.is_empty() {
                    field.set_text(initial, cx);
                }
                field
            });
            let subscription = cx.subscribe_in(
                &field,
                window,
                move |_, input, event: &InputEvent, _, cx| {
                    if *event != InputEvent::Changed {
                        return;
                    }
                    let tokens = input.read(cx).text().to_owned();
                    state.update(cx, |form, cx| {
                        if form.tokens != tokens {
                            form.tokens = tokens.clone();
                            cx.notify();
                        }
                    });
                    emit_event(
                        &view,
                        &key,
                        &node_type,
                        "ely:change",
                        json!({"name": "tokens", "value": tokens}),
                        cx,
                    );
                },
            );
            HeldThemeTokens {
                field,
                _subscription: subscription,
            }
        },
    );
    let field = held.read(cx).field.clone();
    if field.read(cx).is_disabled() != disabled {
        field.update(cx, |field, cx| field.set_disabled(disabled, cx));
    }
    field
}

fn emit_event(
    view: &WeakEntity<CatalogueView>,
    key: &str,
    ntype: &str,
    event: &str,
    val: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |this, cx| {
        this.trigger_event(key, ntype, event, val, cx);
    });
}

fn parse_json_array(node: &ScreenNode, key: &str) -> Vec<Value> {
    if let Some(arr) = node.props.get(key).and_then(Value::as_array) {
        return arr.clone();
    }
    if let Some(raw) = prop_str(node, key)
        && let Ok(arr) = serde_json::from_str::<Vec<Value>>(&raw)
    {
        return arr;
    }
    Vec::new()
}

fn parse_f64_series(node: &ScreenNode, key: &str) -> Vec<f64> {
    let bound = CHART_LIMIT * 0.5;
    parse_json_array(node, key)
        .iter()
        .filter_map(value_to_f64)
        .map(|v| v.clamp(-bound, bound))
        .collect()
}

fn fresh_presence_key(rows: &[(String, String, bool)], base: &str) -> String {
    (0..=MAX_ANIMATE_PRESENCE_ROWS)
        .map(|index| format!("{base}-{index}"))
        .find(|candidate| rows.iter().all(|(key, _, _)| key != candidate))
        .expect("a bounded presence list has a free key")
}

#[cfg(test)]
mod presence_tests {
    use super::*;
    #[test]
    fn adding_after_middle_removal_keeps_distinct_keys() {
        let rows = vec![
            ("item-0".into(), "First".into(), true),
            ("item-2".into(), "Third".into(), true),
        ];
        assert_eq!(fresh_presence_key(&rows, "item"), "item-1");
    }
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
    render_generative(kind, node, eid, state_key, view_state, window, cx, view)
        .or_else(|| render_media(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| render_misc(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| render_motion(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| {
            render_rendering_settings(kind, node, eid, state_key, view_state, window, cx, view)
        })
        .or_else(|| render_shell(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| render_theme_tooling(kind, node, eid, state_key, view_state, window, cx, view))
}

mod generation;
use generation::render_generative;
mod media;
use media::render_media;
mod misc;
use misc::render_misc;
mod motion;
use motion::render_motion;
mod settings;
use settings::render_rendering_settings;
mod shell;
use shell::render_shell;
mod theme;
use theme::render_theme_tooling;
