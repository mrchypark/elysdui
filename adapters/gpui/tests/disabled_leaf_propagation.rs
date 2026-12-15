use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn press_enter(vcx: &mut gpui::VisualTestContext) {
    let os = vcx.update(|_, cx| cx.platform_info().os);
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    vcx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse_with_os("enter", os).unwrap(),
    });
    vcx.run_until_parked();
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    props: Value,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    let screen: Screen = serde_json::from_value(json!({"version":"1","id":"disabled-leaf","root":{"id":"control","type":kind,"props":props}})).unwrap();
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn suggestion_mode_disables_every_segment_and_reenables(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, "collab/SuggestionMode", json!({"mode":"suggesting"}));
    for disabled in [false, true, false] {
        let screen: Screen = serde_json::from_value(json!({
            "version":"1", "id":"suggestion-disabled",
            "root":{"id":"control","type":"collab/SuggestionMode",
                "props":{"mode":"suggesting","disabled":disabled}}
        })).unwrap();
        vcx.update(|window, cx| view.update(cx, |view, cx| {
            view.load_screen(screen, window, cx).unwrap();
        }));
        vcx.run_until_parked();
        let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
            window.debug_a11y_tree_json().unwrap()
        })).unwrap();
        for label in ["Editing", "Suggesting", "Viewing"] {
            let row = tree["nodes"].as_object().unwrap().values()
                .find(|n| n["aria"]["label"] == label).unwrap();
            assert_eq!(row["aria"]["disabled"], disabled);
            if disabled {
                assert!(!row["aria"]["on_action"].as_array().is_some_and(|actions| {
                    actions.iter().any(|action| action == "Focus")
                }));
            }
        }
        let before = vcx.read_entity(&view, |view, _| {
            (view.events().len(), view.value("control").cloned())
        });
        let target = vcx.debug_bounds(if disabled { "segment editing" } else { "segment viewing" }).unwrap();
        vcx.simulate_click(target.center(), Modifiers::none());
        vcx.run_until_parked();
        if disabled {
            vcx.update(|window, cx| window.focus_next(cx));
            press_enter(vcx);
            assert!(vcx.update(|window, cx| window.focused(cx)).is_none());
            vcx.read_entity(&view, |view, _| {
                assert_eq!((view.events().len(), view.value("control").cloned()), before);
            });
        } else {
            vcx.read_entity(&view, |view, _| {
                assert_eq!(view.events().last().unwrap().value, json!("viewing"));
            });
        }
    }
}

#[gpui::test]
fn disabled_popover_aliases_close_open_panels_and_reenable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in ["overlays/Popover", "primitives/ClickOutside", "primitives/Portal"] {
        let (view, vcx) = load(cx, kind, json!({"label":"Open panel"}));
        let trigger = vcx.debug_bounds("popover-trigger").unwrap();
        vcx.simulate_click(trigger.center(), Modifiers::none());
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("popover-panel").is_some(), "{kind} opens when enabled");
        for disabled in [true, false] {
            let screen: Screen = serde_json::from_value(json!({
                "version":"1", "id":"disabled-leaf",
                "root":{"id":"control","type":kind,"props":{"label":"Open panel","disabled":disabled}}
            })).unwrap();
            vcx.update(|window, cx| view.update(cx, |view, cx| {
                view.load_screen(screen, window, cx).unwrap();
            }));
            vcx.run_until_parked();
            let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())).unwrap();
            let trigger = tree["nodes"].as_object().unwrap().values()
                .find(|n| n["aria"]["label"] == "Open panel").unwrap();
            assert_eq!(trigger["aria"]["disabled"], disabled);
            if disabled {
                assert!(!trigger["aria"]["on_action"].as_array().is_some_and(|actions| {
                    actions.iter().any(|action| action == "Click" || action == "Focus")
                }), "{kind} exposes no disabled trigger action");
            }
            let bounds = vcx.debug_bounds("popover-trigger").unwrap();
            vcx.simulate_click(bounds.center(), Modifiers::none());
            vcx.run_until_parked();
            if disabled {
                vcx.update(|window, cx| window.focus_next(cx));
                press_enter(vcx);
                assert!(vcx.debug_bounds("popover-panel").is_none(), "{kind} closes and remains inert");
            } else {
                assert!(vcx.debug_bounds("popover-panel").is_some(), "{kind} reopens after reenable");
            }
        }
    }
}

#[gpui::test]
fn disabled_rtl_autofocus_and_diff_controls_are_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind, props, selector, label, expected) in [
        ("i18n/RTL layout", json!({"rtl":false}), "switch-Right-to-left", "Right-to-left", json!(true)),
        ("interaction/Autofocus", json!({"items":[{"label":"Bold","value":"bold"}]}), "toggle bold", "Bold", json!(["bold"])),
        ("git/DiffViewer", json!({"diffLayout":"unified","hunks":[]}), "segment split", "Split", json!("split")),
    ] {
        for disabled in [false, true] {
            let mut props = props.clone();
            props["disabled"] = json!(disabled);
            let (view, vcx) = load(cx, kind, props);
            let tree: Value = serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap())).unwrap();
            let row = tree["nodes"].as_object().unwrap().values()
                .find(|n| n["aria"]["label"] == label).unwrap();
            assert_eq!(row["aria"]["disabled"], disabled, "{kind}");
            let bounds = vcx.debug_bounds(selector).unwrap();
            vcx.simulate_click(bounds.center(), Modifiers::none());
            vcx.run_until_parked();
            if disabled {
                vcx.update(|window, cx| window.focus_next(cx));
                press_enter(vcx);
                assert!(vcx.update(|window, cx| window.focused(cx)).is_none(), "{kind}");
                vcx.read_entity(&view, |view, _| assert!(view.events().is_empty(), "{kind}"));
            } else {
                vcx.read_entity(&view, |view, _| assert_eq!(view.events().last().unwrap().value, expected, "{kind}"));
            }
        }
    }
}

#[gpui::test]
fn disabled_icon_browser_keeps_named_inert_icon_buttons(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(
        cx,
        "tooling/IconBrowser",
        json!({"disabled":true,"icons":["circle","check"]}),
    );
    let button = vcx.debug_bounds("icon-browser-control-0").unwrap();
    vcx.simulate_click(button.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.update(|window, cx| window.focused(cx)).is_none());
    let tree: Value =
        serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
            .unwrap();
    for label in ["circle", "check"] {
        let nodes: Vec<_> = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .filter(|n| n["aria"]["label"] == label)
            .collect();
        assert_eq!(nodes.len(), 1, "one named icon hit target");
        assert_eq!(nodes[0]["aria"]["disabled"], true);
    }
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn mini_calendar_disables_month_navigation_and_day_selection(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for disabled in [false, true] {
        let (view, vcx) = load(
            cx,
            "calendar/MiniCalendar",
            json!({"disabled":disabled,"date":"2026-10-13","today":"2026-10-13"}),
        );
        let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
            window.debug_a11y_tree_json().unwrap()
        })).unwrap();
        for label in ["Previous month", "Next month"] {
            let node = tree["nodes"].as_object().unwrap().values()
                .find(|node| node["aria"]["label"] == label)
                .expect("month navigation remains visible");
            assert_eq!(node["aria"]["disabled"], disabled);
            if disabled {
                assert!(!node["aria"]["on_action"].as_array()
                    .is_some_and(|actions| actions.iter().any(|action| action == "Focus")));
            }
        }
        let day = vcx.debug_bounds("calendar-day-2026-10-14").unwrap();
        vcx.simulate_click(day.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            if disabled {
                assert!(view.events().is_empty());
            } else {
                assert_eq!(view.events().last().unwrap().value, json!("2026-10-14"));
            }
        });
    }
}

#[gpui::test]
fn disabled_playback_speed_has_no_focus_or_open_menu(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for disabled in [false, true] {
        let (_, vcx) = load(cx, "media/PlaybackSpeedControl", json!({"disabled":disabled,"speed":1.0}));
        let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
            window.debug_a11y_tree_json().unwrap()
        })).unwrap();
        let node = tree["nodes"].as_object().unwrap().values()
            .find(|node| node["aria"]["label"] == "1×")
            .expect("speed trigger remains visible");
        assert_eq!(node["aria"]["disabled"], disabled);
        let focused = vcx.update(|window, cx| {
            window.activate_window();
            window.focus_next(cx);
            window.focused(cx).is_some()
        });
        assert_eq!(focused, !disabled);
        press_enter(vcx);
        assert_eq!(vcx.debug_bounds("menu-row-0.5×").is_some(), !disabled);
    }
}

#[gpui::test]
fn disabled_catalogue_menu_triggers_keep_their_labels_and_cannot_open(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in ["menus/CheckboxMenuItem", "menus/MenuBar Menu"] {
        for disabled in [false, true] {
            let item = json!({"label":"Sidebar","value":"sidebar","action":"select"});
            let items = if kind == "menus/MenuBar Menu" {
                json!([{"label":"View","items":[item]}])
            } else {
                json!([item])
            };
            let (_, vcx) = load(cx, kind, json!({"disabled":disabled,"label":"View","items":items}));
            let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
                window.debug_a11y_tree_json().unwrap()
            })).unwrap();
            assert!(tree["nodes"].as_object().unwrap().values()
                .any(|node| node["aria"]["label"] == "View" && node["aria"]["disabled"] == disabled));
            vcx.update(|window, cx| { window.activate_window(); window.focus_next(cx); });
            press_enter(vcx);
            assert_eq!(vcx.debug_bounds("menu-row-Sidebar").is_some(), !disabled, "{kind}");
        }
    }
}

#[gpui::test]
fn feedback_disabled_actions_reject_forced_accessibility_clicks(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for kind in ["feedback/ConfirmationCard", "overlays/Dialog", "feedback/ErrorBoundary"] {
        for disabled in [false, true] {
            let props = if kind == "feedback/ErrorBoundary" {
                json!({"disabled":disabled,"demoError":"Caller failure","content":"Recovered content"})
            } else {
                json!({"disabled":disabled,"title":"Caller confirmation","actionLabel":"Proceed"})
            };
            let (view, vcx) = load(cx, kind, props);
            let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
                window.debug_a11y_tree_json().unwrap()
            })).unwrap();
            let labels = if kind == "feedback/ErrorBoundary" {
                vec!["Try again"]
            } else {
                vec!["Cancel", "Proceed"]
            };
            for label in &labels {
                let node = tree["nodes"].as_object().unwrap().values()
                    .find(|node| node["aria"]["label"] == *label)
                    .expect("action remains visible");
                assert_eq!(node["aria"]["disabled"], disabled, "{kind}/{label}");
            }
            let node = tree["nodes"].as_object().unwrap().values()
                .find(|node| node["aria"]["label"] == labels[0]).unwrap();
            let target = node["accesskit_id"].as_str().unwrap().parse::<u64>().unwrap();
            vcx.update(|window, cx| window.simulate_a11y_action(gpui::accesskit::ActionRequest {
                action: gpui::AccessibleAction::Click,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: gpui::accesskit::NodeId(target),
                data: None,
            }, cx));
            vcx.run_until_parked();
            vcx.read_entity(&view, |view, _| {
                assert_eq!(view.events().len(), usize::from(!disabled), "{kind}");
                if !disabled {
                    assert_eq!(view.events()[0].value, json!(if kind == "feedback/ErrorBoundary" { "recovered" } else { "cancel" }));
                }
            });
        }
    }
}

#[gpui::test]
fn toggle_group_respects_root_and_item_disabled(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for root_disabled in [false, true] {
        let (view, vcx) = load(
            cx,
            "buttons/ToggleGroup",
            json!({"disabled":root_disabled,"items":[{"label":"Day","value":"day","pressed":true},{"label":"Month","value":"month","disabled":true}]}),
        );
        let before = vcx.read_entity(&view, |view, _| view.value("control").cloned());
        let month = vcx.debug_bounds("toggle month").unwrap();
        vcx.simulate_click(month.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert!(view.events().is_empty());
            assert_eq!(view.value("control"), before.as_ref());
        });
        let tree: Value =
            serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
                .unwrap();
        for label in ["Day", "Month"] {
            let node = tree["nodes"]
                .as_object()
                .unwrap()
                .values()
                .find(|n| n["aria"]["label"] == label)
                .unwrap();
            assert_eq!(node["aria"]["disabled"], root_disabled || label == "Month");
        }
        if !root_disabled {
            let day = vcx.debug_bounds("toggle day").unwrap();
            vcx.simulate_click(day.center(), Modifiers::none());
            vcx.run_until_parked();
            vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), 1));
        }
    }
}

#[gpui::test]
fn typography_link_retains_its_identity_and_caller_destination(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    {
        let (view, vcx) = load(
            cx,
            "typography/Link",
            json!({
                "label":"Open caller page", "href":"https://example.com/caller"
            }),
        );
        let target = vcx.debug_bounds("typography-link-control").unwrap();
        vcx.simulate_click(target.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            assert_eq!(view.events().len(), 1);
            assert_eq!(view.events()[0].value, json!("https://example.com/caller"));
        });
        let tree: Value =
            serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
                .unwrap();
        let nodes: Vec<_> = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .filter(|n| n["aria"]["label"] == "Open caller page")
            .collect();
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0]["aria"]["role"], "Link");
        assert_eq!(nodes[0]["aria"]["disabled"], false);
    }
}
