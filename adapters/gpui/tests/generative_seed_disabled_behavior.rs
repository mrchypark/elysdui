use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{px, size, AppContext, Modifiers, TestAppContext};
use serde_json::{json, Value};

// Each listed fixture canonically renders ImageGenerationPanel. The indices are its
// disabled audit fixtures in the source-706 catalogue report.
const GENERATIVE_ALIAS_FIXTURES: &[(&str, [usize; 2])] = &[
    ("generative/AspectRatioPicker", [1205, 1206]),
    ("generative/ImageGenerationPanel", [1224, 1225]),
    ("generative/NegativePromptInput", [1237, 1238]),
    ("generative/PromptEnhancer", [1241, 1242]),
    ("generative/SeedInput", [1247, 1248]),
    ("generative/StylePresetPicker", [1249, 1250]),
];

fn screen(kind: &str, disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "generative-seed-disabled",
        "root": {"id": "region", "type":"region", "children":[{"id": "generation", "type": kind,
        "events": [{"on":"ely:action", "action":"caller-generate", "sourceAction":"caller-generate", "target":"region", "payload": {}}],
        "props": {
            "disabled": disabled,
            "name": "description",
            "seed": "2710",
            "value": "A calm architectural courtyard",
            "negativePrompt": "blurry, watermark, people",
            "ratios": [
                {"value": "1:1", "label": "Square"},
                {"value": "banner", "label": "Banner"}
            ],
            "options": [
                {"value": "photo", "label": "Photographic", "disabled": true},
                {"value": "illustration", "label": "Illustration"}
            ],
            "style": "photo",
            "aspectRatio": "banner",
            "suggestion": "A calm courtyard in soft morning light",
            "enhanceAction": "caller-enhance",
            "action": "caller-generate"
        }}]}
    }))
    .expect("valid generative ImageGenerationPanel alias fixture")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    kind: &str,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(kind, disabled), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
}

fn roll_a11y(vcx: &mut gpui::VisualTestContext) -> (u64, Option<bool>, bool) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("SeedInput accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find_map(|node| {
            let aria = &node["aria"];
            (aria["role"] == "Button" && aria["label"] == "Roll a seed").then(|| {
                (
                    node["accesskit_id"]
                        .as_str()
                        .expect("Roll a seed accesskit ID")
                        .parse()
                        .expect("numeric Roll a seed accesskit ID"),
                    aria["disabled"].as_bool(),
                    aria["on_action"]
                        .as_array()
                        .is_some_and(|actions| actions.iter().any(|action| action == "Click")),
                )
            })
        })
        .expect("Roll a seed accessibility button")
}

fn ax_click(vcx: &mut gpui::VisualTestContext, accesskit_id: u64) {
    vcx.update(|window, cx| {
        window.simulate_a11y_action(
            gpui::accesskit::ActionRequest {
                action: gpui::AccessibleAction::Click,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: gpui::accesskit::NodeId(accesskit_id),
                data: None,
            },
            cx,
        );
    });
    vcx.run_until_parked();
}

fn named_a11y(vcx: &mut gpui::VisualTestContext, label: &str) -> (u64, Option<bool>, Vec<String>) {
    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("generative accessibility tree")
    }))
    .expect("valid accessibility JSON");
    tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .find_map(|node| {
            let aria = &node["aria"];
            (aria["label"] == label).then(|| {
                (
                    node["accesskit_id"]
                        .as_str()
                        .expect("named control accesskit ID")
                        .parse()
                        .expect("numeric named control accesskit ID"),
                    aria["disabled"].as_bool(),
                    aria["on_action"]
                        .as_array()
                        .map(|actions| {
                            actions
                                .iter()
                                .filter_map(Value::as_str)
                                .map(ToOwned::to_owned)
                                .collect()
                        })
                        .unwrap_or_default(),
                )
            })
        })
        .unwrap_or_else(|| panic!("missing named generative control {label:?}"))
}

#[gpui::test]
fn generative_aliases_keep_roll_a_seed_disabled_and_reenable_with_seed_change(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);

    for (kind, fixture_indices) in GENERATIVE_ALIAS_FIXTURES {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(390.), px(844.)));

        load(&view, vcx, kind, true);
        vcx.read_entity(&view, |view, _| {
            assert!(
                view.events().is_empty(),
                "{kind} must not emit an initial SeedInput change while it configures the field"
            );
        });
        let roll = vcx
            .debug_bounds("seed-roll")
            .expect("disabled Roll a seed target remains visible");
        let (accesskit_id, a11y_disabled, has_click) = roll_a11y(vcx);
        assert_eq!(
            (a11y_disabled, has_click),
            (Some(true), false),
            "{kind} audit fixtures {fixture_indices:?} must expose disabled Roll a seed without AX Click"
        );
        let (before_values, before_events) = vcx.read_entity(&view, |view, _| {
            (view.values().clone(), view.events().to_vec())
        });
        vcx.simulate_click(roll.center(), Modifiers::none());
        vcx.run_until_parked();
        ax_click(vcx, accesskit_id);
        vcx.read_entity(&view, |view, _| {
            assert_eq!(
                view.values(),
                &before_values,
                "{kind} disabled physical and forced AX clicks preserve caller values"
            );
            assert_eq!(
                view.events(),
                before_events.as_slice(),
                "{kind} disabled roll is inert"
            );
        });

        load(&view, vcx, kind, false);
        let (_, a11y_disabled, has_click) = roll_a11y(vcx);
        assert_eq!(
            (a11y_disabled, has_click),
            (Some(false), true),
            "{kind} enabled Roll a seed exposes AX Click"
        );
        let roll = vcx
            .debug_bounds("seed-roll")
            .expect("enabled Roll a seed target");
        let before = vcx.read_entity(&view, |view, _| view.events().len());
        vcx.simulate_click(roll.center(), Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view, |view, _| {
            let events = &view.events()[before..];
            assert_eq!(events.len(), 1, "{kind} enabled roll emits exactly once");
            assert_eq!(events[0].node_id, "generation:seed");
            assert_eq!(events[0].component_type, *kind);
            assert_eq!(events[0].event, "change");
            let seed = events[0].value.as_str().expect("rolled seed string");
            seed.parse::<u32>().expect("rolled seed is a u32");
            assert_eq!(view.value("generation:seed"), Some(&events[0].value));
        });
    }
}

#[gpui::test]
fn image_generation_actions_are_inert_when_disabled_and_reenable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);

    const CONTROLS: &[(&str, &str)] = &[
        ("Enhance", "prompt-enhancer-enhance"),
        ("Aspect ratio Square", "generative-ratio-1:1"),
        ("Illustration", "generative-style-illustration"),
        ("Generate", "generative-generate"),
    ];
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, "generative/ImageGenerationPanel", true);
    let (before_values, before_events) = vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().is_empty(),
            "configuration must not emit an event"
        );
        (view.values().clone(), view.events().to_vec())
    });
    for (label, selector) in CONTROLS {
        let (accesskit_id, a11y_disabled, actions) = named_a11y(vcx, label);
        assert_eq!(
            a11y_disabled,
            Some(true),
            "{label} must expose disabled state"
        );
        assert!(
            !actions
                .iter()
                .any(|action| action == "Click" || action == "Focus"),
            "{label} must not expose mutable AX actions when blocked"
        );
        let bounds = vcx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("blocked {label} remains visible"));
        vcx.simulate_click(bounds.center(), Modifiers::none());
        vcx.run_until_parked();
        ax_click(vcx, accesskit_id);
    }
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.values(),
            &before_values,
            "disabled controls preserve values"
        );
        assert_eq!(
            view.events(),
            before_events.as_slice(),
            "disabled controls are inert"
        );
    });

    load(&view, vcx, "generative/ImageGenerationPanel", false);
    for (label, _) in CONTROLS {
        let (_, a11y_disabled, actions) = named_a11y(vcx, label);
        assert_eq!(a11y_disabled, Some(false), "{label} re-enables");
        assert!(
            actions.iter().any(|action| action == "Click"),
            "{label} re-exposes Click"
        );
    }
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    for (_, selector) in CONTROLS {
        let bounds = vcx
            .debug_bounds(selector)
            .expect("enabled generative target");
        vcx.simulate_click(bounds.center(), Modifiers::none());
        vcx.run_until_parked();
    }
    vcx.update(|_, cx| {
        view.update(cx, |view, _| {
            let events = &view.events()[before..];
            assert!(events.iter().any(|event| {
                event.node_id == "generation:aspectRatio"
                    && event.event == "change"
                    && event.value == "1:1"
            }));
            assert!(events.iter().any(|event| {
                event.node_id == "generation:style"
                    && event.event == "change"
                    && event.value == "illustration"
            }));
            assert!(events.iter().any(|event| {
                event.node_id == "generation"
                    && event.event == "ely:action"
                    && event.value["action"] == "caller-enhance"
            }));
            assert!(events.iter().any(|event| {
                event.node_id == "generation"
                    && event.event == "ely:action"
                    && event.value["action"] == "caller-generate"
                    && event.value["formData"]["negativePrompt"]
                        == json!("blurry, watermark, people")
            }));
            let actions = view.drain_actions();
            assert_eq!(
                actions.len(),
                1,
                "only Generate routes the configured host action"
            );
            assert_eq!(actions[0].action, "caller-generate");
            assert_eq!(
                actions[0].fields["description"],
                vec![json!("A calm architectural courtyard")]
            );
            assert_eq!(
                actions[0].fields["negativePrompt"],
                vec![json!("blurry, watermark, people")]
            );
            assert_eq!(actions[0].fields["seed"], vec![json!("2710")]);
            assert_eq!(actions[0].fields["style"], vec![json!("illustration")]);
            assert_eq!(actions[0].fields["aspectRatio"], vec![json!("1:1")]);
        })
    });
}

#[gpui::test]
fn image_generation_rtl_keeps_seed_and_generate_inside_a_phone(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    let mut source = screen("generative/ImageGenerationPanel", false);
    source.root.children[0]
        .props
        .insert("rtl".into(), json!(true));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap())
    });
    vcx.run_until_parked();
    for selector in ["seed-roll", "generative-generate"] {
        let bounds = vcx.debug_bounds(selector).expect("RTL generative control");
        assert!(
            bounds.left() >= px(0.) && bounds.right() <= px(390.),
            "{selector} remains reachable in the RTL phone viewport: {bounds:?}"
        );
    }
}
