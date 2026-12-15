use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, KeyUpEvent, Keystroke, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "project-disabled-leaves",
        "root": {"id": "root", "type": "basic/stack", "props": {}, "children": [
            {"id": "labels", "type": "project/LabelManager", "props": {"disabled": disabled, "items": [{"value": "urgent", "label": "Urgent", "hue": 0}]}},
            {"id": "subtasks", "type": "project/SubtaskList", "props": {"disabled": disabled, "items": [{"value": "sub-a", "label": "Write regression", "done": false}]}},
            {"id": "detail", "type": "project/TaskDetailPanel", "props": {"disabled": disabled, "title": "Review disabled state", "status": "todo", "priority": "none", "items": [{"label": "Check AX", "done": false}]}},
            {"id": "tracker", "type": "project/TimeTracker", "props": {"disabled": disabled, "entries": [{"label": "Research", "seconds": 60}]}}
        ]}
    }))
    .expect("valid project disabled fixture")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, disabled: bool) {
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen(disabled), window, cx).unwrap()));
    vcx.run_until_parked();
}

fn named_control_nodes(vcx: &mut gpui::VisualTestContext) -> Vec<(String, bool, Vec<String>)> {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
        .expect("valid accessibility JSON");
    tree["nodes"].as_object().unwrap().values().filter_map(|node| {
        let aria = &node["aria"];
        let label = aria["label"].as_str()?.to_owned();
        let disabled = aria["disabled"].as_bool()?;
        let actions = aria["on_action"].as_array().into_iter().flatten()
            .filter_map(Value::as_str).map(str::to_owned).collect();
        Some((label, disabled, actions))
    }).collect()
}

fn detail_screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "task-detail-compact",
        "root": {"id": "detail", "type": "project/TaskDetailPanel", "props": {
            "title": "Write the client brief", "status": "in-progress", "priority": "urgent",
            "assignee": "ana", "assigneeValue": "ana", "assignees": [{"value": "ana", "label": "Ana Lima"}],
            "due": "2026-10-12", "labels": [{"label": "Client", "hue": 1}],
            "items": [{"label": "Draft the scope", "done": false}], "notes": "A concise brief for review."
        }}
    }))
    .expect("valid TaskDetailPanel compact fixture")
}

fn tracker_screen(disabled: bool, running: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "tracker-behavior",
        "root": {"id": "tracker", "type": "project/TimeTracker", "props": {
            "disabled": disabled, "task": if running { "Review release" } else { "" },
            "entries": [{"label": "Research", "seconds": 60}]
        }}
    }))
    .expect("valid TimeTracker fixture")
}

fn labels_screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "labels-behavior",
        "root": {"id": "labels", "type": "project/LabelManager", "props": {
            "disabled": disabled, "items": [{"value": "urgent", "label": "Urgent", "hue": 0}]
        }}
    }))
    .expect("valid LabelManager fixture")
}

#[gpui::test]
fn task_detail_panel_stacks_property_controls_inside_touch_viewports(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem) in [(320., 16.), (390., 16.), (402., 16.), (820., 16.),
        (320., 16. * 53. / 17.), (390., 16. * 53. / 17.),
        (402., 16. * 53. / 17.), (820., 16. * 53. / 17.)] {
        let (view, vcx) = cx.add_window_view(move |window, _| {
            window.set_rem_size(px(rem));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(844.)));
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(detail_screen(), window, cx).unwrap()));
        vcx.run_until_parked();

        for (name, row_selector, control_selector) in [
            ("Status", "task-panel-property-Status", "task-panel-control-Status"),
            ("Priority", "task-panel-property-Priority", "task-panel-control-Priority"),
            ("Assignee", "task-panel-property-Assignee", "task-panel-control-Assignee"),
            ("Due", "task-panel-property-Due", "task-panel-control-Due"),
            ("Labels", "task-panel-property-Labels", "task-panel-control-Labels"),
        ] {
            let row = vcx.debug_bounds(row_selector).expect("property row");
            let control = vcx.debug_bounds(control_selector).expect("property control lane");
            assert!(
                row.left() >= px(0.) && row.right() <= px(width)
                    && control.left() >= row.left() && control.right() <= row.right(),
                "{name} must remain within its property row and the {width}px viewport at rem {rem}: row={row:?}, control={control:?}"
            );
            assert!(
                control.top() >= row.top() && control.bottom() <= row.bottom(),
                "{name} control must stay in its stacked property row at rem {rem}: row={row:?}, control={control:?}"
            );
        }
    }
}

#[gpui::test]
fn project_root_disabled_blocks_subtask_and_marks_exposed_leaves_then_reenables(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(844.)));

    load(&view, vcx, true);
    let nodes = named_control_nodes(vcx);
    assert!(nodes.iter().any(|(label, disabled, _)| label == "Close" && *disabled));
    assert!(nodes.iter().any(|(label, disabled, _)| label == "Start" && *disabled));
    assert!(nodes.iter().all(|(_, disabled, actions)| *disabled && !actions.iter().any(|action| action == "Focus")), "disabled named project controls retain disabled AX state and no focus action: {nodes:?}");
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    for selector in ["label-delete-urgent", "task-panel-close", "time-tracker-action"] {
        let bounds = vcx.debug_bounds(selector).expect("disabled project control remains visible");
        vcx.simulate_click(bounds.center(), Modifiers::none());
    }
    let box_bounds = vcx.debug_bounds("task-box sub-a").expect("disabled subtask checkbox remains visible");
    vcx.simulate_click(box_bounds.center(), Modifiers::none());
    vcx.simulate_keystrokes("tab space enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), before, "disabled pointer and keyboard input emit nothing"));

    load(&view, vcx, false);
    let nodes = named_control_nodes(vcx);
    assert!(nodes.iter().any(|(label, disabled, _)| label == "Close" && !disabled));
    assert!(nodes.iter().any(|(label, disabled, _)| label == "Start" && !disabled), "reenabled named controls clear disabled AX state: {nodes:?}");
    let box_bounds = vcx.debug_bounds("task-box sub-a").expect("enabled subtask checkbox");
    vcx.simulate_click(box_bounds.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1, "enabled subtask emits exactly once");
        assert_eq!(view.events()[0].node_id, "subtasks");
        assert_eq!(view.events()[0].event, "change");
        assert_eq!(view.events()[0].value, json!({"key": "sub-a", "done": true}));
    });

    let before = vcx.read_entity(&view, |view, _| view.events().len());
    for selector in ["label-delete-urgent", "task-panel-close"] {
        let bounds = vcx.debug_bounds(selector).expect("enabled project control");
        vcx.simulate_click(bounds.center(), Modifiers::none());
        vcx.run_until_parked();
    }
    vcx.read_entity(&view, |view, _| {
        let events = &view.events()[before..];
        assert_eq!(events.len(), 2, "enabled label delete and detail close each emit once");
        assert!(events.iter().any(|event| event.node_id == "labels" && event.value == json!({"delete": "urgent"})));
        assert!(events.iter().any(|event| event.node_id == "detail" && event.value == json!("close")));
    });
}

#[gpui::test]
fn task_detail_enabled_title_select_and_checklist_emit_while_disabled_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(844.)));

    let disabled = serde_json::from_value(json!({
        "version": "1", "id": "detail-inert",
        "root": {"id": "detail", "type": "project/TaskDetailPanel", "props": {
            "disabled": true, "title": "Write brief", "status": "todo", "priority": "none",
            "items": [{"label": "Draft scope", "done": false}]
        }}
    })).unwrap();
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(disabled, window, cx).unwrap()));
    vcx.run_until_parked();
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    for selector in ["inline-edit-opener", "task-panel-control-Status", "todo-box Draft scope"] {
        let bounds = vcx.debug_bounds(selector).expect("disabled detail control");
        vcx.simulate_click(bounds.center(), Modifiers::none());
    }
    vcx.simulate_keystrokes("down enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), before, "disabled detail controls emit nothing"));

    let enabled = serde_json::from_value(json!({
        "version": "1", "id": "detail-live",
        "root": {"id": "detail", "type": "project/TaskDetailPanel", "props": {
            "disabled": false, "title": "Write brief", "status": "todo", "priority": "none",
            "items": [{"label": "Draft scope", "done": false}]
        }}
    })).unwrap();
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(enabled, window, cx).unwrap()));
    vcx.run_until_parked();
    let title = vcx.debug_bounds("inline-edit-opener").expect("enabled title edit");
    vcx.simulate_click(title.center(), Modifiers::none());
    vcx.simulate_input("Client brief");
    vcx.simulate_keystrokes("enter");
    let status = vcx.debug_bounds("task-panel-control-Status").expect("enabled status select");
    vcx.simulate_click(status.center(), Modifiers::none());
    vcx.simulate_keystrokes("down enter");
    let checklist = vcx.debug_bounds("todo-box Draft scope").expect("enabled checklist");
    vcx.simulate_click(checklist.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| event.event == "change" && event.node_id == "detail"), "enabled title/checklist emit detail changes");
        assert!(view.events().iter().any(|event| event.event == "ely:action" && event.value == json!({"step": 0, "done": true})), "enabled checklist emits its action");
    });
}

#[gpui::test]
fn time_tracker_blocks_pointer_and_enter_when_disabled_then_calibrates_start_and_stop(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(844.)));
    for disabled in [true, false] {
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(tracker_screen(disabled, false), window, cx).unwrap()));
        vcx.run_until_parked();
        let input = vcx.debug_bounds("time-tracker-input").expect("tracker input");
        vcx.simulate_click(input.center(), Modifiers::none());
        vcx.simulate_input("Plan release");
        vcx.simulate_keystrokes("enter");
        let action = vcx.debug_bounds("time-tracker-action").expect("tracker start action");
        vcx.simulate_click(action.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            if disabled {
                assert!(view.events().is_empty(), "disabled input, Enter, and Start emit nothing");
            } else {
                assert_eq!(view.events().len(), 1, "enabled Enter/Start emits exactly once");
                assert_eq!(view.events()[0].value, json!({"start": "Plan release"}));
            }
        });
    }
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(tracker_screen(false, true), window, cx).unwrap()));
    vcx.run_until_parked();
    let stop = vcx.debug_bounds("time-tracker-action").expect("tracker stop action");
    vcx.simulate_click(stop.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1, "enabled Stop emits exactly once");
        assert_eq!(view.events()[0].value, json!("stop"));
    });
}

#[gpui::test]
fn label_manager_blocks_swatch_rename_delete_and_create_then_calibrates_live_callbacks(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(844.)));
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(labels_screen(true), window, cx).unwrap()));
    vcx.run_until_parked();
    for selector in ["label-swatch-urgent", "inline-edit-opener", "label-delete-urgent", "label-create"] {
        let bounds = vcx.debug_bounds(selector).expect("disabled label control");
        vcx.simulate_click(bounds.center(), Modifiers::none());
    }
    vcx.simulate_input("Renamed");
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty(), "disabled label controls emit nothing"));

    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(labels_screen(false), window, cx).unwrap()));
    vcx.run_until_parked();
    let name = vcx.debug_bounds("inline-edit-opener").expect("enabled rename");
    vcx.simulate_click(name.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.simulate_input("Critical");
    vcx.simulate_keystrokes("enter");
    vcx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").expect("valid Enter keystroke"),
    });
    vcx.run_until_parked();
    let create = vcx.debug_bounds("label-create").expect("enabled create");
    vcx.simulate_click(create.center(), Modifiers::none());
    vcx.simulate_input("Customer");
    vcx.simulate_keystrokes("enter");
    let delete = vcx.debug_bounds("label-delete-urgent").expect("enabled delete");
    vcx.simulate_click(delete.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().iter().any(|event| event.value == json!({"rename": "urgent", "name": "Critical"})), "enabled rename emits its caller value");
        assert!(view.events().iter().any(|event| event.value == json!({"create": "Customer"})), "enabled create emits its caller value");
        assert!(view.events().iter().any(|event| event.value == json!({"delete": "urgent"})), "enabled delete emits its caller value");
    });
}
