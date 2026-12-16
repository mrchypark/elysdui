use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "playground-settings",
        "root": {
            "id": "playground",
            "type": "tooling/PlaygroundPanel",
            "props": {
                "playgrounds": [{
                    "knobs": [
                        {"name": "variant", "type": "choice", "options": [
                            {"label": "Primary", "selected": false},
                            {"label": "Danger", "selected": true}
                        ]},
                        {"name": "size", "type": "choice", "options": [
                            {"label": "Sm", "selected": false},
                            {"label": "Lg", "selected": true}
                        ]},
                        {"name": "disabled", "type": "toggle", "value": disabled},
                        {"name": "loading", "type": "toggle", "value": false},
                        {"name": "value", "type": "number", "value": 0.75, "min": 0, "max": 1, "step": 0.25}
                    ]
                }]
            }
        }
    }))
    .expect("valid PlaygroundPanel screen")
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, disabled: bool) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx).unwrap()
        })
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn playground_preview_emits_selected_settings(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(640.), px(480.)));
    load(&view, &mut vcx, false);

    let preview = vcx
        .debug_bounds("playground-preview")
        .expect("playground preview");
    vcx.simulate_click(preview.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 1);
        assert_eq!(view.events()[0].event, "ely:action");
        assert_eq!(
            view.events()[0].value,
            json!({
                "action": "preview",
                "settings": {
                    "disabled": false,
                    "loading": false,
                    "size": "Lg",
                    "value": 0.75,
                    "variant": "Danger"
                }
            })
        );
    });
}

#[gpui::test]
fn playground_disabled_setting_blocks_preview_action(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, mut vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(640.), px(480.)));
    load(&view, &mut vcx, true);

    let preview = vcx
        .debug_bounds("playground-preview")
        .expect("disabled playground preview");
    vcx.simulate_click(preview.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
}

#[gpui::test]
fn repeated_knob_names_keep_all_settings(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let mut s = screen(false);
    s.root.props.insert(
        "playgrounds".into(),
        json!([{"knobs":[
 {"name":"a","type":"toggle","value":false},
 {"name":"a_2","type":"toggle","value":true},
 {"name":"a","type":"toggle","value":true}]}]),
    );
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|w, cx| view.update(cx, |v, cx| v.load_screen(s, w, cx).unwrap()));
    vcx.run_until_parked();
    let at = vcx.debug_bounds("playground-preview").unwrap().center();
    vcx.simulate_click(at, Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |v, _| {
        assert_eq!(
            v.events()[0].value["settings"],
            json!({"a":false,"a_2":true,"a_3":true})
        )
    });
}
