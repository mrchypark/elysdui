use ely_gpui_component::init_for_tests;
use ely_gpui_component::theme::Theme;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(kind: &str, disabled: bool) -> Screen {
    let props = match kind {
        "shell/OfflineIndicator" => json!({"disabled":disabled,"showChoices":true,"state":"online"}),
        "shell/TabBar" => json!({"disabled":disabled,"selected":"two","items":[
            {"value":"one","label":"One"},{"value":"two","label":"Two","selected":true}]}),
        "shell/ZoomControl" => json!({"disabled":disabled,"percent":100}),
        "navigation/BackForwardNavigation" => json!({"disabled":disabled,"items":[
            {"value":"one","label":"One"},{"value":"two","label":"Two","selected":true}]}),
        _ => unreachable!(),
    };
    serde_json::from_value(json!({"version":"1","id":"shell-disabled","root":{"id":"control","type":kind,"props":props}})).unwrap()
}

fn load(view:&gpui::Entity<CatalogueView>,vcx:&mut gpui::VisualTestContext,kind:&str,disabled:bool) {
    vcx.update(|window,cx|view.update(cx,|view,cx|view.load_screen(screen(kind,disabled),window,cx).unwrap()));
    vcx.run_until_parked();
}

fn load_tab_bar(view:&gpui::Entity<CatalogueView>,vcx:&mut gpui::VisualTestContext,selected:&str,items:Value) {
    let screen:Screen=serde_json::from_value(json!({"version":"1","id":"tabbar-selection","root":{"id":"control","type":"shell/TabBar","props":{"selected":selected,"items":items}}})).unwrap();
    vcx.update(|window,cx|view.update(cx,|view,cx|view.load_screen(screen,window,cx).unwrap()));
    vcx.run_until_parked();
}

fn action_state(vcx:&mut gpui::VisualTestContext,label:&str)->(u64,bool,Vec<String>) {
    let tree:Value=serde_json::from_str(&vcx.update(|window,_|window.debug_a11y_tree_json().expect("shell accessibility tree"))).expect("valid accessibility JSON");
    let node=tree["nodes"].as_object().expect("accessibility nodes").values().find(|node|node["aria"]["label"].as_str()==Some(label)).unwrap_or_else(||panic!("{label}"));
    (node["accesskit_id"].as_str().expect("live AX ID").parse().expect("numeric AX ID"),node["aria"]["disabled"].as_bool().unwrap_or(false),node["aria"]["on_action"].as_array().into_iter().flatten().filter_map(Value::as_str).map(ToOwned::to_owned).collect())
}

fn action_states(vcx:&mut gpui::VisualTestContext,label:&str)->Vec<(u64,bool,Vec<String>)> {
    let tree:Value=serde_json::from_str(&vcx.update(|window,_|window.debug_a11y_tree_json().expect("shell accessibility tree"))).expect("valid accessibility JSON");
    tree["nodes"].as_object().expect("accessibility nodes").values().filter(|node|node["aria"]["label"].as_str()==Some(label)).map(|node|(
        node["accesskit_id"].as_str().expect("live AX ID").parse().expect("numeric AX ID"),
        node["aria"]["disabled"].as_bool().unwrap_or(false),
        node["aria"]["on_action"].as_array().into_iter().flatten().filter_map(Value::as_str).map(ToOwned::to_owned).collect(),
    )).collect()
}

fn click_ax(vcx:&mut gpui::VisualTestContext,label:&str) {
    let (id,_,_)=action_state(vcx,label);
    vcx.update(|window,cx|window.simulate_a11y_action(gpui::accesskit::ActionRequest {action:gpui::AccessibleAction::Click,target_tree:gpui::accesskit::TreeId::ROOT,target_node:gpui::accesskit::NodeId(id),data:None},cx));
    vcx.run_until_parked();
}

fn click(vcx:&mut gpui::VisualTestContext,selector:&'static str) {
    let bounds=vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(),Modifiers::none());
    vcx.run_until_parked();
}

fn history_controls(vcx:&mut gpui::VisualTestContext)->Vec<(String,Option<bool>,bool)> {
    let tree:Value=serde_json::from_str(&vcx.update(|window,_|window.debug_a11y_tree_json().expect("history accessibility tree"))).expect("valid accessibility JSON");
    let mut controls:Vec<_>=tree["nodes"].as_object().expect("accessibility nodes").values().filter_map(|node|{
        let aria=&node["aria"];
        let label=aria["label"].as_str()?;
        (label=="Back"||label=="Forward").then(||(label.to_owned(),aria["disabled"].as_bool(),aria["on_action"].as_array().is_some_and(|actions|!actions.is_empty())))
    }).collect();
    controls.sort_by(|left,right|left.0.cmp(&right.0));
    controls
}

fn set_history_index(view:&gpui::Entity<CatalogueView>,vcx:&mut gpui::VisualTestContext,index:usize) {
    vcx.update(|_,cx|view.update(cx,|view,cx|view.set_value("control",json!(index),cx)));
    vcx.run_until_parked();
}

#[gpui::test]
fn shell_root_disabled_controls_are_pointer_inert(cx:&mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind, selector) in [
        ("shell/OfflineIndicator","segment online"),
        ("shell/TabBar","window-tab-one"),
    ] {
        let (view,vcx)=cx.add_window_view(|_,_|CatalogueView::new());
        vcx.simulate_resize(size(px(390.),px(844.)));
        load(&view,vcx,kind,true);
        let before=vcx.read_entity(&view,|view,_|view.events().len());
        let target=vcx.debug_bounds(selector).expect(selector);
        vcx.simulate_click(target.center(),Modifiers::none());
        vcx.run_until_parked();
        vcx.read_entity(&view,|view,_|assert_eq!(view.events().len(),before,"{kind} disabled event"));
        load(&view,vcx,kind,false);
        assert!(vcx.debug_bounds(selector).is_some(),"{kind} enabled control remains visible");
    }
}

#[gpui::test]
fn owned_zoom_uses_its_rendered_action_and_root_disabled_blocks_it(cx:&mut TestAppContext) {
    cx.update(init_for_tests);
    let (view,vcx)=cx.add_window_view(|_,_|CatalogueView::new());
    vcx.simulate_resize(size(px(390.),px(844.)));

    load(&view,vcx,"shell/ZoomControl",false);
    let (_,disabled,actions)=action_state(vcx,"zoom-in");
    assert!(!disabled&&actions.iter().any(|action|action=="Click"),"enabled zoom-in is actionable");
    click_ax(vcx,"zoom-in");
    vcx.read_entity(&view,|view,_|{
        assert_eq!(view.events().len(),1,"enabled zoom-in emits once");
        assert_eq!(view.events()[0].event,"change");
        assert_eq!(view.events()[0].value,json!(110));
    });

    load(&view,vcx,"shell/ZoomControl",true);
    let (_,disabled,actions)=action_state(vcx,"zoom-in");
    assert!(disabled&&!actions.iter().any(|action|action=="Click"||action=="Focus"),"disabled zoom-in has no AX action or focus");
    click_ax(vcx,"zoom-in");
    vcx.read_entity(&view,|view,_|assert!(view.events().is_empty(),"load_screen clears events and disabled zoom-in emits nothing"));
}

#[gpui::test]
fn active_tabbar_close_callbacks_stop_at_root_disabled(cx:&mut TestAppContext) {
    cx.update(init_for_tests);
    let (view,vcx)=cx.add_window_view(|_,_|CatalogueView::new());
    vcx.simulate_resize(size(px(390.),px(844.)));
    vcx.update(|_,cx|Theme::update(cx,|theme|theme.touch_mode=true));

    load(&view,vcx,"shell/TabBar",false);
    vcx.read_entity(&view,|view,_|assert_eq!(view.value("control"),Some(&json!("two")),"root selected state seeds the current tab value"));
    let closes=action_states(vcx,"x");
    assert_eq!(closes.len(),2,"each declared tab renders a close action");
    assert!(closes.iter().all(|(_,disabled,actions)|!disabled&&actions.iter().any(|action|action=="Click")),"enabled tab close actions are actionable");
    click(vcx,"window-tab-close-touch two");
    vcx.read_entity(&view,|view,_|{
        assert_eq!(view.events().len(),1,"enabled close emits once");
        assert_eq!(view.events()[0].event,"ely:action");
        assert_eq!(view.events()[0].value,json!({"close":"two"}),"close callback keeps its selected tab value");
    });

    load(&view,vcx,"shell/TabBar",true);
    let closes=action_states(vcx,"x");
    assert_eq!(closes.len(),2,"disabled close controls remain exposed");
    assert!(closes.iter().all(|(_,disabled,actions)|*disabled&&!actions.iter().any(|action|action=="Click"||action=="Focus")),"disabled close actions lose click and focus");
    click(vcx,"window-tab-close-touch two");
    vcx.read_entity(&view,|view,_|assert!(view.events().is_empty(),"load_screen clears events and disabled close emits nothing"));

    load(&view,vcx,"shell/TabBar",false);
    click(vcx,"window-tab-close-touch two");
    vcx.read_entity(&view,|view,_|assert_eq!(view.events().len(),1,"reenabled close emits once"));
}

#[gpui::test]
fn tabbar_root_selected_precedes_item_flags_and_reloads(cx:&mut TestAppContext) {
    cx.update(init_for_tests);
    let (view,vcx)=cx.add_window_view(|_,_|CatalogueView::new());
    vcx.simulate_resize(size(px(390.),px(844.)));

    load_tab_bar(&view,vcx,"two",json!([
        {"value":"one","label":"One"},{"value":"two","label":"Two"}
    ]));
    vcx.read_entity(&view,|view,_|assert_eq!(view.value("control"),Some(&json!("two")),"root selected seeds an unmarked TabBar"));

    let conflicting=json!([
        {"value":"one","label":"One","selected":true},{"value":"two","label":"Two"}
    ]);
    load_tab_bar(&view,vcx,"two",conflicting.clone());
    vcx.read_entity(&view,|view,_|assert_eq!(view.value("control"),Some(&json!("two")),"root selected takes precedence over item selected"));
    click(vcx,"window-tab-one");
    vcx.read_entity(&view,|view,_|assert_eq!(view.value("control"),Some(&json!("one")),"selecting a tab updates local state"));
    load_tab_bar(&view,vcx,"two",conflicting);
    vcx.read_entity(&view,|view,_|assert_eq!(view.value("control"),Some(&json!("two")),"reload restores the caller selected value"));
}

#[gpui::test]
fn history_root_disabled_transitions_keep_back_inert_then_reenable(cx:&mut TestAppContext) {
    cx.update(init_for_tests);
    let (view,vcx)=cx.add_window_view(|_,_|CatalogueView::new());
    vcx.simulate_resize(size(px(390.),px(844.)));

    load(&view,vcx,"navigation/BackForwardNavigation",false);
    let back=vcx.debug_bounds("history-back").expect("enabled Back");
    vcx.simulate_click(back.center(),Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view,|view,_|{
        assert_eq!(view.events().len(),1,"enabled Back emits once");
        assert_eq!(view.events()[0].event,"change");
        assert_eq!(view.events()[0].value,json!(0));
    });

    set_history_index(&view,vcx,1);
    load(&view,vcx,"navigation/BackForwardNavigation",true);
    assert_eq!(history_controls(vcx),vec![
        ("Back".into(),Some(true),false),
        ("Forward".into(),Some(true),false),
    ],"disabled history buttons remain exposed but have no actions");
    let before=vcx.read_entity(&view,|view,_|view.events().len());
    let back=vcx.debug_bounds("history-back").expect("disabled Back remains visible");
    vcx.simulate_click(back.center(),Modifiers::none());
    vcx.simulate_keystrokes("tab space enter");
    vcx.run_until_parked();
    assert!(vcx.update(|window,cx|{window.focus_next(cx);window.focused(cx)}).is_none(),"disabled history controls do not enter the tab order");
    vcx.read_entity(&view,|view,_|assert_eq!(view.events().len(),before,"disabled pointer and keyboard actions emit nothing"));

    load(&view,vcx,"navigation/BackForwardNavigation",false);
    let back=vcx.debug_bounds("history-back").expect("reenabled Back");
    vcx.simulate_click(back.center(),Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view,|view,_|{
        assert_eq!(view.events().len(),before+1,"reenabled Back emits once");
        assert_eq!(view.events().last().expect("reenabled event").value,json!(0));
    });
}
