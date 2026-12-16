//! Exercises the catalogue contracts whose declared event wiring still needs
//! direct interaction evidence. Each case loads the shipped catalogue fixture
//! or a minimal valid contract input, performs a real interaction, and asserts
//! the emitted event belongs to that contract.
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use flate2::read::GzDecoder;
use gpui::{
    AppContext, Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext,
    accesskit::{Action, ActionRequest, NodeId, TreeId},
    point, px, size,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct CatalogueFixture {
    name: String,
    props: BTreeMap<String, Value>,
}

fn fixtures() -> &'static Vec<CatalogueFixture> {
    static FIXTURES: OnceLock<Vec<CatalogueFixture>> = OnceLock::new();
    FIXTURES.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("gohtmx")
            .join("testdata")
            .join("catalogue_fixtures.json.gz");
        let compressed = fs::read(path).expect("read catalogue fixtures");
        let mut decoder = GzDecoder::new(&compressed[..]);
        let mut raw = Vec::new();
        decoder.read_to_end(&mut raw).expect("decompress fixtures");
        serde_json::from_slice(&raw).expect("decode fixtures")
    })
}

fn fixture(name: &str) -> Value {
    let found = fixtures()
        .iter()
        .find(|fixture| fixture.name == name)
        .unwrap_or_else(|| panic!("missing catalogue fixture {name}"));
    serde_json::to_value(&found.props).expect("serialize fixture props")
}

fn leaked(selector: String) -> &'static str {
    Box::leak(selector.into_boxed_str())
}

fn click_selector(vcx: &mut VisualTestContext, selector: &'static str) {
    let bounds = vcx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing rendered selector {selector}"));
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn click_dynamic(vcx: &mut VisualTestContext, selector: String) {
    click_selector(vcx, leaked(selector));
}

fn a11y_click(vcx: &mut VisualTestContext, label: &str) -> bool {
    let Some(raw) = vcx.update(|window, _| window.debug_a11y_tree_json()) else {
        return false;
    };
    let Ok(tree) = serde_json::from_str::<Value>(&raw) else {
        return false;
    };
    let Some(nodes) = tree.get("nodes").and_then(Value::as_object) else {
        return false;
    };
    let mut target = None;
    for node in nodes.values() {
        let Some(aria) = node.get("aria") else {
            continue;
        };
        if aria.get("disabled").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        if aria.get("label").and_then(Value::as_str) != Some(label) {
            continue;
        }
        let clickable = aria
            .get("on_action")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|action| action == "Click");
        if !clickable {
            continue;
        }
        if let Some(id) = node
            .get("accesskit_id")
            .and_then(Value::as_str)
            .and_then(|id| id.parse::<u64>().ok())
        {
            target = Some(id);
            break;
        }
    }
    let Some(id) = target else {
        return false;
    };
    vcx.update(|window, cx| {
        window.simulate_a11y_action(
            ActionRequest {
                action: Action::Click,
                target_tree: TreeId::ROOT,
                target_node: NodeId(id),
                data: None,
            },
            cx,
        );
    });
    vcx.run_until_parked();
    true
}

fn start_case(
    view: &Entity<CatalogueView>,
    vcx: &mut VisualTestContext,
    id: &str,
    kind: &str,
    props: Value,
) -> usize {
    start_case_with_children(view, vcx, id, kind, props, Vec::new())
}

fn start_case_with_children(
    view: &Entity<CatalogueView>,
    vcx: &mut VisualTestContext,
    id: &str,
    kind: &str,
    props: Value,
    children: Vec<Value>,
) -> usize {
    let mut root = json!({"id": "fixture", "type": kind, "props": props});
    if !children.is_empty() {
        root["children"] = Value::Array(children);
    }
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": id, "root": root
    }))
    .unwrap_or_else(|error| panic!("invalid screen for {kind}: {error}"));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen, window, cx)
                .unwrap_or_else(|error| panic!("{kind} failed to load: {error}"));
        });
    });
    vcx.run_until_parked();
    let before = vcx.read_entity(view, |view, _| view.events().len());
    vcx.run_until_parked();
    before
}

fn own_events(
    view: &Entity<CatalogueView>,
    vcx: &mut VisualTestContext,
    before: usize,
    kind: &str,
) -> Vec<Value> {
    vcx.read_entity(view, |view, _| {
        view.events()
            .iter()
            .skip(before.min(view.events().len()))
            .filter(|event| event.component_type == kind)
            .map(|event| {
                json!({
                    "component_type": event.component_type,
                    "event": event.event,
                    "value": event.value
                })
            })
            .collect()
    })
}

fn expect_event(
    view: &Entity<CatalogueView>,
    vcx: &mut VisualTestContext,
    before: usize,
    kind: &str,
    expected: &[&str],
) -> Vec<Value> {
    let events = own_events(view, vcx, before, kind);
    assert!(
        events
            .iter()
            .any(|event| expected.iter().any(|name| event["event"] == *name)),
        "{kind} expected one of {expected:?}, got {events:?}"
    );
    events
}

fn drag_mouse(
    vcx: &mut VisualTestContext,
    start: gpui::Point<gpui::Pixels>,
    end: gpui::Point<gpui::Pixels>,
) {
    vcx.simulate_mouse_move(start, None, Modifiers::none());
    vcx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    for step in 1..=4 {
        let t = step as f32 / 4.0;
        let position = point(
            px(f32::from(start.x) + (f32::from(end.x) - f32::from(start.x)) * t),
            px(f32::from(start.y) + (f32::from(end.y) - f32::from(start.y)) * t),
        );
        vcx.simulate_mouse_move(position, Some(MouseButton::Left), Modifiers::none());
    }
    vcx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();
}

fn click_action_target(vcx: &mut VisualTestContext, label: &str) {
    if a11y_click(vcx, label) {
        return;
    }
    panic!("missing accessible click target {label}");
}

#[gpui::test]
fn catalogue_declared_events_emit_from_interaction(cx: &mut TestAppContext) {
    // This binary contains only this test, so the accessibility opt-in is read
    // before the first frame is built.
    unsafe {
        std::env::set_var("GPUI_A11Y_ACTIVE", "1");
    }
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.run_until_parked();
    let event_file = std::env::temp_dir().join("elysdui-event-audit.txt");
    fs::write(&event_file, b"event audit").expect("create event audit file");
    let mut report: Vec<(String, Vec<Value>)> = Vec::new();

    macro_rules! case {
        ($id:expr, $kind:expr, $props:expr, $expected:expr, $body:block) => {{
            let before = start_case(&view, vcx, $id, $kind, $props);
            $body
            let events = expect_event(&view, vcx, before, $kind, $expected);
            report.push(($kind.to_owned(), events));
        }};
    }

    // Account cards share SubscriptionCard's change action.
    for (id, kind) in [
        ("event-subscription-card", "account/SubscriptionCard"),
        ("event-plan-badge", "account/PlanBadge"),
    ] {
        case!(id, kind, fixture(kind), &["ely:action"], {
            click_action_target(vcx, "Change plan");
        });
    }

    // Status bar items render their declared action buttons.
    case!(
        "event-status-bar-item",
        "shell/StatusBarItem",
        fixture("shell/StatusBarItem"),
        &["ely:action"],
        {
            click_action_target(vcx, "main");
        }
    );

    // Date, period, relative and timezone pickers.
    for (id, kind, props, open, target) in [
        (
            "event-date-picker-basic",
            "basic/date-picker",
            fixture("basic/date-picker"),
            "field-root",
            "calendar-day-2026-10-15",
        ),
        (
            "event-date-picker",
            "forms/DatePicker",
            fixture("forms/DatePicker"),
            "field-root",
            "calendar-day-2026-10-21",
        ),
        (
            "event-month-picker",
            "forms/MonthPicker",
            fixture("forms/MonthPicker"),
            "field-root",
            "period-cell-1",
        ),
        (
            "event-quarter-picker",
            "forms/QuarterPicker",
            fixture("forms/QuarterPicker"),
            "field-root",
            "period-cell-1",
        ),
        (
            "event-week-picker",
            "forms/WeekPicker",
            fixture("forms/WeekPicker"),
            "field-root",
            "calendar-day-2026-10-13",
        ),
        (
            "event-year-picker",
            "forms/YearPicker",
            fixture("forms/YearPicker"),
            "field-root",
            "period-cell-1",
        ),
        (
            "event-relative-date-picker",
            "forms/RelativeDatePicker",
            fixture("forms/RelativeDatePicker"),
            "field-root",
            "option-row-option-1",
        ),
        (
            "event-timezone-select",
            "forms/TimezoneSelect",
            fixture("forms/TimezoneSelect"),
            "field-root",
            "option-row-option-1",
        ),
    ] {
        case!(id, kind, props, &["change"], {
            click_selector(vcx, open);
            click_selector(vcx, target);
        });
    }

    // Select aliases.
    for (id, kind, props) in [
        (
            "event-select-core",
            "select",
            json!({
                "name": "choice", "label": "Choice", "value": "alpha",
                "options": [
                    {"label": "Alpha", "value": "alpha"},
                    {"label": "Beta", "value": "beta"}
                ]
            }),
        ),
        (
            "event-select-basic",
            "basic/select",
            json!({
                "name": "choice", "value": "alpha",
                "options": [
                    {"label": "Alpha", "value": "alpha"},
                    {"label": "Beta", "value": "beta"}
                ]
            }),
        ),
        (
            "event-select-forms",
            "forms/Select",
            fixture("forms/Select"),
        ),
        (
            "event-select-native",
            "forms/NativeSelect",
            fixture("forms/NativeSelect"),
        ),
    ] {
        case!(id, kind, props, &["change"], {
            click_selector(vcx, "field-root");
            click_selector(vcx, "option-row-option-1");
        });
    }

    // Radio group has an enabled unselected second option in this input.
    case!(
        "event-radio-group",
        "basic/radio-group",
        json!({
            "name": "choice", "value": "alpha",
            "options": [
                {"label": "Alpha", "value": "alpha"},
                {"label": "Beta", "value": "beta"}
            ]
        }),
        &["change"],
        {
            click_dynamic(
                vcx,
                format!("radio-choice-{:?}", gpui::ElementId::from(("radio", 1usize))),
            );
        }
    );

    case!(
        "event-tree-select",
        "lists/TreeSelect",
        fixture("lists/TreeSelect"),
        &["change"],
        {
            click_selector(vcx, "field-root");
            click_selector(vcx, "option-row-option-1");
        }
    );

    for (id, kind) in [
        ("event-status-select", "project/StatusSelect"),
        ("event-assignee-picker", "project/AssigneePicker"),
        ("event-due-date-picker", "project/DueDatePicker"),
    ] {
        case!(id, kind, fixture(kind), &["change"], {
            click_selector(vcx, "field-root");
            click_selector(vcx, "option-row-option-1");
        });
    }

    case!(
        "event-device-selector",
        "media/DeviceSelector",
        {
            let mut props = fixture("media/DeviceSelector");
            let first = props["items"].as_array().expect("device items")[0].clone();
            props["items"] = json!([first]);
            props
        },
        &["change"],
        {
            click_selector(vcx, "field-root");
            click_selector(vcx, "option-row-option-1");
        }
    );

    case!(
        "event-label-picker",
        "mail/LabelPicker",
        fixture("mail/LabelPicker"),
        &["change"],
        {
            click_selector(vcx, "label studio");
        }
    );

    // Transfer list options live in a multi-select ListBox.
    for (id, kind) in [
        ("event-transfer-list", "forms/TransferList"),
        ("event-transfer-list-alias", "forms/Transfer List"),
    ] {
        case!(id, kind, fixture(kind), &["change"], {
            click_selector(vcx, "option-row-row-0");
            click_action_target(vcx, "Move to chosen");
        });
    }

    case!(
        "event-cascader",
        "forms/Cascader",
        fixture("forms/Cascader"),
        &["change"],
        {
            click_selector(vcx, "field-root");
            click_selector(vcx, "cascade-row-1-1");
        }
    );

    // Knobs accept keyboard increments once focused.
    for (id, kind) in [("event-knob", "forms/Knob"), ("event-dial", "forms/Dial")] {
        case!(id, kind, fixture(kind), &["change"], {
            vcx.update(|window, cx| {
                window.focus_next(cx);
            });
            vcx.simulate_keystrokes("up");
            vcx.run_until_parked();
        });
    }

    for (id, kind, target) in [
        ("event-rating", "forms/Rating", "rating-star-3"),
        ("event-icon-picker", "forms/IconPicker", "glyph-cell-0"),
        ("event-emoji-picker", "forms/EmojiPicker", "glyph-cell-0"),
    ] {
        case!(id, kind, fixture(kind), &["change"], {
            click_selector(vcx, target);
        });
    }

    for (id, kind) in [
        ("event-pin-input", "forms/PinInput"),
        ("event-otp-input", "forms/OTPInput"),
        ("event-pin-basic", "basic/pin-input"),
    ] {
        case!(
            id,
            kind,
            json!({"name": "code", "label": "Code", "items": [1, 2, 3, 4], "value": "12"}),
            &["change"],
            {
                click_selector(vcx, "pin-cell-0");
                vcx.simulate_keystrokes("3");
                vcx.run_until_parked();
            }
        );
    }

    // File inputs use the platform prompt; answer it through the test platform.
    case!(
        "event-drop-zone",
        "forms/DropZone",
        fixture("forms/DropZone"),
        &["change"],
        {
            click_selector(vcx, "drop-zone-browse");
            assert!(vcx.did_prompt_for_paths(), "drop zone must open the platform prompt");
            let path = event_file.clone();
            vcx.simulate_path_prompt_response(move |_| Some(vec![path.clone()]));
            vcx.run_until_parked();
        }
    );

    case!(
        "event-file-input",
        "forms/FileInput",
        fixture("forms/FileInput"),
        &["change"],
        {
            click_selector(vcx, "field-root");
            assert!(vcx.did_prompt_for_paths(), "file input must open the platform prompt");
            let path = event_file.clone();
            vcx.simulate_path_prompt_response(move |_| Some(vec![path.clone()]));
            vcx.run_until_parked();
        }
    );

    case!(
        "event-playback-speed",
        "media/PlaybackSpeedControl",
        fixture("media/PlaybackSpeedControl"),
        &["change"],
        {
            click_action_target(vcx, "1×");
            click_dynamic(vcx, "menu-row-1.25×".to_owned());
        }
    );

    case!(
        "event-image-annotator",
        "media/ImageAnnotator",
        fixture("media/ImageAnnotator"),
        &["change"],
        {
            let area = vcx
                .debug_bounds("image-annotator")
                .expect("annotator surface");
            let center = area.center();
            drag_mouse(
                vcx,
                point(center.x - px(60.), center.y - px(40.)),
                point(center.x + px(30.), center.y + px(30.)),
            );
        }
    );

    case!(
        "event-image-cropper",
        "media/ImageCropper",
        fixture("media/ImageCropper"),
        &["change"],
        {
            let area = vcx
                .debug_bounds("image-cropper")
                .expect("cropper surface");
            let center = area.center();
            drag_mouse(
                vcx,
                point(center.x, center.y),
                point(center.x + px(30.), center.y + px(20.)),
            );
        }
    );

    case!(
        "event-list-item",
        "lists/ListItem",
        fixture("lists/ListItem"),
        &["change"],
        {
            click_selector(vcx, "list-item-Grace Hopper");
        }
    );

    case!(
        "event-nav-item",
        "navigation/NavItem",
        fixture("navigation/NavItem"),
        &["change"],
        {
            click_selector(vcx, "nav-item");
        }
    );

    case!(
        "event-split-button",
        "menus/SplitButton",
        fixture("menus/SplitButton"),
        &["ely:action"],
        {
            click_action_target(vcx, "Share");
        }
    );

    case!(
        "event-indicator-selector",
        "finance/IndicatorSelector",
        fixture("finance/IndicatorSelector"),
        &["change"],
        {
            click_action_target(vcx, "Indicators · 2");
            click_dynamic(vcx, "menu-row-Moving average 20".to_owned());
        }
    );

    // The chart aliases share the range toolbar rendered from caller ranges.
    for kind in [
        "finance/ChartTypeSwitcher",
        "finance/IntervalSelector",
        "finance/TimeRangeSelector",
    ] {
        let mut props = fixture(kind);
        props["ranges"] = json!([
            {"label": "1 day", "value": "1d"},
            {"label": "5 days", "value": "5d"}
        ]);
        case!(
            "event-finance-range",
            kind,
            props,
            &["ely:action"],
            {
                click_dynamic(vcx, "segment 5d".to_owned());
            }
        );
    }

    for (id, kind) in [
        ("event-filter-builder", "tables/FilterBuilder"),
        ("event-sort-builder", "tables/SortBuilder"),
    ] {
        case!(id, kind, fixture(kind), &["change", "ely:change"], {
            click_selector(vcx, "table-status-filter");
            click_selector(vcx, "option-row-option-1");
        });
    }

    // Core form submission carries the form contract event.
    {
        let before = start_case_with_children(
            &view,
            vcx,
            "event-form",
            "form",
            json!({}),
            vec![
                json!({"id": "email", "type": "input", "props": {"name": "email", "label": "Email", "value": "a@example.test"}}),
                json!({"id": "send", "type": "button", "props": {"type": "submit", "label": "Send"}}),
            ],
        );
        vcx.update(|_, cx| {
            view.update(cx, |view, cx| view.submit("fixture", cx));
        });
        vcx.run_until_parked();
        let events = expect_event(&view, vcx, before, "form", &["submit"]);
        report.push(("form".to_owned(), events));
    }

    if let Some(path) = std::env::var_os("SDUI_EVENT_AUDIT_REPORT") {
        let path = Path::new(&path);
        let mut text = String::new();
        for (contract, events) in &report {
            text.push_str(
                &serde_json::to_string(&json!({"contract": contract, "events": events}))
                    .expect("encode event report"),
            );
            text.push('\n');
        }
        fs::write(path, text).expect("write event audit report");
    }
    let _ = fs::remove_file(&event_file);
}
