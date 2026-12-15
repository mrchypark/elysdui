use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, AppContext, Modifiers, TestAppContext};
use serde_json::json;

const WORKSPACE_ALIASES: [&str; 6] = [
    "editor/ProjectSwitcher",
    "editor/RecentProjects",
    "editor/RunConfiguration",
    "editor/TaskRunner",
    "editor/ThemePreview",
    "editor/WelcomePage",
];

fn workspace_screen(component_type: &str) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "workspace-detail-layout",
        "root": {
            "id": "workspace",
            "type": component_type,
            "props": {
                "welcomeTitle": "Caller workspace",
                "welcomeSubtitle": "Quiet tools for the caller project.",
                "projects": [
                    {
                        "name": "Caller workspace",
                        "path": "~/Caller/workspace",
                        "branch": "main",
                        "opened": "now"
                    },
                    {
                        "name": "Caller notes",
                        "path": "~/Caller/notes",
                        "opened": "2 h ago"
                    }
                ],
                "tasks": [{
                    "id": "task-check",
                    "label": "Check caller project",
                    "command": "go test ./...",
                    "status": "Passed"
                }]
            }
        }
    }))
    .expect("valid workspace screen")
}

#[gpui::test]
fn workspace_aliases_keep_detail_rows_usable_at_phone_and_split_widths(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    for component_type in WORKSPACE_ALIASES {
        for width in [390., 820.] {
            for rem in [px(16.), px(16. * 53. / 17.)] {
                let (view, mut window) = cx.add_window_view(move |window, _| {
                    window.set_rem_size(rem);
                    CatalogueView::new()
                });
                window.simulate_resize(gpui::size(px(width), px(844.)));
                window.update(|window, cx| {
                    view.update(cx, |view, cx| {
                        view.load_screen(workspace_screen(component_type), window, cx)
                            .expect("workspace alias loads")
                    })
                });
                window.run_until_parked();

                let body = window
                    .debug_bounds("welcome-page-body")
                    .expect("shared workspace scroll body");
                let project = window
                    .debug_bounds("welcome-page-project-0")
                    .expect("caller project row");
                let action_label = window
                    .debug_bounds("welcome-page-action-label-0")
                    .expect("caller action label");
                let shortcut = window
                    .debug_bounds("welcome-page-action-shortcut-0")
                    .expect("caller action shortcut");
                let project_label = window
                    .debug_bounds("welcome-page-project-label-0")
                    .expect("caller project label");
                let project_controls = window
                    .debug_bounds("welcome-page-project-controls-0")
                    .expect("caller project controls");
                let stacked = width == 390. || rem > px(16.);
                let minimum_title_lane = rem * 4.;
                assert!(
                    project.size.width >= px(72.),
                    "project detail must not collapse to a character column for {component_type} at {width}px and {rem:?}: {project:?}"
                );
                assert!(
                    project.left() >= body.left() && project.right() <= body.right(),
                    "project row must remain inside the shared workspace body for {component_type} at {width}px and {rem:?}: body={body:?}, project={project:?}"
                );
                assert!(
                    project_label.size.width >= minimum_title_lane,
                    "project title lane must fit a font-scaled word instead of collapsing to character fragments for {component_type} at {width}px and {rem:?}: label={project_label:?}, minimum={minimum_title_lane:?}"
                );
                assert!(
                    project_controls.left() >= project.left()
                        && project_controls.right() <= project.right()
                        && project_controls.top() >= project.top()
                        && project_controls.bottom() <= project.bottom(),
                    "project metadata and action controls must remain bounded by the project row for {component_type} at {width}px and {rem:?}: project={project:?}, controls={project_controls:?}"
                );
                for (label, controls, kind) in [
                    (action_label, shortcut, "action label and shortcut"),
                    (
                        project_label,
                        project_controls,
                        "project label and controls",
                    ),
                ] {
                    assert!(
                        label.right() <= controls.left() || label.bottom() <= controls.top(),
                        "{kind} must occupy separate horizontal or vertical space for {component_type} at {width}px and {rem:?}: label={label:?}, controls={controls:?}"
                    );
                    if stacked {
                        assert!(
                            label.bottom() <= controls.top(),
                            "{kind} must stack at the compact {width}px/{rem:?} layout: label={label:?}, controls={controls:?}"
                        );
                    }
                }
            }
        }
    }
}

#[gpui::test]
fn workspace_aliases_preserve_open_project_selection(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    for component_type in WORKSPACE_ALIASES {
        let (view, mut window) = cx.add_window_view(|_, _| CatalogueView::new());
        window.simulate_resize(gpui::size(px(820.), px(844.)));
        window.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(workspace_screen(component_type), window, cx)
                    .expect("workspace alias loads")
            })
        });
        window.run_until_parked();

        let project = window
            .debug_bounds("welcome-page-project-1")
            .expect("second caller project remains selectable");
        window.simulate_click(project.center(), Modifiers::none());
        window.run_until_parked();

        window.read_entity(&view, |view, _| {
            assert!(
                view.events().iter().any(|event| {
                    event.node_id == "workspace"
                        && event.event == "ely:action"
                        && event.value
                            == json!({"action": "open-project", "value": "~/Caller/notes"})
                }),
                "{component_type} must retain the raw selected project value"
            );
        });
    }
}
