use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Modifiers, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, point, px,
};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "welcome-page-behavior",
        "root": {"id": "root", "type": "layout/Stack", "children": [{
            "id": "welcome", "type": "editor/WelcomePage",
            "props": {
                "welcomeTitle": "Caller workspace",
                "welcomeSubtitle": "Caller-owned content.",
                "showAtStart": false,
                "projects": [
                    {"name": "First", "path": "/caller/first"},
                    {"name": "Last", "url": "https://example.test/last"}
                ],
                "tasks": [
                    {"id": "first", "label": "First task", "command": "first", "status": "Idle"},
                    {"id": "second", "label": "Second task", "command": "second", "status": "Running"},
                    {"id": "last-raw", "label": "Last task", "command": "last", "status": "Passed"}
                ],
                "help": [
                    {"label": "Caller docs", "url": "https://example.test/docs"},
                    {"label": "Caller keys", "url": "https://example.test/keys"}
                ]
            }
        }]}
    }))
    .expect("valid WelcomePage screen")
}

#[gpui::test]
fn welcome_page_keeps_all_tasks_and_emits_raw_contract_values(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(gpui::size(gpui::px(390.), gpui::px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
    });
    vcx.run_until_parked();

    let body = vcx
        .debug_bounds("welcome-page-body")
        .expect("WelcomePage has a scroll viewport");
    vcx.simulate_event(ScrollEvent {
        position: body.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-700.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
        source: Default::default(),
    });
    vcx.run_until_parked();
    let task = vcx
        .debug_bounds("welcome-page-task-2")
        .expect("the third caller task must render");
    vcx.simulate_click(task.center(), Modifiers::none());
    vcx.run_until_parked();

    let body = vcx
        .debug_bounds("welcome-page-body")
        .expect("WelcomePage scroll viewport persists");
    vcx.simulate_event(ScrollEvent {
        position: body.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-700.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
        source: Default::default(),
    });
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("welcome-page-help-1").is_some(),
        "the final caller help link is reachable by wheel scroll"
    );

    let body = vcx
        .debug_bounds("welcome-page-body")
        .expect("WelcomePage scroll viewport persists");
    vcx.simulate_event(ScrollEvent {
        position: body.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(2000.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
        source: Default::default(),
    });
    vcx.run_until_parked();
    let action = vcx
        .debug_bounds("welcome-page-action-2")
        .expect("clone repository action must render");
    let project = vcx
        .debug_bounds("welcome-page-project-1")
        .expect("last caller project must render");

    vcx.simulate_click(action.center(), Modifiers::none());
    vcx.simulate_click(project.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| {
            event.node_id == "welcome"
                && event.event == "ely:action"
                && event.value == json!({"action": "run-task", "value": "last-raw"})
        }));
        assert!(view.events().iter().any(|event| {
            event.node_id == "welcome"
                && event.event == "ely:action"
                && event.value == json!({"action": "clone-repository"})
        }));
        assert!(view.events().iter().any(|event| {
            event.node_id == "welcome"
                && event.event == "ely:action"
                && event.value
                    == json!({"action": "open-project", "value": "https://example.test/last"})
        }));
    });
}

#[gpui::test]
fn maximum_phone_text_keeps_welcome_content_wide_enough_to_read(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.simulate_resize(gpui::size(px(390.), px(844.)));
    let screen: Screen = serde_json::from_value(json!({
        "version": "1", "id": "large-welcome",
        "root": {"id": "welcome", "type": "editor/WelcomePage", "props": {
            "welcomeTitle": "Ely Editor", "welcomeSubtitle": "Quiet tools for careful code."
        }}
    })).unwrap();
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap()));
    vcx.run_until_parked();
    let title = vcx.debug_bounds("welcome-page-title").expect("visible welcome title");
    assert!(title.size.width >= px(300.), "large text retains a readable column: {title:?}");
    assert!(title.size.height < px(300.), "title does not fragment into character columns: {title:?}");
    assert!(title.left() >= px(0.) && title.right() <= px(390.));
}
