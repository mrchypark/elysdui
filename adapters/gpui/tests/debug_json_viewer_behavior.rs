use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext};
use serde_json::json;

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "debug-json-viewer",
        "root": { "id": "root", "type": "basic/stack", "children": [
            { "id": "disassembly", "type": "debug/Disassembly", "props": {
                "disabled": disabled,
                "instructions": [{
                    "address": "0x1000", "bytes": "55", "opcode": "push",
                    "source": "fn caller()"
                }]
            }},
            { "id": "hex", "type": "debug/HexViewer", "props": {
                "disabled": disabled,
                "hexRows": [{ "address": "0000000000001000", "cells": [
                    { "hex": "41", "index": 0, "reading": "65", "selected": true },
                    { "hex": "42", "index": 1, "reading": "66", "selected": false }
                ], "text": "AB" }]
            }},
            { "id": "json", "type": "devtools/JsonViewer", "props": {
                "disabled": disabled,
                "json": "{\"_id\":\"project-7\",\"active\":true}",
                "fields": [
                    { "name": "_id", "type": "string", "value": "project-7" },
                    { "name": "active", "type": "boolean", "value": "true" }
                ]
            }}
        ]}
    }))
    .unwrap()
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    disabled: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn debug_hex_disassembly_and_json_viewer_render_caller_content_and_actions(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, false);
    for selector in [
        "debug-disassembly-row-0",
        "debug-disassembly-breakpoint-0",
        "hex-byte-hex-0",
        "devtools-json-viewer",
        "devtools-json-field-0",
        "devtools-json-field-1",
    ] {
        assert!(vcx.debug_bounds(selector).is_some(), "rendered {selector}");
    }

    let breakpoint = vcx.debug_bounds("debug-disassembly-breakpoint-0").unwrap();
    vcx.simulate_click(breakpoint.center(), Modifiers::none());
    vcx.run_until_parked();
    let byte = vcx.debug_bounds("hex-byte-hex-0").unwrap();
    vcx.simulate_click(byte.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.event == "ely:action"
                && event.value == json!({ "action": "toggle-breakpoint", "value": "0x1000" })
        }));
        assert!(
            view.events()
                .iter()
                .any(|event| event.event == "change" && event.value == json!(0))
        );
    });
}

#[gpui::test]
fn disabled_debug_hex_and_disassembly_actions_are_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, true);
    for selector in ["debug-disassembly-breakpoint-0", "hex-byte-hex-0"] {
        let bounds = vcx
            .debug_bounds(selector)
            .expect("visible disabled control");
        vcx.simulate_click(bounds.center(), Modifiers::none());
        vcx.run_until_parked();
    }
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
