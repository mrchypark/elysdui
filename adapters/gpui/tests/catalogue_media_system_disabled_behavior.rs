use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, screen: Screen) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn screen(kind: &str, disabled: bool) -> Screen {
    let props = match kind {
        "misc/LicenseViewer" => {
            json!({"disabled":disabled,"items":[{"label":"alpha","version":"1.0.0","license":"MIT","content":"license text"}]})
        }
        "misc/Quiz" => {
            json!({"disabled":disabled,"questions":[{"label":"Pick one","options":[{"label":"Yes","value":"yes"},{"label":"No","value":"no"}],"correctValue":"yes"}]})
        }
        "shell/AboutDialog" => {
            json!({"disabled":disabled,"label":"Example","value":"1.0","items":[{"label":"Website","url":"https://example.com"}]})
        }
        _ => unreachable!(),
    };
    let screen_id = format!("disabled-{}", kind.replace('/', "-"));
    serde_json::from_value(
        json!({"version":"1","id":screen_id,"root":{"id":"control","type":kind,"props":props}}),
    )
    .expect("valid media screen")
}

fn a11y(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| window.debug_a11y_tree_json().expect("a11y tree")))
        .expect("valid a11y json")
}

fn disabled_label(vcx: &mut gpui::VisualTestContext, label: &str) {
    assert!(
        a11y(vcx)["nodes"]
            .as_object()
            .expect("nodes")
            .values()
            .any(|node| node["aria"]["label"] == label && node["aria"]["disabled"] == true),
        "{label} must be exposed as disabled"
    );
}

fn disabled_copy_button(vcx: &mut gpui::VisualTestContext) {
    assert!(
        a11y(vcx)["nodes"]
            .as_object()
            .expect("nodes")
            .values()
            .any(|node| {
                node["aria"]["role"] == "Button"
                    && node["aria"]["label"]
                        .as_str()
                        .is_some_and(|label| label.eq_ignore_ascii_case("copy"))
                    && node["aria"]["disabled"] == true
            }),
        "Copy button must remain visible and exposed as disabled"
    );
}

fn quiz_choice(index: usize) -> &'static str {
    Box::leak(format!("radio-choice-{:?}", gpui::ElementId::from(("radio", index))).into_boxed_str())
}

#[gpui::test]
fn media_system_disabled_controls_are_inert_and_enabled_quiz_advances_once(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    load(&view, vcx, screen("misc/LicenseViewer", true));
    disabled_label(vcx, "alpha");
    vcx.simulate_keystrokes("down enter");
    vcx.run_until_parked();

    load(&view, vcx, screen("misc/Quiz", true));
    disabled_label(vcx, "Check");
    disabled_label(vcx, "Yes");
    let action = vcx.debug_bounds("quiz-action").expect("quiz action");
    vcx.simulate_click(action.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("quiz-pick-first").is_none(),
        "disabled Quiz must not enter its local nudge state"
    );

    load(&view, vcx, screen("shell/AboutDialog", true));
    disabled_label(vcx, "Website");
    disabled_copy_button(vcx);

    load(&view, vcx, screen("misc/Quiz", false));
    let action = vcx
        .debug_bounds("quiz-action")
        .expect("enabled quiz action");
    vcx.simulate_click(action.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("quiz-pick-first").is_some(),
        "enabled Quiz retains its normal one-press nudge behavior"
    );
    let yes = vcx
        .debug_bounds(quiz_choice(0))
        .expect("enabled Yes choice");
    vcx.simulate_click(yes.center(), Modifiers::none());
    vcx.run_until_parked();
    let check = vcx
        .debug_bounds("quiz-action")
        .expect("enabled quiz action after choosing Yes");
    vcx.simulate_click(check.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("quiz-row-Yes-true").is_some(),
        "enabled choice and Check must advance Quiz state"
    );
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}
