use ely_gpui_component::{
    buttons::Button,
    forms::{InlineForm, Input, TextInput},
    init_for_tests,
    theme::{ActiveTheme, ControlSize, TextSize, Theme},
};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, Modifiers, ParentElement, Render, Styled,
    TestAppContext, TextRun, Window, div, px, size,
};
use serde_json::{Value, json};

fn screen(id: &str, child: Value) -> Screen {
    serde_json::from_value(json!({"version":"1","id":id,"root":{"id":"root","type":"layout/Stack","children":[child]}}))
        .expect("declared control schema is valid")
}

macro_rules! load_phone {
    ($vcx:expr, $view:expr, $screen:expr) => {{
        $vcx.simulate_resize(size(px(390.), px(844.)));
        $vcx.update(|window, cx| {
            $view.update(cx, |view, cx| view.load_screen($screen, window, cx).unwrap())
        });
        $vcx.run_until_parked();
    }};
}

fn events(view: &CatalogueView, node: &str) -> usize {
    view.events().iter().filter(|event| event.node_id == node).count()
}

struct InlineFormBoundary {
    input: Entity<TextInput>,
}

impl Render for InlineFormBoundary {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .debug_selector(|| "inline-form-boundary".into())
            .w(px(180.))
            .child(
                InlineForm::new()
                    .child(Input::new(&self.input))
                    .child(Button::new("inline-form-boundary-submit", "Subscribe")),
            )
    }
}

#[gpui::test]
fn disabled_number_input_rejects_keyboard_edits_on_phone(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    load_phone!(vcx, view, screen("number-disabled", json!({"id":"number","type":"forms/NumberInput","props":{"name":"amount","disabled":true,"value":"2","min":"0","max":9}})));
    let input = vcx.debug_bounds("number-root").expect("disabled number input");
    vcx.simulate_click(input.center(), Modifiers::none());
    vcx.simulate_keystrokes("secondary-a 8");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| { assert_eq!(view.value("amount"), Some(&json!("2"))); assert_eq!(events(view, "number"), 0); });
}

#[gpui::test]
fn disabled_stepper_rejects_its_increment_button_on_phone(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    load_phone!(vcx, view, screen("stepper-disabled", json!({"id":"step","type":"forms/Stepper","props":{"name":"guests","disabled":true,"value":"2","min":"0","max":9,"step":"1"}})));
    let increment = vcx.debug_bounds("stepper-more").expect("disabled stepper increment");
    vcx.simulate_click(increment.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| { assert_eq!(view.value("guests"), Some(&json!("2"))); assert_eq!(events(view, "step"), 0); });
}

#[gpui::test]
fn radio_group_honors_value_precedence_and_disabled_choice_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    load_phone!(vcx, view, screen("radio-value", json!({"id":"radio","type":"forms/RadioGroup","props":{"name":"plan","value":"alpha","options":[{"label":"Alpha","value":"alpha"},{"label":"Beta","value":"beta","selected":true}]}})));
    vcx.debug_bounds("radio-choice-NamedInteger(\"radio\", 1)").expect("second radio choice");
    vcx.read_entity(&view, |view, _| assert_eq!(view.value("plan"), Some(&json!("alpha"))));
    load_phone!(vcx, view, screen("radio-disabled", json!({"id":"radio","type":"forms/RadioGroup","props":{"name":"plan","disabled":true,"options":[{"label":"Alpha","value":"alpha"},{"label":"Beta","value":"beta","selected":true}]}})));
    let beta = vcx.debug_bounds("radio-choice-NamedInteger(\"radio\", 1)").expect("disabled radio choice");
    vcx.simulate_click(beta.center(), Modifiers::none()); vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| { assert_eq!(view.value("plan"), Some(&json!("beta"))); assert_eq!(events(view, "radio"), 0); });
}

#[gpui::test]
fn disabled_choice_chip_is_inert_without_undeclared_initial_selection(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    load_phone!(vcx, view, screen("chips-disabled", json!({"id":"chips","type":"forms/ChoiceChips","props":{"name":"filters","disabled":true,"options":[{"label":"Alpha","value":"alpha"},{"label":"Beta","value":"beta"}]}})));
    let beta = vcx.debug_bounds("choice-chip-1").expect("disabled choice chip");
    vcx.simulate_click(beta.center(), Modifiers::none()); vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| { assert!(view.value("filters").is_none()); assert_eq!(events(view, "chips"), 0); });
}

#[gpui::test]
fn segmented_control_honors_value_precedence_and_disabled_segment_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    load_phone!(vcx, view, screen("segment-value", json!({"id":"segment","type":"buttons/SegmentedControl","props":{"name":"period","value":"alpha","items":[{"label":"Alpha","value":"alpha"},{"label":"Beta","value":"beta","selected":true}]}})));
    vcx.debug_bounds("segment beta").expect("second segment");
    vcx.read_entity(&view, |view, _| assert_eq!(view.value("period"), Some(&json!("alpha"))));
    load_phone!(vcx, view, screen("segment-disabled", json!({"id":"segment","type":"buttons/SegmentedControl","props":{"name":"period","disabled":true,"items":[{"label":"Alpha","value":"alpha"},{"label":"Beta","value":"beta","selected":true}]}})));
    let beta = vcx.debug_bounds("segment beta").expect("disabled selected segment");
    vcx.simulate_click(beta.center(), Modifiers::none()); vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| { assert_eq!(view.value("period"), Some(&json!("beta"))); assert_eq!(events(view, "segment"), 0); });
}

#[gpui::test]
fn toggle_group_honors_selected_and_disabled_toggle_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    load_phone!(vcx, view, screen("toggle-disabled", json!({"id":"toggle","type":"buttons/ToggleGroup","props":{"name":"modes","disabled":true,"items":[{"label":"Alpha","value":"alpha"},{"label":"Beta","value":"beta","selected":true}]}})));
    let beta = vcx.debug_bounds("toggle beta").expect("disabled selected toggle");
    vcx.simulate_click(beta.center(), Modifiers::none()); vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| { assert_eq!(view.value("modes"), Some(&json!(["beta"]))); assert_eq!(events(view, "toggle"), 0); });
}

#[gpui::test]
fn range_slider_redraws_changed_thumb_and_disabled_track_is_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let enabled = || screen("range-enabled", json!({"id":"range","type":"forms/RangeSlider","props":{"name":"range","value":"25","end":"75","min":"0","max":100,"step":"25"}}));
    load_phone!(vcx, view, enabled());
    let before = vcx.debug_bounds("slider-thumb-1").expect("upper range thumb");
    let track = vcx.debug_bounds("slider-track").expect("enabled range track");
    vcx.simulate_click(gpui::point(track.right() - px(1.), track.center().y), Modifiers::none()); vcx.run_until_parked();
    let after = vcx.debug_bounds("slider-thumb-1").expect("redrawn upper range thumb");
    assert!(after.center().x > before.center().x, "range thumb must redraw at changed value");
    vcx.read_entity(&view, |view, _| { assert_eq!(view.value("range"), Some(&json!([25.0,100.0]))); assert_eq!(events(view, "range"), 1); });
    load_phone!(vcx, view, screen("range-disabled", json!({"id":"range","type":"forms/RangeSlider","props":{"name":"range","disabled":true,"value":"25","end":"75","min":"0","max":100,"step":"25"}})));
    let track = vcx.debug_bounds("slider-track").expect("disabled range track");
    vcx.simulate_click(gpui::point(track.right() - px(1.), track.center().y), Modifiers::none()); vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| { assert_eq!(view.value("range"), Some(&json!("25"))); assert_eq!(events(view, "range"), 0); });
}

#[gpui::test]
fn inline_form_renders_every_field_and_disabled_fields_reject_keyboard_input(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    let fields = json!([{"name":"email","label":"Email","type":"email","value":"a@example.test","required":true,"description":"Caller email"},{"name":"code","label":"Code","value":"AB","error":"Invalid code"}]);
    load_phone!(vcx, view, screen("inline-enabled", json!({"id":"inline","type":"forms/InlineForm","props":{"fields":fields,"actionLabel":"Subscribe"}})));
    let first = vcx.debug_bounds("inline-form-inline-field-0").expect("first inline field");
    let second = vcx.debug_bounds("inline-form-inline-field-1").expect("second inline field");
    assert!(second.origin.x >= first.origin.x || second.origin.y > first.origin.y, "second inline field is laid out");
    let first_input = vcx.debug_bounds("inline-form-inline-input-0").expect("first inline input");
    vcx.simulate_click(first_input.center(), Modifiers::none()); vcx.simulate_keystrokes("secondary-a x"); vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert_eq!(view.value("inline:field-0"), Some(&json!("x"))));
    load_phone!(vcx, view, screen("inline-disabled", json!({"id":"inline","type":"forms/InlineForm","props":{"disabled":true,"fields":fields,"actionLabel":"Subscribe"}})));
    let disabled = vcx.debug_bounds("inline-form-inline-input-0").expect("disabled inline input");
    vcx.simulate_click(disabled.center(), Modifiers::none()); vcx.simulate_keystrokes("secondary-a blocked"); vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| { assert_eq!(view.value("inline:field-0"), Some(&json!("a@example.test"))); assert_eq!(events(view, "inline"), 0); });
}

#[gpui::test]
fn inline_form_uses_available_width_and_wraps_before_clipping_its_email_field(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let placeholder = "you@example.com";
    let (font_family, text_size, horizontal_padding) = cx.update(|cx| {
        let theme = cx.theme();
        (
            theme.font_family.clone(),
            theme.text_size(TextSize::Base),
            theme.control_padding(ControlSize::Md),
        )
    });
    for (width, rem) in [(390., 16.), (820., 16.), (390., 16. * 53. / 17.), (820., 16. * 53. / 17.)] {
        let (view, vcx) = cx.add_window_view(move |window, _| {
            window.set_rem_size(px(rem));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(844.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(
                    screen("inline-layout", json!({"id":"inline","type":"forms/InlineForm","props":{
                        "fields":[{"name":"email","label":"Newsletter","placeholder":placeholder,"required":true}],
                        "actionLabel":"Subscribe"
                    }})),
                    window,
                    cx,
                )
                .unwrap()
            })
        });
        vcx.run_until_parked();
        let field = vcx
            .debug_bounds("inline-form-inline-field-0")
            .expect("declared email field");
        let input = vcx
            .debug_bounds("inline-form-inline-input-0")
            .expect("declared email input");
        let action = vcx
            .debug_bounds("inline-form-child-1")
            .expect("declared Subscribe action");
        let required_placeholder_width = vcx.update(|window, _| {
            window
                .text_system()
                .shape_line(
                    placeholder.into(),
                    text_size.to_pixels(window.rem_size()),
                    &[TextRun {
                        len: placeholder.len(),
                        font: gpui::font(font_family.clone()),
                        ..Default::default()
                    }],
                    None,
                )
                .width
                + horizontal_padding.to_pixels(window.rem_size()) * 2.
        });
        let minimum_usable_width = vcx.update(|window, _| {
            horizontal_padding.to_pixels(window.rem_size()) * 2. + px(1.)
        });
        assert!(
            field.left() >= px(0.) && field.right() <= px(width)
                && input.left() >= field.left() && input.right() <= field.right(),
            "email input uses its complete field slot at {width}px / {rem}px-rem: field={field:?}, input={input:?}"
        );
        assert!(
            input.size.width >= minimum_usable_width,
            "email input retains space beyond its actual horizontal padding at {width}px / {rem}px-rem: input={input:?}, required={minimum_usable_width:?}"
        );
        if rem == 16. {
            assert!(
                input.size.width >= required_placeholder_width,
                "email input must fit the shaped caller placeholder plus its actual horizontal padding at {width}px: input={input:?}, required={required_placeholder_width:?}"
            );
        }
        assert!(
            field.right() <= action.left()
                || action.right() <= field.left()
                || field.bottom() <= action.top()
                || action.bottom() <= field.top(),
            "email field and Subscribe action cannot overlap at {width}px / {rem}px-rem: field={field:?}, action={action:?}"
        );
        assert!(
            action.left() >= px(0.) && action.right() <= px(width),
            "Subscribe action stays reachable at {width}px / {rem}px-rem: {action:?}"
        );
    }
}

#[gpui::test]
fn inline_form_clamps_to_a_narrow_allocated_parent_before_wrapping_its_action(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (_, vcx) = cx.add_window_view(|window, cx| InlineFormBoundary {
        input: cx.new(|cx| TextInput::new(window, cx)),
    });
    vcx.simulate_resize(size(px(390.), px(844.)));
    vcx.run_until_parked();
    let parent = vcx
        .debug_bounds("inline-form-boundary")
        .expect("180px allocated parent");
    let input = vcx
        .debug_bounds("input-root")
        .expect("native inline input");
    let action = vcx
        .debug_bounds("inline-form-child-1")
        .expect("native inline action");
    for (name, bounds) in [("input", input), ("action", action)] {
        assert!(
            bounds.left() >= parent.left() && bounds.right() <= parent.right(),
            "{name} must stay inside its 180px allocated parent: parent={parent:?}, child={bounds:?}"
        );
    }
    assert!(
        input.bottom() <= action.top(),
        "narrow parent wraps Subscribe after the input instead of overlapping: input={input:?}, action={action:?}"
    );
}
