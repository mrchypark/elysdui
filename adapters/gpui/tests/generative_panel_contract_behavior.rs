use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use std::time::Duration;

use gpui::{px, size, AppContext, Modifiers, TestAppContext};
use serde_json::{json, Value};

fn screen(hide_header: bool, enhancing: &str, prompt: &str) -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"generation-contract",
        "root": {"id":"region", "type":"region", "children":[{"id":"generation", "type":"generative/ImageGenerationPanel",
          "events":[
            {"on":"ely:action", "action":"host-enhance", "sourceAction":"caller-enhance", "target":"region", "payload":{}},
            {"on":"ely:action", "action":"host-generate", "sourceAction":"caller-generate", "target":"region", "payload":{}}
          ],
          "props": {
            "name":"custompromptname", "title":"Caller title", "description":"Caller description",
            "hideHeader":hide_header, "value":prompt, "seed":"00042",
            "negativePrompt":"blur, watermark", "aspectRatio":"cinema", "style":"",
            "ratios":[{"value":"cinema","label":"Cinema frame"},{"value":"1:1","label":"Square"}],
            "options":[
              {"value":"ink","label":"Ink", "selected":true},
              {"value":"photo","label":"Photo", "disabled":true},
              {"value":"line","label":"Line"}
            ],
            "suggestion":"Suggested replacement prompt", "enhancing":enhancing,
            "enhanceAction":"caller-enhance", "action":"caller-generate", "actionLabel":"Make image",
            "required":true
          }}]
        }
    }))
    .expect("declared ImageGenerationPanel properties")
}

fn duplicate_choice_screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"generation-duplicate-choices",
        "root":{"id":"region", "type":"region", "children":[{"id":"generation", "type":"generative/ImageGenerationPanel",
          "events":[{"on":"ely:action", "action":"host-generate", "sourceAction":"caller-generate", "target":"region", "payload":{}}],
          "props":{
            "name":"prompt", "value":"Caller prompt", "action":"caller-generate",
            "ratios":[
              {"label":"Wide A", "value":"1:1"}, {"label":"Wide B", "value":"1:1"},
              {"label":"Empty ratio", "value":""}, {"label":"Missing ratio"}
            ],
            "options":[
              {"label":"Ink A", "value":"ink", "disabled":true}, {"label":"Ink B", "value":"ink"},
              {"label":"Empty style", "value":"", "disabled":true}, {"label":"Missing style"}
            ]
          }}]
        }
    }))
    .expect("optional choice values are schema-valid")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    hide: bool,
    enhancing: &str,
    prompt: &str,
) {
    load_with_suggestion(
        view,
        vcx,
        hide,
        enhancing,
        prompt,
        "Suggested replacement prompt",
    );
}

fn load_with_suggestion(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    hide: bool,
    enhancing: &str,
    prompt: &str,
    suggestion: &str,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let mut screen = screen(hide, enhancing, prompt);
            screen.root.children[0]
                .props
                .insert("suggestion".into(), json!(suggestion));
            view.load_screen(screen, window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
}

fn load_duplicate_choices(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(duplicate_choice_screen(), window, cx)
                .unwrap()
        })
    });
    vcx.run_until_parked();
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn settle_transition(vcx: &mut gpui::VisualTestContext) {
    vcx.executor().advance_clock(Duration::from_millis(10));
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
}

fn drain_actions(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
) -> Vec<elysdui_gpui::runtime::ActionRequest> {
    vcx.update(|_, cx| view.update(cx, |view, _| view.drain_actions()))
}

fn a11y(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().unwrap()))
        .expect("valid accessibility JSON")
}

fn control(vcx: &mut gpui::VisualTestContext, label: &str) -> Value {
    a11y(vcx)["nodes"]
        .as_object()
        .unwrap()
        .values()
        .find(|node| node["aria"]["label"] == label)
        .unwrap_or_else(|| panic!("missing AX control {label}"))
        .clone()
}

fn ax_click(vcx: &mut gpui::VisualTestContext, label: &str) {
    let id = control(vcx, label)["accesskit_id"]
        .as_str()
        .expect("numeric AX control ID")
        .parse()
        .expect("numeric AX control ID");
    vcx.update(|window, cx| {
        window.simulate_a11y_action(
            gpui::accesskit::ActionRequest {
                action: gpui::AccessibleAction::Click,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: gpui::accesskit::NodeId(id),
                data: None,
            },
            cx,
        );
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn caller_values_header_and_choices_are_observable(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    load(&view, vcx, false, "false", "Original caller prompt");
    let tree = a11y(vcx).to_string();
    assert!(
        tree.contains("Caller title") && tree.contains("Caller description"),
        "caller header is exposed"
    );
    assert!(
        vcx.debug_bounds("generative-ratio-cinema").is_some(),
        "arbitrary ratio value keeps its custom label/control"
    );
    assert_eq!(
        control(vcx, "Photo")["aria"]["disabled"],
        true,
        "caller-disabled option is disabled"
    );
    assert_eq!(
        control(vcx, "Ink")["aria"]["disabled"],
        false,
        "caller-selected option remains enabled"
    );
    let before = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "generative-style-ink");
    click(vcx, "generative-style-photo");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().len(),
            before,
            "selected and caller-disabled styles stay inert"
        )
    });
    load(&view, vcx, true, "false", "Original caller prompt");
    let hidden = a11y(vcx).to_string();
    assert!(
        !hidden.contains("Caller title") && !hidden.contains("Caller description"),
        "hideHeader omits caller header"
    );
}

#[gpui::test]
fn required_generate_and_custom_action_request_keep_caller_fields(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    load(&view, vcx, false, "false", "");
    assert_eq!(
        control(vcx, "Make image")["aria"]["disabled"],
        true,
        "required blank prompt blocks Generate"
    );
    let before_blocked_generate = vcx.read_entity(&view, |view, _| view.events().len());
    click(vcx, "generative-generate");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().len(),
            before_blocked_generate,
            "blocked Generate emits nothing"
        )
    });
    load(&view, vcx, false, "false", "Custom prompt");
    click(vcx, "generative-ratio-1:1");
    click(vcx, "generative-style-line");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.value("generation"),
            Some(&json!("Custom prompt")),
            "style and ratio changes do not overwrite root prompt"
        )
    });
    click(vcx, "prompt-enhancer-enhance");
    let request = drain_actions(&view, vcx)
        .into_iter()
        .find(|request| request.action == "host-enhance")
        .expect("custom enhance action");
    assert_eq!(request.action, "host-enhance");
    click(vcx, "generative-generate");
    let request = drain_actions(&view, vcx)
        .into_iter()
        .find(|request| request.action == "host-generate")
        .expect("custom generate action");
    assert_eq!(
        request.fields["custompromptname"],
        vec![json!("Custom prompt")]
    );
    assert_eq!(
        request.fields["negativePrompt"],
        vec![json!("blur, watermark")]
    );
    assert_eq!(request.fields["seed"], vec![json!("00042")]);
    assert_eq!(request.fields["style"], vec![json!("line")]);
    assert_eq!(request.fields["aspectRatio"], vec![json!("1:1")]);
}

#[gpui::test]
fn suggestion_keep_and_take_have_their_documented_effects(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.reduced_motion = true));
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    load(&view, vcx, false, "true", "Original caller prompt");
    assert_eq!(
        control(vcx, "Enhance")["aria"]["disabled"],
        true,
        "string true marks enhancement busy"
    );
    load(&view, vcx, false, "false", "Original caller prompt");
    assert_eq!(
        control(vcx, "Enhance")["aria"]["disabled"],
        false,
        "string false enables enhancement"
    );
    click(vcx, "prompt-enhancer-keep");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.value("generation"),
            Some(&json!("Original caller prompt")),
            "Keep retains prompt"
        )
    });
    settle_transition(vcx);
    assert!(
        vcx.debug_bounds("prompt-enhancer-card").is_none(),
        "Keep dismisses suggestion"
    );
    load_with_suggestion(
        &view,
        vcx,
        false,
        "false",
        "Original caller prompt",
        "Fresh suggestion for Use",
    );
    click(vcx, "prompt-enhancer-take");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.value("generation"),
            Some(&json!("Fresh suggestion for Use")),
            "Use this replaces prompt"
        )
    });
    settle_transition(vcx);
    assert!(
        vcx.debug_bounds("prompt-enhancer-card").is_none(),
        "Use this dismisses suggestion"
    );
}

#[gpui::test]
fn maximum_font_phone_keeps_seed_roll_and_generate_visible_and_separate(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| {
        Theme::update(cx, |theme| {
            theme.touch_mode = true;
            theme.reduced_motion = true;
        })
    });
    let (view, vcx) = cx.add_window_view(|window, _| {
        window.set_rem_size(px(16. * 53. / 17.));
        CatalogueView::new()
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    load(&view, vcx, false, "false", "Original caller prompt");
    let (roll, generate) = (
        vcx.debug_bounds("seed-roll").expect("seed roll"),
        vcx.debug_bounds("generative-generate").expect("generate"),
    );
    for (name, bounds) in [("seed roll", roll), ("generate", generate)] {
        assert!(
            bounds.size.width > px(0.) && bounds.size.height > px(0.),
            "{name} has area"
        );
        assert!(
            bounds.left() >= px(0.) && bounds.right() <= px(390.),
            "{name} remains inside horizontal root: {bounds:?}"
        );
    }
    assert!(
        generate.top() >= roll.bottom(),
        "Seed Roll and Generate do not overlap: roll={roll:?} generate={generate:?}"
    );
}

#[gpui::test]
fn duplicate_and_empty_choice_labels_render_and_submit_caller_empty_values(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));
    load_duplicate_choices(&view, vcx);
    for (label, disabled) in [
        ("Ink A", true),
        ("Ink B", false),
        ("Empty style", true),
        ("Missing style", false),
    ] {
        assert_eq!(
            control(vcx, label)["aria"]["disabled"],
            disabled,
            "{label} keeps its own caller disabled state"
        );
    }
    let before_disabled = vcx.read_entity(&view, |view, _| view.events().len());
    ax_click(vcx, "Ink A");
    ax_click(vcx, "Empty style");
    vcx.read_entity(&view, |view, _| {
        assert_eq!(
            view.events().len(),
            before_disabled,
            "disabled duplicate and empty styles are inert"
        )
    });
    ax_click(vcx, "Ink B");
    ax_click(vcx, "Missing style");
    vcx.read_entity(&view, |view, _| {
        let styles: Vec<_> = view.events()[before_disabled..]
            .iter()
            .filter(|event| event.node_id == "generation:style")
            .map(|event| event.value.clone())
            .collect();
        assert_eq!(styles, [json!("ink"), json!("")]);
    });
    for label in [
        "Ink A",
        "Ink B",
        "Empty style",
        "Missing style",
        "Aspect ratio Wide A",
        "Aspect ratio Wide B",
        "Aspect ratio Empty ratio",
        "Aspect ratio Missing ratio",
    ] {
        assert_eq!(
            control(vcx, label)["aria"]["label"],
            label,
            "caller choice label remains distinct"
        );
        if !matches!(label, "Ink A" | "Ink B" | "Empty style" | "Missing style") {
            ax_click(vcx, label);
        }
    }
    click(vcx, "generative-generate");
    let request = drain_actions(&view, vcx)
        .into_iter()
        .find(|request| request.action == "host-generate")
        .expect("Generate action request");
    assert_eq!(request.fields["style"], vec![json!("")]);
    assert_eq!(request.fields["aspectRatio"], vec![json!("")]);
}
