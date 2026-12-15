use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(kind: &str, props: Value) -> Screen {
    serde_json::from_value(json!({"version":"1", "id":"pin-contract", "root":{
        "id":"pin", "type":kind, "props":props
    }})).unwrap()
}
fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, kind: &str, props: Value) {
    vcx.update(|window,cx| view.update(cx,|view,cx| view.load_screen(screen(kind,props),window,cx).unwrap()));
    vcx.run_until_parked();
}
#[gpui::test]
fn pin_uses_items_initial_digits_label_and_partial_changes(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view,vcx)=cx.add_window_view(|_,_|CatalogueView::new());
    vcx.simulate_resize(size(px(402.),px(874.)));
    load(&view,vcx,"forms/PinInput",json!({"label":"Caller PIN","items":[9,8,7,6],"value":"a1b2"}));
    let label=vcx.debug_bounds("pin-visible-label").expect("caller label is visible");
    let first=vcx.debug_bounds("pin-cell-0").unwrap();
    assert!(label.bottom() <= first.top(), "label must flow above PIN cells");
    assert!(vcx.debug_bounds("pin-cell-3").is_some());
    assert!(vcx.debug_bounds("pin-cell-4").is_none());
    assert!(vcx.debug_bounds("pin-glyph-1").is_some());
    vcx.read_entity(&view,|view,_|{assert_eq!(view.value("pin"),Some(&json!("12")));assert!(view.events().is_empty());});
    let tree:Value=serde_json::from_str(&vcx.update(|w,_|w.debug_a11y_tree_json().unwrap())).unwrap();
    assert!(tree["nodes"].as_object().unwrap().values().any(|n|n["aria"]["label"]=="Caller PIN"));
    let cell=vcx.debug_bounds("pin-cell-0").unwrap();
    vcx.simulate_click(cell.center(),Modifiers::none());
    vcx.simulate_keystrokes("3");vcx.run_until_parked();
    vcx.read_entity(&view,|view,_|{assert_eq!(view.value("pin"),Some(&json!("123")));assert_eq!(view.events().last().unwrap().value,json!("123"));});
    vcx.simulate_keystrokes("backspace");vcx.run_until_parked();
    vcx.read_entity(&view,|view,_|assert_eq!(view.value("pin"),Some(&json!("12"))));
}
#[gpui::test]
fn forms_default_four_and_raw_empty_pin_has_no_focus(cx:&mut TestAppContext){
    cx.update(init_for_tests);
    let(view,vcx)=cx.add_window_view(|_,_|CatalogueView::new());
    load(&view,vcx,"forms/PinInput",json!({}));
    assert!(vcx.debug_bounds("pin-cell-3").is_some());assert!(vcx.debug_bounds("pin-cell-4").is_none());
    load(&view,vcx,"basic/pin-input",json!({"items":[],"value":"raw"}));
    assert!(vcx.debug_bounds("pin-cell-0").is_none());
    assert!(vcx.update(|w,cx|{w.focus_next(cx);w.focused(cx)}).is_none());
    vcx.read_entity(&view,|v,_|assert_eq!(v.value("pin"),Some(&json!("raw"))));
}

#[gpui::test]
fn replacement_seed_does_not_emit_and_same_seed_preserves_local_edits(cx:&mut TestAppContext){
    cx.update(init_for_tests);
    let(view,vcx)=cx.add_window_view(|_,_|CatalogueView::new());
    load(&view,vcx,"forms/PinInput",json!({"value":"1234"}));
    vcx.read_entity(&view,|v,_|assert!(v.events().is_empty()));
    load(&view,vcx,"forms/PinInput",json!({"value":"9876"}));
    vcx.read_entity(&view,|v,_|{assert!(v.events().is_empty(),"caller seed is not a user edit");assert_eq!(v.value("pin"),Some(&json!("9876")));});
    assert!(vcx.debug_bounds("pin-glyph-3").is_some());
}
