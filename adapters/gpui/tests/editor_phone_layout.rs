use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px};
use serde_json::json;

fn settings_screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "editor-phone-layout",
        "root": {
            "id": "settings",
            "type": "editor/SettingsEditor",
            "props": {
                "groups": [{
                    "label": "Editor",
                    "settings": [{
                        "key": "editor.language.used.for.caller.code",
                        "label": "Language",
                        "description": "Language used for caller code.",
                        "value": "go",
                        "choices": ["go", "rust"]
                    }, {
                        "key": "editor.indent.width",
                        "label": "Indent width",
                        "description": "Spaces used to indent new lines.",
                        "type": "number",
                        "value": 4,
                        "min": 1,
                        "max": 8
                    }]
                }]
            }
        }
    }))
    .expect("valid settings editor screen")
}

#[gpui::test]
fn settings_editor_stacks_property_controls_at_phone_width_and_keeps_wide_layout(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);

    for width in [390., 820.] {
        for rem in [px(16.), px(16. * 53. / 17.)] {
            let (phone_view, mut phone) = cx.add_window_view(move |window, _| {
                window.set_rem_size(rem);
                CatalogueView::new()
            });
            phone.simulate_resize(gpui::size(px(width), px(844.)));
            phone.update(|window, cx| {
                assert_eq!(window.viewport_size(), gpui::size(px(width), px(844.)));
                assert_eq!(window.rem_size(), rem);
                phone_view.update(cx, |view, cx| {
                    view.load_screen(settings_screen(), window, cx).unwrap()
                });
            });
            phone.run_until_parked();

            let description = phone
                .debug_bounds("editor-settings-description-0-0")
                .expect("phone description");
            let title = phone
                .debug_bounds("editor-settings-title-0-0")
                .expect("phone title and key");
            let select = phone.debug_bounds("field-root").expect("phone select");
            let number = phone.debug_bounds("number-root").expect("phone number");
            assert!(
                description.size.width >= px(160.),
                "description must not collapse to character-width at {rem:?}: {description:?}"
            );
            assert!(
                title.left() >= px(0.) && title.right() <= px(width),
                "title and key must wrap before viewport overflow at {rem:?}: {title:?}"
            );
            assert!(
                select.left() >= px(0.) && select.right() <= px(width),
                "the real select must remain inside the phone viewport at {rem:?}: {select:?}"
            );
            assert!(
                number.left() >= px(0.) && number.right() <= px(width),
                "the real number control must remain inside the phone viewport at {rem:?}: {number:?}"
            );
        }
    }

    let (wide_view, mut wide) = cx.add_window_view(|_, _| CatalogueView::new());
    wide.simulate_resize(gpui::size(px(800.), px(844.)));
    wide.update(|window, cx| {
        assert_eq!(window.viewport_size(), gpui::size(px(800.), px(844.)));
        wide_view.update(cx, |view, cx| {
            view.load_screen(settings_screen(), window, cx).unwrap()
        });
    });
    wide.run_until_parked();
    assert!(wide.debug_bounds("editor-settings-section-0").is_some());
}
