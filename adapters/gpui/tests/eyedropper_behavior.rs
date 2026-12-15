use std::{cell::Cell, rc::Rc};

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, Rgba, TestAppContext};
use serde_json::json;

fn screen(disabled: bool, readonly: bool) -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"color-sampling",
        "root":{"id":"color", "type":"forms/EyeDropper", "props":{
            "name":"accent", "value":"#123456", "actionLabel":"Sample accent",
            "disabled":disabled, "readonly":readonly
        }}
    }))
    .unwrap()
}

#[gpui::test]
fn eyedropper_uses_the_host_result_and_keeps_cancel_and_disabled_values(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    for (disabled, readonly, result) in [
        (
            false,
            false,
            Some(Rgba {
                r: 1.,
                g: 0.,
                b: 0.,
                a: 1.,
            }),
        ),
        (false, false, None),
        (
            true,
            false,
            Some(Rgba {
                r: 1.,
                g: 0.,
                b: 0.,
                a: 1.,
            }),
        ),
        (
            false,
            true,
            Some(Rgba {
                r: 1.,
                g: 0.,
                b: 0.,
                a: 1.,
            }),
        ),
    ] {
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let (view, vcx) = cx.add_window_view(move |_, _| {
            CatalogueView::new().on_color_picker(move |request, _| {
                assert!((request.initial.r - 18. / 255.).abs() < 0.001);
                count.set(count.get() + 1);
                gpui::Task::ready(Ok(result))
            })
        });
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen(disabled, readonly), window, cx)
                    .unwrap()
            })
        });
        vcx.run_until_parked();
        let bounds = vcx
            .debug_bounds("catalogue-eyedropper-color")
            .expect("screen color button");
        vcx.simulate_click(bounds.center(), Modifiers::none());
        vcx.run_until_parked();
        let enabled = !disabled && !readonly;
        assert_eq!(calls.get(), usize::from(enabled));
        vcx.read_entity(&view, |view, _| {
            let expected = if enabled && result.is_some() {
                "#ff0000"
            } else {
                "#123456"
            };
            assert_eq!(view.value("color"), Some(&json!(expected)));
            let changes: Vec<_> = view
                .events()
                .iter()
                .filter(|event| event.event == "change")
                .collect();
            assert_eq!(changes.len(), usize::from(enabled && result.is_some()));
            if enabled {
                let request = view
                    .events()
                    .iter()
                    .find(|event| event.event == "ely:action")
                    .expect("sample-color request");
                assert_eq!(request.value["action"], "sample-color");
            } else {
                assert!(view.events().is_empty());
            }
        });
    }
}

#[gpui::test]
fn eyedropper_discards_a_result_after_the_screen_is_replaced(cx: &mut TestAppContext) {
    use std::{
        cell::RefCell,
        future::poll_fn,
        task::{Poll, Waker},
    };
    cx.update(init_for_tests);
    let ready = Rc::new(Cell::new(false));
    let waiter: Rc<RefCell<Option<Waker>>> = Rc::default();
    let (gate, wake) = (ready.clone(), waiter.clone());
    let (view, vcx) = cx.add_window_view(move |_, _| {
        CatalogueView::new().on_color_picker(move |_, cx| {
            let (gate, wake) = (gate.clone(), wake.clone());
            cx.foreground_executor().spawn(async move {
                poll_fn(move |cx| {
                    if gate.get() {
                        Poll::Ready(Ok(Some(Rgba {
                            r: 1.,
                            g: 0.,
                            b: 0.,
                            a: 1.,
                        })))
                    } else {
                        *wake.borrow_mut() = Some(cx.waker().clone());
                        Poll::Pending
                    }
                })
                .await
            })
        })
    });
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(false, false), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
    let button = vcx.debug_bounds("catalogue-eyedropper-color").unwrap();
    vcx.simulate_click(button.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(false, false), window, cx).unwrap()
        })
    });
    ready.set(true);
    waiter
        .borrow_mut()
        .take()
        .expect("host result is pending")
        .wake();
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.value("color"), Some(&json!("#123456")));
        assert!(
            view.events().is_empty(),
            "the old picker cannot alter a new screen generation"
        );
    });
}
