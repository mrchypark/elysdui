use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, Modifiers, ParentElement, Render,
    ScrollDelta, ScrollEvent, ScrollSource, StatefulInteractiveElement, Styled, TestAppContext,
    TouchPhase, VisualTestContext, Window, point, px, size,
};
use serde_json::json;

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "settings-behavior",
        "root": {
            "id": "settings", "type": "editor/SettingsEditor",
            "props": {
                "action": "operate",
                "disabled": disabled,
                "settings": [{
                    "key": "tabSize", "label": "Tab size", "type": "number",
                    "value": "2", "min": "1", "max": "8"
                }],
                "groups": [{
                    "label": "Files", "settings": [{
                        "key": "fontSize", "label": "Font size", "type": "number",
                        "value": 14, "min": 8, "max": 32
                    }, {
                        "key": "language", "label": "Language", "type": "text",
                        "value": "go", "required": true
                    }, {
                        "key": "autosave", "label": "Autosave", "type": "checkbox",
                        "value": false
                    }]
                }, {
                    "label": "Editor", "settings": [{
                        "key": "format", "label": "Format", "value": "go",
                        "choices": ["go", "rust"]
                    }, {
                        "key": "accent", "label": "Éclair", "value": "light"
                    }]
                }]
            }
        }
    }))
    .expect("valid settings screen")
}

fn geometry_screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "settings-geometry",
        "root": { "id": "root", "type": "layout/Stack", "children": [{
            "id": "settings", "type": "editor/SettingsEditor", "props": {
                "disabled": disabled,
                "settings": [{ "key": "language", "label": "Language", "value": "go" }]
            }
        }, {
            "id": "basic", "type": "forms/Input", "props": {
                "label": "Basic", "value": "sdk", "disabled": disabled
            }
        }]}
    }))
    .expect("valid settings geometry fixture")
}

#[gpui::test]
fn settings_editor_searches_unicode_in_a_different_group(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (_, vcx) = load(cx, false, 390., px(16.));
    let search = vcx
        .debug_bounds("settings-editor-search")
        .expect("settings search");
    vcx.simulate_click(search.center(), Modifiers::none());
    vcx.simulate_input("éclair");
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("editor-settings-title-1-0").is_some());
}

#[gpui::test]
fn settings_internal_text_input_reports_focused_geometry(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let layouts = std::rc::Rc::new(std::cell::RefCell::new(std::collections::BTreeMap::new()));
    let observed = layouts.clone();
    let view = cx.update(|cx| {
        cx.new(|_| {
            CatalogueView::new().on_layout(move |id, bounds| {
                observed.borrow_mut().insert(id.to_owned(), bounds);
                false
            })
        })
    });
    let (_, vcx) = cx.add_window_view({
        let view = view.clone();
        move |_, _| SettingsHost(view)
    });
    vcx.simulate_resize(size(px(390.), px(820.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(geometry_screen(false), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();

    let native = vcx
        .debug_bounds("editor-settings-text-0-0")
        .expect("native Settings text control");
    vcx.simulate_click(native.center(), Modifiers::none());
    vcx.run_until_parked();
    let settings_bounds = vcx
        .update(|window, cx| ely_gpui_component::forms::focused_text_input_bounds(window, cx))
        .expect("native Settings input reports its focused outer bounds");
    assert!(native.contains(&settings_bounds.center()));

    let basic = layouts.borrow()["basic"];
    vcx.simulate_click(basic.center(), Modifiers::none());
    vcx.run_until_parked();
    let basic_bounds = vcx
        .update(|window, cx| ely_gpui_component::forms::focused_text_input_bounds(window, cx))
        .expect("basic SDK input reports focused bounds after transfer");
    assert_ne!(settings_bounds, basic_bounds);

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(geometry_screen(true), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    assert!(
        vcx.update(|window, cx| ely_gpui_component::forms::focused_text_input_bounds(window, cx))
            .is_none()
    );
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    disabled: bool,
    width: f32,
    rem: gpui::Pixels,
) -> (gpui::Entity<CatalogueView>, &'a mut VisualTestContext) {
    let view = cx.update(|cx| cx.new(|_| CatalogueView::new()));
    let (_, vcx) = cx.add_window_view({
        let view = view.clone();
        move |window, _| {
            window.set_rem_size(rem);
            SettingsHost(view)
        }
    });
    vcx.simulate_resize(size(px(width), px(820.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

// Match the native host's scroll viewport so large text remains reachable.
struct SettingsHost(Entity<CatalogueView>);
impl Render for SettingsHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
            .id("settings-test-scroll")
            .debug_selector(|| "settings-test-scroll".into())
            .size_full()
            .overflow_y_scroll()
            .child(self.0.clone())
    }
}

fn reveal(vcx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    for _ in 0..24 {
        let viewport = vcx
            .debug_bounds("settings-test-scroll")
            .expect("scroll viewport");
        let bounds = vcx.debug_bounds(selector).expect("declared control");
        if viewport.contains(&bounds.center()) {
            return bounds;
        }
        let delta = if bounds.center().y < viewport.top() {
            240.
        } else {
            -240.
        };
        vcx.simulate_event(ScrollEvent {
            source: ScrollSource::Pointer,
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
        });
        for _ in 0..4 {
            vcx.run_until_parked();
            vcx.update(|window, _| window.refresh());
        }
        vcx.run_until_parked();
    }
    panic!("control {selector} must be reachable in the scroll viewport");
}

#[gpui::test]
fn settings_editor_edits_filters_sections_and_submits_named_strings(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, false, 390., px(16. * 53. / 17.));
    let language = reveal(vcx, "editor-settings-text-0-1");
    vcx.simulate_click(language.center(), Modifiers::none());
    vcx.simulate_input("x");
    vcx.run_until_parked();
    eprintln!(
        "language bounds={language:?} events={:?}",
        vcx.read_entity(&view, |view, _| view.events().to_vec())
    );
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "change" && event.value == json!({ "name": "language", "value": "gox" })
        }));
    });

    let autosave = reveal(vcx, "editor-settings-control-0-2");
    vcx.simulate_click(autosave.center(), Modifiers::none());
    vcx.run_until_parked();

    let editor_section = reveal(vcx, "editor-settings-section-1");
    vcx.simulate_click(editor_section.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "change"
                && event.value == json!({ "name": "settingsSection", "value": "1" })
        }));
    });

    let search = reveal(vcx, "settings-editor-search");
    vcx.simulate_click(search.center(), Modifiers::none());
    vcx.simulate_input("format");
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("editor-settings-title-1-0").is_some());

    let save = reveal(vcx, "settings-editor-save");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "ely:action"
                && event.value == json!({
                    "action": "operate",
                    "formData": { "fontSize": "14", "language": "gox", "autosave": "on", "format": "go", "accent": "light" }
                })
        }));
    });
}

#[gpui::test]
fn settings_editor_blocks_required_save_then_clears_the_alert_after_an_edit(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(820.)));
    vcx.update(|window, cx| {
        let screen: Screen = serde_json::from_value(json!({
            "version": "1", "id": "invalid-settings",
            "root": { "id": "settings", "type": "editor/SettingsEditor", "props": {
                "action": "operate",
                "settings": [{ "key": "language", "label": "Language", "value": "", "required": true }]
            }}
        })).expect("valid invalid-settings fixture");
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let save = vcx.debug_bounds("settings-editor-save").expect("save");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("settings-editor-validation").is_some());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    let language = vcx
        .debug_bounds("editor-settings-text-0-0")
        .expect("required language field");
    vcx.simulate_click(language.center(), Modifiers::none());
    vcx.simulate_input("go");
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("settings-editor-validation").is_none());
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "ely:action"
                && event.value == json!({ "action": "operate", "formData": { "language": "go" } })
        }));
    });
}

#[gpui::test]
fn settings_editor_blocks_out_of_range_save(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(820.)));
    vcx.update(|window, cx| {
        let screen: Screen = serde_json::from_value(json!({
            "version": "1", "id": "range-settings",
            "root": { "id": "settings", "type": "editor/SettingsEditor", "props": {
                "settings": [{ "key": "tabSize", "label": "Tab size", "type": "number", "value": "9", "min": "1", "max": "8" }]
            }}
        }))
        .expect("valid range-settings fixture");
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let save = vcx.debug_bounds("settings-editor-save").expect("save");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("settings-editor-validation").is_some());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn settings_editor_validates_flat_settings_unused_by_groups(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(820.)));
    vcx.update(|window, cx| {
        let screen: Screen = serde_json::from_value(json!({
            "version": "1", "id": "flat-validation",
            "root": { "id": "settings", "type": "editor/SettingsEditor", "props": {
                "settings": [{ "key": "tabSize", "label": "Tab size", "type": "number", "value": "9", "min": "1", "max": "8" }],
                "groups": [{ "label": "Editor", "settings": [{ "key": "language", "label": "Language", "value": "go" }] }]
            }}
        }))
        .expect("valid grouped flat-validation fixture");
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    let save = vcx.debug_bounds("settings-editor-save").expect("save");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("settings-editor-validation").is_some());
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn settings_editor_keeps_controls_bounded_and_disabled_at_phone_and_tablet_sizes(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for width in [390., 820.] {
        for rem in [px(16.), px(16. * 53. / 17.)] {
            let (view, vcx) = load(cx, true, width, rem);
            for selector in [
                "settings-editor-search",
                "editor-settings-text-0-1",
                "settings-editor-save",
            ] {
                let bounds = reveal(vcx, selector);
                assert!(bounds.left() >= px(0.) && bounds.right() <= px(width));
                vcx.simulate_click(bounds.center(), Modifiers::none());
            }
            vcx.run_until_parked();
            vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
        }
    }
}
