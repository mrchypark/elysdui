use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"editor-tabs-compact", "root":{
            "id":"tabs", "type":"navigation/EditorTabs", "props":{
                "value":"cargo", "addLabel":"New source file", "items":[
                    {"label":"Cargo.toml", "value":"cargo", "pinnable":true,
                     "closable":true, "content":"Manifest settings"},
                    {"label":"main.rs", "value":"main", "closable":true,
                     "content":"fn main() {}"},
                    {"label":"README.md", "value":"readme", "disabled":true,
                     "closable":true, "content":"Read me first"}
                ]
            }
        }
    }))
    .expect("valid EditorTabs compact screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn inside(bounds: gpui::Bounds<gpui::Pixels>, width: f32) {
    assert!(
        bounds.left() >= px(0.) && bounds.right() <= px(width),
        "control stays inside the viewport: {bounds:?}"
    );
}

#[gpui::test]
fn editor_tabs_compact_controls_fit_and_picker_selects(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for (width, rem, compact) in [
        (402., 16., true),
        (820., 16., false),
        (402., 16. * 53. / 17., true),
        (820., 16. * 53. / 17., true),
    ] {
        let (view, vcx) = cx.add_window_view(|window, _| {
            window.set_rem_size(px(rem));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(1200.)));
        load(&view, vcx);

        let title = if compact {
            vcx.debug_bounds("editor-compact-select")
                .expect("full-width selected title picker")
        } else {
            vcx.debug_bounds("editor-tab-cargo")
                .expect("selected title in desktop tab strip")
        };
        let pin = vcx.debug_bounds("editor-pin-cargo").expect("selected Pin");
        let close = vcx
            .debug_bounds("editor-close-cargo")
            .expect("selected Close");
        let add = vcx.debug_bounds("editor-add").expect("Add");
        let content = vcx
            .debug_bounds("editor-selected-content")
            .expect("selected content");
        for bounds in [title, pin, close, add, content] {
            inside(bounds, width);
        }
        assert!(
            pin.right() <= close.left() || close.right() <= pin.left()
                || pin.bottom() <= close.top()
                || close.bottom() <= pin.top(),
            "Pin and Close do not overlap: {pin:?}, {close:?}"
        );
        assert!(
            pin.right() <= add.left() || add.right() <= pin.left()
                || pin.bottom() <= add.top()
                || add.bottom() <= pin.top(),
            "Pin and Add do not overlap: {pin:?}, {add:?}"
        );
        assert!(
            close.right() <= add.left() || add.right() <= close.left()
                || close.bottom() <= add.top()
                || add.bottom() <= close.top(),
            "Close and Add do not overlap: {close:?}, {add:?}"
        );

        if compact {
            let actions = vcx
                .debug_bounds("editor-compact-actions")
                .expect("compact action flow");
            inside(title, width);
            inside(actions, width);
            assert!(
                actions.top() >= title.bottom(),
                "actions follow the selected title: {title:?}, {actions:?}"
            );
            assert!(
                content.top() >= actions.bottom(),
                "selected content follows compact controls: {actions:?}, {content:?}"
            );
            let before = vcx.read_entity(&view, |view, _| view.events().len());
            vcx.simulate_click(title.center(), Modifiers::none());
            vcx.run_until_parked();
            let disabled = vcx
                .debug_bounds("option-row-option-2")
                .expect("disabled README.md picker choice");
            inside(disabled, width);
            vcx.simulate_click(disabled.center(), Modifiers::none());
            vcx.run_until_parked();
            vcx.read_entity(&view, |view, _| {
                assert_eq!(
                    view.events().len(),
                    before,
                    "the picker retains per-item disabled behavior"
                )
            });
            let main = vcx
                .debug_bounds("option-row-option-1")
                .expect("main.rs picker choice");
            inside(main, width);
            vcx.simulate_click(main.center(), Modifiers::none());
            vcx.run_until_parked();
            vcx.read_entity(&view, |view, _| {
                let events = &view.events()[before..];
                assert_eq!(events.len(), 1);
                assert_eq!(events[0].event, "ely:change");
                assert_eq!(
                    events[0].value,
                    json!({"name":"tab", "value":"main", "selected":true})
                );
            });
        } else {
            assert!(vcx.debug_bounds("editor-compact-select").is_none());
            assert!(vcx.debug_bounds("editor-tab-cargo").is_some());
        }
    }
}
