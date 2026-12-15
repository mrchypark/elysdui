use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "table-structure-contract",
        "root": {"id": "table", "type": "devtools/TableStructureEditor", "props": {
            "devtools": {
                "fields": [
                    {"name": "id", "type": "uuid", "nullable": false, "primary": true, "default": "gen_random_uuid()"},
                    {"name": "project_id", "type": "uuid", "nullable": true, "ref": {"table": "projects", "field": "id"}}
                ],
                "indexes": [
                    {"name": "project_id_idx", "fields": ["project_id"], "unique": false, "method": "btree"},
                    {"name": "id_unique", "fields": ["id"], "unique": true, "method": "btree"}
                ]
            }
        }}
    }))
    .expect("valid lower-camel TableStructureEditor contract screen")
}

#[gpui::test]
fn table_structure_emits_full_field_and_index_action_payloads(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(700.), px(4000.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
    });
    vcx.run_until_parked();

    let add = vcx.debug_bounds("table-structure-add").expect("Add field control");
    vcx.refresh().unwrap();
    vcx.run_until_parked();
    assert_eq!(vcx.debug_bounds("table-structure-add"), Some(add), "geometry settles before Add");
    vcx.simulate_click(add.center(), Modifiers::none());
    vcx.run_until_parked();
    let second_add = vcx
        .debug_bounds("table-structure-add")
        .expect("Add field control after first insertion");
    vcx.simulate_click(second_add.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 4);
        assert_eq!(view.events()[2].event, "ely:action");
        assert_eq!(view.events()[2].value, json!({
            "action": "edit-table-structure",
            "fields": [
                {"name": "id", "type": "uuid", "nullable": false, "primary": true, "default": "gen_random_uuid()"},
                {"name": "project_id", "type": "uuid", "nullable": true, "ref": {"table": "projects", "field": "id"}},
                {"name": "field_1", "type": "text", "nullable": false},
                {"name": "field_2", "type": "text", "nullable": false}
            ]
        }), "the second edit keeps the first new field and source metadata");
        assert_eq!(view.events()[3].event, "ely:change");
        assert_eq!(view.events()[3].value["value"]["fields"], view.events()[2].value["fields"]);
    });

    let remove = vcx
        .debug_bounds("table-structure-remove-2")
        .expect("Remove the first locally added field");
    vcx.simulate_click(remove.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 6);
        assert_eq!(view.events()[4].value, json!({
            "action": "edit-table-structure",
            "fields": [
                {"name": "id", "type": "uuid", "nullable": false, "primary": true, "default": "gen_random_uuid()"},
                {"name": "project_id", "type": "uuid", "nullable": true, "ref": {"table": "projects", "field": "id"}},
                {"name": "field_2", "type": "text", "nullable": false}
            ]
        }), "removal preserves the surviving source field metadata");
    });

    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(), window, cx).unwrap())
    });
    vcx.run_until_parked();
    let reset_add = vcx.debug_bounds("table-structure-add").expect("Add after server reload");
    vcx.simulate_click(reset_add.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 2, "server load starts a new event generation");
        assert_eq!(view.events()[0].value["fields"].as_array().unwrap().len(), 3, "server fields replace the local draft");
    });

    let name = vcx
        .debug_bounds("table-structure-index-name")
        .expect("index name input");
    vcx.simulate_click(name.center(), Modifiers::none());
    vcx.simulate_input("current_idx");
    vcx.run_until_parked();
    let field_picker = vcx
        .debug_bounds("multi-select-root")
        .expect("index fields picker");
    vcx.simulate_click(field_picker.center(), Modifiers::none());
    vcx.run_until_parked();
    let id_field = vcx
        .debug_bounds("option-row-option-0")
        .expect("id index field option");
    vcx.simulate_click(id_field.center(), Modifiers::none());
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("multi-chip-0").is_some(),
        "the selected id field must be retained before Create"
    );
    assert!(vcx.debug_bounds("option-list").is_some(), "multi-select remains open after toggling");
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("option-list").is_none(), "Escape closes the multi-select popup");
    let create = vcx
        .debug_bounds("table-structure-create-index")
        .expect("enabled Create index control");
    vcx.simulate_click(create.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 3);
        assert_eq!(view.events()[2].value, json!({
            "action": "create-index",
            "index": {"name": "current_idx", "fields": ["id"], "unique": false, "method": "btree"}
        }));
    });

    let current_add = vcx.debug_bounds("table-structure-add").expect("Add after index create");
    vcx.simulate_click(current_add.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 5);
        assert_eq!(view.events()[3].value["fields"], json!([
            {"name": "id", "type": "uuid", "nullable": false, "primary": true, "default": "gen_random_uuid()"},
            {"name": "project_id", "type": "uuid", "nullable": true, "ref": {"table": "projects", "field": "id"}},
            {"name": "field_1", "type": "text", "nullable": false},
            {"name": "field_2", "type": "text", "nullable": false}
        ]), "field edits after create retain the current draft and source metadata");
    });

    let drop = vcx
        .debug_bounds("table-structure-drop-index-project_id_idx")
        .expect("Drop project_id_idx control");
    vcx.simulate_click(drop.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 6);
        assert_eq!(view.events()[5].event, "ely:action");
        assert_eq!(view.events()[5].value, json!({
            "action": "drop-index",
            "name": "project_id_idx"
        }));
    });

    let second_drop = vcx
        .debug_bounds("table-structure-drop-index-id_unique")
        .expect("remaining index uses the current local index draft");
    vcx.simulate_click(second_drop.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 7);
        assert_eq!(view.events()[6].value, json!({
            "action": "drop-index",
            "name": "id_unique"
        }));
    });

    let created_drop = vcx
        .debug_bounds("table-structure-drop-index-current_idx")
        .expect("locally created index remains in the current draft");
    vcx.simulate_click(created_drop.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert_eq!(view.events().len(), 8);
        assert_eq!(view.events()[7].value, json!({
            "action": "drop-index",
            "name": "current_idx"
        }));
    });
}
