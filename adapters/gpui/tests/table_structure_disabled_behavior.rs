use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "table-structure-disabled",
        "root": {"id": "table", "type": "devtools/TableStructureEditor", "props": {
            "disabled": disabled,
            "devtools": {"fields": [
                {"name": "id", "type": "int", "primary": true},
                {"name": "notes", "type": "text"}
            ]}
        }}
    }))
    .expect("valid lower-camel TableStructureEditor screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    disabled: bool,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(disabled), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn table_structure_editor_disabled_controls_are_inert_and_reenable_once(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(600.)));

    load(&view, vcx, true);
    let remove = vcx
        .debug_bounds("table-structure-remove-0")
        .expect("disabled Remove the field control");
    let add = vcx
        .debug_bounds("table-structure-add")
        .expect("disabled Add field control");
    vcx.simulate_click(remove.center(), Modifiers::none());
    vcx.simulate_click(add.center(), Modifiers::none());
    vcx.simulate_keystrokes("tab space enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty()));
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());

    let tree: Value = serde_json::from_str(&vcx.update(|window, _| {
        window.debug_a11y_tree_json().expect("accessibility tree")
    }))
    .expect("valid accessibility JSON");
    let controls: Vec<_> = tree["nodes"]
        .as_object()
        .expect("accessibility nodes")
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| {
            [
                "Name: id",
                "Name: notes",
                "Default: None",
                "Type",
                "Empty",
                "Key",
                "Remove the field",
                "Add field",
            ]
                .iter()
                .any(|label| aria["label"] == *label)
        })
        .collect();
    assert_eq!(
        controls.len(),
        13,
        "all six controls per field and the Add control remain exposed"
    );
    assert!(
        controls.iter().all(|aria| aria["disabled"] == true),
        "disabled table controls: {controls:?}"
    );

    load(&view, vcx, false);
    let add = vcx
        .debug_bounds("table-structure-add")
        .expect("enabled Add field control");
    assert!(add.top() >= px(0.) && add.bottom() <= px(600.), "enabled Add must be within viewport: {add:?}");
    vcx.refresh().unwrap();
    vcx.run_until_parked();
    assert_eq!(vcx.debug_bounds("table-structure-add"), Some(add), "responsive geometry must settle before the first click");
    vcx.simulate_click(add.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 2, "enabled Add emits the browser action/change pair");
        assert_eq!(view.events()[0].event, "ely:action");
        assert_eq!(view.events()[0].value, json!({
            "action": "edit-table-structure",
            "fields": [
                {"name": "id", "type": "int", "primary": true},
                {"name": "notes", "type": "text"},
                {"name": "field_1", "type": "text", "nullable": false}
            ]
        }));
        assert_eq!(view.events()[1].event, "ely:change");
        assert_eq!(view.events()[1].value["name"], "devtools");
    });
}
