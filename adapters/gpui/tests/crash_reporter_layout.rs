use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, Modifiers, ParentElement, Render,
    ScrollDelta, ScrollEvent, ScrollSource, StatefulInteractiveElement, Styled, TestAppContext,
    TouchPhase, VisualTestContext, Window, point, px, size,
};
use serde_json::json;

struct CrashScrollHost(Entity<CatalogueView>);

impl Render for CrashScrollHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
            .id("crash-scroll-host")
            .debug_selector(|| "crash-scroll-host".into())
            .size_full()
            .overflow_y_scroll()
            .child(self.0.clone())
    }
}

fn screen(label: &str, report: &str, disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "crash-layout",
        "root": {
            "id": "crash",
            "type": "shell/CrashReporter",
            "props": {
                "label": label,
                "content": "The report says where it stopped. Sending it helps fix it.",
                "value": report,
                "details": true,
                "copyAction": "caller-copy",
                "action": "caller-send",
                "actionLabel": "Send diagnostic",
                "dismissAction": "caller-dismiss",
                "disabled": disabled
            }
        }
    }))
    .expect("valid CrashReporter screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    screen: Screen,
    width: f32,
    rem: f32,
) -> (Entity<CatalogueView>, &'a mut VisualTestContext) {
    let view = cx.update(|cx| cx.new(|_| CatalogueView::new()));
    let (_, vcx) = cx.add_window_view({
        let view = view.clone();
        move |window, _| {
            window.set_rem_size(px(rem));
            CrashScrollHost(view)
        }
    });
    vcx.simulate_resize(size(px(width), px(820.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn reveal(vcx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    for _ in 0..24 {
        let viewport = vcx
            .debug_bounds("crash-scroll-host")
            .expect("actual crash scroll viewport");
        let bounds = vcx.debug_bounds(selector).expect("CrashReporter control");
        if viewport.contains(&bounds.center()) {
            return bounds;
        }
        let delta = if bounds.center().y < viewport.top() {
            240.
        } else {
            -240.
        };
        vcx.simulate_event(ScrollEvent {
            source: ScrollSource::Pointer,
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
        });
        for _ in 0..4 {
            vcx.run_until_parked();
            vcx.update(|window, _| window.refresh());
        }
    }
    panic!("control {selector} must be reachable through the actual scroll viewport");
}

#[gpui::test]
fn crash_reporter_uses_verbatim_titles_and_declared_actions(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (label, title_selector) in [
        ("Caller crash", "shell-crash-title-Caller crash"),
        (
            "Ely quit unexpectedly",
            "shell-crash-title-Ely quit unexpectedly",
        ),
    ] {
        let (view, vcx) = load(
            cx,
            screen(label, "Exception Type: EXC_BAD_ACCESS", false),
            390.,
            16.,
        );
        assert!(
            vcx.debug_bounds(title_selector).is_some(),
            "the AX Heading must use the caller title verbatim: {label}"
        );

        let details = reveal(vcx, "shell-crash-details-hide");
        vcx.simulate_click(details.center(), Modifiers::none());
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds("shell-crash-details-show").is_some(),
            "the template's details disclosure must change from Hide to Show"
        );

        let copy = reveal(vcx, "shell-crash-copy");
        vcx.simulate_click(copy.center(), Modifiers::none());
        vcx.run_until_parked();
        assert_eq!(
            vcx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("Exception Type: EXC_BAD_ACCESS")
        );

        for selector in ["shell-crash-send-Send diagnostic", "shell-crash-dismiss"] {
            let control = reveal(vcx, selector);
            vcx.simulate_click(control.center(), Modifiers::none());
            vcx.run_until_parked();
        }
        vcx.read_entity(&view, |view, _| {
            let actions: Vec<_> = view
                .events()
                .iter()
                .filter(|event| event.node_id == "crash" && event.event == "ely:action")
                .map(|event| event.value.clone())
                .collect();
            assert_eq!(
                actions,
                vec![
                    json!({"action": "caller-copy", "text": "Exception Type: EXC_BAD_ACCESS"}),
                    json!({"action": "caller-send", "text": "Exception Type: EXC_BAD_ACCESS"}),
                    json!("caller-dismiss")
                ]
            );
        });
    }
}

#[gpui::test]
fn crash_reporter_disabled_controls_stay_visible_and_inert(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = load(cx, screen("Caller crash", "caller report", true), 390., 16.);
    vcx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("sentinel".into())));
    for selector in [
        "shell-crash-details-hide",
        "shell-crash-copy",
        "shell-crash-send-Send diagnostic",
        "shell-crash-dismiss",
    ] {
        let control = reveal(vcx, selector);
        vcx.simulate_click(control.center(), Modifiers::none());
        vcx.run_until_parked();
    }
    assert_eq!(
        vcx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("sentinel")
    );
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn crash_reporter_reveals_actions_by_scrolling_when_max_font_overflows(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let label =
        "A caller supplied crash title with enough words to require scrolling at maximum font size";
    let (_, vcx) = load(
        cx,
        screen(label, "Exception Type: EXC_BAD_ACCESS", false),
        390.,
        16. * 53. / 17.,
    );
    let viewport = vcx
        .debug_bounds("crash-scroll-host")
        .expect("actual crash scroll viewport");
    let send = reveal(vcx, "shell-crash-send-Send diagnostic");
    assert!(
        viewport.contains(&send.center()),
        "the actual scroll viewport must expose the send action after scrolling"
    );
}
