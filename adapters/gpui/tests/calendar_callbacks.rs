use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, MouseButton, TestAppContext, point, px, size};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "calendar-callbacks",
        "root": {
            "id": "calendar", "type": "calendar/CalendarDayView",
            "props": {
                "date": "2026-10-13", "overlayTimezone": "Asia/Seoul",
                "timeGrid": [{"time": "09:00", "cells": [{"events": [
                    {"label": "Review", "value": "review"}
                ]}]}]
            }
        }
    }))
    .expect("valid CalendarDayView fixture")
}

#[gpui::test]
fn calendar_day_emits_create_and_resize_actions_with_an_overlay(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();

    let grid = vcx
        .debug_bounds("column 2026-10-13")
        .expect("calendar time grid");
    let start = point(grid.center().x, grid.top() + px(48. * 11.));
    let end = point(start.x, start.y + px(48.));
    vcx.simulate_mouse_move(start, None, Modifiers::none());
    vcx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    for step in 1..=4 {
        vcx.simulate_mouse_move(
            point(start.x, start.y + (end.y - start.y) * (step as f32 / 4.)),
            Some(MouseButton::Left),
            Modifiers::none(),
        );
    }
    vcx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        let event = view
            .events()
            .iter()
            .find(|event| event.value["action"] == "create")
            .expect("create action");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["start"], "2026-10-13T11:00:00Z");
        assert_eq!(event.value["end"], "2026-10-13T12:00:00Z");
    });

    let handle = vcx
        .debug_bounds("end review 2026-10-13")
        .expect("resize handle is enabled");
    let resized = point(handle.center().x, handle.center().y + px(24.));
    vcx.simulate_mouse_move(handle.center(), None, Modifiers::none());
    vcx.simulate_mouse_down(handle.center(), MouseButton::Left, Modifiers::none());
    for step in 1..=4 {
        vcx.simulate_mouse_move(
            point(
                handle.center().x,
                handle.center().y + (resized.y - handle.center().y) * (step as f32 / 4.),
            ),
            Some(MouseButton::Left),
            Modifiers::none(),
        );
    }
    vcx.simulate_mouse_up(resized, MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        let event = view
            .events()
            .iter()
            .rfind(|event| event.value["action"] == "resize")
            .expect("resize action");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["key"], "review");
        assert_eq!(event.value["end"], "2026-10-13T10:30:00Z");
    });
}
