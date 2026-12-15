use std::time::Duration;

use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, KeyUpEvent, Keystroke, Modifiers, TestAppContext, px, size};
use serde_json::json;

const ALIASES: &[&str] = &[
    "settings/AccentColorPicker",
    "settings/AdvancedSettings",
    "settings/DensitySelector",
    "settings/DeveloperMode Toggle",
    "settings/FontSizeControl",
    "settings/KeyboardShortcutsList",
    "settings/NotificationSettings",
    "settings/PrivacySettings",
    "settings/ProxySettings",
    "settings/ResetToDefault",
    "settings/SettingsLayout",
    "settings/SettingsRow",
    "settings/SettingsSearch",
    "settings/SettingsSection",
    "settings/StartupSettings",
    "settings/StorageSettings",
    "settings/ThemeSelector",
];

fn screen(kind: &str) -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"settings-appearance", "root": {
            "id":"appearance", "type":kind, "props": {"items":[{
                "label":"Appearance", "fields":[
                    {"name":"theme", "label":"Theme", "type":"segments", "value":"system", "options":[
                        {"label":"Light","value":"light"}, {"label":"Dark","value":"dark"}, {"label":"System","value":"system"}
                    ]},
                    {"name":"accent", "label":"Accent color", "text":"Use this color for highlights and controls.", "type":"swatches", "value":"#79a7e2", "options":[
                        {"label":"Blue","value":"#79a7e2"}, {"label":"Teal","value":"#4eb9ad"}, {"label":"Green","value":"#5dbd7a"}, {"label":"Orange","value":"#e69a4a"}, {"label":"Purple","value":"#a177d4"}
                    ]},
                    {"name":"size", "label":"Font size", "type":"range", "value":14, "default":14, "min":11, "max":20, "keywords":["text","zoom"]},
                    {"name":"font", "label":"Font", "type":"select", "value":"Inter", "options":[
                        {"label":"Inter","value":"Inter"}, {"label":"Serif","value":"serif"}
                    ]}
                ]
            }]}
        }
    }))
    .expect("settings appearance screen")
}

fn field_screen() -> Screen {
    let mut screen = screen("settings/SettingsLayout");
    screen.root.props.insert(
        "items".into(),
        json!([
            {"label":"Appearance","fields":[
                {"name":"size","label":"Font size","type":"range","value":14,"default":14,"min":11,"max":20}
            ]},
            {"label":"Keyboard","fields":[
                {"name":"shortcuts","label":"Keyboard shortcuts","type":"shortcuts","options":[
                    {"group":"General","label":"Command palette","value":"⌘⇧P"},
                    {"group":"Editing","label":"Undo","value":"⌘Z"}
                ]}
            ]},
            {"label":"Network","fields":[
                {"name":"proxy","label":"Proxy","type":"proxy","value":"system"}
            ]},
            {"label":"Notifications","fields":[
                {"name":"notifications","label":"Notifications","type":"matrix","columns":["App","Email"],"options":[
                    {"label":"Mentions","cells":[{"name":"mentions_app","checked":true},{"name":"mentions_email"}]}
                ]}
            ]},
            {"label":"Storage","fields":[
                {"name":"cache","label":"Cache","type":"storage","value":"312 MiB","clearable":true},
                {"name":"settings_files","label":"Import and export","type":"actions","options":[
                    {"label":"Export settings","action":"export-settings"}
                ]},
                {"name":"defaults","label":"Defaults","type":"defaults"}
            ]}
        ]),
    );
    screen
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    width: f32,
    rem: f32,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let (view, vcx) = cx.add_window_view(move |window, _| {
        window.set_rem_size(px(rem));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(width), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(kind), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn activate(cx: &mut gpui::VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    let os = cx.update(|_, cx| cx.platform_info().os);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse_with_os(key, os).expect("key"),
    });
}

#[gpui::test]
fn settings_aliases_render_the_populated_layout(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in ALIASES {
        let (_, vcx) = load(cx, kind, 390., 16.);
        let selector = if *kind == "settings/AccentColorPicker" {
            "accent-color-picker"
        } else {
            "segment system"
        };
        assert!(
            vcx.debug_bounds(selector).is_some(),
            "{kind} must render its caller control; theme={:?}, segment-system={:?}, accent={:?}",
            vcx.debug_bounds("settings-row-Theme"),
            vcx.debug_bounds("segment system"),
            vcx.debug_bounds("accent-color-picker"),
        );
    }
}

#[gpui::test]
fn appearance_controls_stay_contained_and_emit_changes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for width in [390., 820.] {
        let (view, vcx) = load(cx, "settings/ThemeSelector", width, 16. * 53. / 17.);
        for selector in ["segment dark", "accent-color-picker", "slider-track", "field-root"] {
            let bounds = vcx
                .debug_bounds(selector)
                .expect("declared appearance control");
            assert!(
                bounds.left() >= px(0.) && bounds.right() <= px(width),
                "{selector} escapes a {width}px phone/pad viewport: {bounds:?}"
            );
        }
        let description = vcx
            .debug_bounds("settings-row-description")
            .expect("appearance description");
        let accent = vcx
            .debug_bounds("accent-color-picker")
            .expect("accent control");
        assert!(
            accent.top() >= description.bottom(),
            "the accent control must stack below its description: {description:?}, {accent:?}"
        );
        let dark = vcx.debug_bounds("segment dark").expect("Dark option");
        vcx.simulate_click(dark.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert!(
                view.events().iter().any(|event| {
                    event.node_id == "appearance"
                        && event.event == "change-setting"
                        && event.value == json!({"key":"theme","value":"dark"})
                }),
                "theme selection must emit Go's declared setting payload"
            );
        });
    }
}

#[gpui::test]
fn settings_search_selects_a_caller_setting(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, "settings/SettingsSearch", 390., 16.);
    let input = vcx.debug_bounds("input-root").expect("settings search");
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_input("zoom");
    vcx.run_until_parked();
    let result = vcx
        .debug_bounds("list-item-Font size")
        .expect("matching settings result");
    vcx.simulate_click(result.center(), Modifiers::none());
    activate(vcx, "enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().iter().any(|event| {
                event.node_id == "appearance"
                    && event.event == "select-setting"
                    && event.value == json!({"key":"size"})
            }),
            "search activation must emit Go's select-setting payload"
        );
    });
}

#[gpui::test]
fn disabled_settings_do_not_emit_changes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let mut disabled = screen("settings/SettingsLayout");
    disabled.root.props.insert("disabled".into(), json!(true));
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(disabled, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let slider = vcx.debug_bounds("slider-track").expect("disabled range");
    vcx.simulate_click(slider.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty(), "disabled settings must be inert");
    });
}

#[gpui::test]
fn settings_matrix_and_defaults_emit_caller_changes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen = field_screen();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();

    let slider = vcx.debug_bounds("slider-track").expect("caller font-size range");
    vcx.simulate_click(
        gpui::point(slider.right() - px(2.), slider.center().y),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    let storage = vcx
        .debug_bounds("list-item-Storage")
        .expect("caller storage section");
    vcx.simulate_click(storage.center(), Modifiers::none());
    vcx.run_until_parked();
    let reset = vcx
        .debug_bounds("settings-reset-defaults")
        .expect("changed caller range enables defaults reset");
    vcx.simulate_click(reset.center(), Modifiers::none());
    vcx.run_until_parked();

    let notifications = vcx
        .debug_bounds("list-item-Notifications")
        .expect("caller notifications section");
    vcx.simulate_click(notifications.center(), Modifiers::none());
    vcx.run_until_parked();
    let matrix_cell = match vcx.debug_bounds("settings-matrix-cell-mentions_app") {
        Some(bounds) => bounds,
        None => panic!(
            "caller matrix App checkbox: selected={:?}, matrix={:?}, tree={}",
            vcx.debug_bounds("item-selected-Notifications"),
            vcx.debug_bounds("settings-matrix"),
            vcx.update(|window, _| window.debug_a11y_tree_json().unwrap_or_default()),
        ),
    };
    vcx.simulate_click(matrix_cell.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().iter().any(|event| {
                event.node_id == "appearance"
                    && event.event == "change-setting"
                    && event.value["key"] == "size"
                    && event.value["value"].as_f64() == Some(14.)
            }),
            "defaults reset must restore the caller default through change-setting"
        );
        assert!(
            view.events().iter().any(|event| {
                event.node_id == "appearance"
                    && event.event == "change-setting"
                    && event.value == json!({"key":"mentions_app","value":"on","checked":false})
            }),
            "matrix interaction must emit the caller cell key and new checked state"
        );
    });
}

#[gpui::test]
fn proxy_mode_changes_locally_before_apply(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let screen = field_screen();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();

    let network = vcx
        .debug_bounds("list-item-Network")
        .expect("caller network section");
    vcx.simulate_click(network.center(), Modifiers::none());
    vcx.run_until_parked();
    let before = vcx.debug_bounds("segment-thumb").expect("system proxy selection");
    let system = vcx.debug_bounds("segment system").expect("system proxy choice");
    assert_eq!(before, system, "system proxy selection must be shown before edits");
    let off = vcx.debug_bounds("segment off").expect("no-proxy choice");
    vcx.read_entity(&view, |view, _| {
        assert!(
            !view.events().iter().any(|event| {
                event.event == "ely:action"
                    && event.value.get("action") == Some(&json!("apply-proxy"))
            }),
            "proxy initialization must not apply settings"
        );
    });
    vcx.simulate_click(off.center(), Modifiers::none());
    vcx.executor().advance_clock(Duration::from_millis(2));
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    let after = vcx.debug_bounds("segment-thumb").expect("updated proxy selection");
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap_or_default());
    assert!(
        after == off,
        "proxy mode selection must update locally before Apply: system={before:?}, off={off:?}, thumb={after:?}, tree={tree}"
    );
    vcx.read_entity(&view, |view, _| {
        assert!(
            !view.events().iter().any(|event| {
                event.event == "ely:action"
                    && event.value.get("action") == Some(&json!("apply-proxy"))
            }),
            "proxy mode changes must wait for the explicit Apply action"
        );
    });
}

#[gpui::test]
fn declared_settings_fields_render_and_actions_stay_host_only(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen = field_screen();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    for (tab, expected) in [
        ("list-item-Keyboard", "input-root"),
        ("list-item-Network", "segment system"),
        ("list-item-Notifications", "settings-matrix"),
        ("list-item-Storage", "settings-action-export-settings"),
    ] {
        let tab_name = tab;
        let tab = vcx.debug_bounds(tab_name).expect("settings section tab");
        vcx.simulate_click(tab.center(), Modifiers::none());
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds(expected).is_some(),
            "{expected} must render after {tab_name}: selected={:?}, proxy={:?}, matrix={:?}",
            vcx.debug_bounds(match tab_name {
                "list-item-Keyboard" => "item-selected-Keyboard",
                "list-item-Network" => "item-selected-Network",
                "list-item-Notifications" => "item-selected-Notifications",
                "list-item-Storage" => "item-selected-Storage",
                _ => unreachable!(),
            }),
            vcx.debug_bounds("settings-row-Proxy"),
            vcx.debug_bounds("settings-matrix"),
        );
    }
    let export = vcx
        .debug_bounds("settings-action-export-settings")
        .expect("declared export action");
    vcx.simulate_click(export.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().iter().any(|event| {
                event.node_id == "appearance"
                    && event.event == "ely:action"
                    && event.value == json!({"action":"export-settings","value":""})
            }),
            "actions must emit a host request without performing local I/O"
        );
    });
}
