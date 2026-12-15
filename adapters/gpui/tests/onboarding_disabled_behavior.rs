use std::io::Read;

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use flate2::read::GzDecoder;
use gpui::{AppContext, Modifiers, ParentElement, TestAppContext, px, size};
use serde::Deserialize;
use serde_json::{Map, Value, json};

#[derive(Deserialize)]
struct Fixture { name: String, props: Map<String, Value> }

fn generated_props(kind:&str,disabled:bool)->Value {
    let mut decoder=GzDecoder::new(&include_bytes!("../../gohtmx/testdata/catalogue_fixtures.json.gz")[..]);
    let mut raw=Vec::new();
    decoder.read_to_end(&mut raw).expect("decompress generated fixture");
    let mut props=serde_json::from_slice::<Vec<Fixture>>(&raw).expect("parse generated fixtures").into_iter().find(|fixture|fixture.name==kind).expect("generated fixture").props;
    props.insert("disabled".into(),json!(disabled));
    Value::Object(props)
}

fn screen(kind: &str, disabled: bool) -> Screen {
    let props = match kind {
        "onboarding/Checklist" => json!({"disabled":disabled,"items":[
            {"value":"profile","label":"Profile"},{"value":"team","label":"Team"}]}),
        "onboarding/HelpPanel" => generated_props(kind,disabled),
        "onboarding/OnboardingWizard" => json!({"disabled":disabled,"items":[
            {"label":"Name your workspace","text":"It shows in the sidebar."},{"label":"Bring your team","text":"Add an address now, or later."}]}),
        "onboarding/Coachmark" => json!({"disabled":disabled,"label":"Coachmark","text":"Tip"}),
        _ => unreachable!(),
    };
    serde_json::from_value(json!({"version":"1","id":"onboarding-disabled",
        "root":{"id":"control","type":kind,"props":props}})).unwrap()
}

fn load(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, kind: &str, disabled: bool) {
    vcx.update(|window,cx| view.update(cx,|view,cx| view.load_screen(screen(kind,disabled),window,cx).unwrap()));
    vcx.run_until_parked();
}

fn set_selection(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext, value: Value) {
    vcx.update(|_,cx| view.update(cx,|view,cx| view.set_value("control",value,cx)));
    vcx.run_until_parked();
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(),Modifiers::none());
    vcx.run_until_parked();
}

fn a11y_tree(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window,_|window.debug_a11y_tree_json().unwrap())).unwrap()
}

fn ax(vcx: &mut gpui::VisualTestContext, label: &str) -> Value {
    let tree=a11y_tree(vcx);
    tree["nodes"].as_object().unwrap().values().find(|n|n["aria"]["label"]==label).cloned().expect(label)
}

fn click_ax(vcx:&mut gpui::VisualTestContext,label:&str) {
    let node=ax(vcx,label);
    let id=node["accesskit_id"].as_str().expect("live AX ID").parse().expect("numeric AX ID");
    vcx.update(|window,cx|window.simulate_a11y_action(gpui::accesskit::ActionRequest {action:gpui::AccessibleAction::Click,target_tree:gpui::accesskit::TreeId::ROOT,target_node:gpui::accesskit::NodeId(id),data:None},cx));
    vcx.run_until_parked();
}

#[gpui::test]
fn onboarding_root_true_false_reload_preserves_content_ax_and_callbacks(cx:&mut TestAppContext) {
    cx.update(init_for_tests);
    for (kind,selector,label) in [
        ("onboarding/Checklist",Some("setup-start-profile"),"Start"),
        ("onboarding/HelpPanel",Some("help-contact"),"Contact support"),
        ("onboarding/OnboardingWizard",None,"Next"),
        ("onboarding/Coachmark",Some("hotspot-dot"),"Try it"),
    ] {
        let (view,vcx)=cx.add_window_view(|_,_|CatalogueView::new());
        vcx.simulate_resize(size(px(390.),px(844.)));
        load(&view,vcx,kind,true);
        if kind=="onboarding/HelpPanel" {
            set_selection(&view,vcx,json!("start"));
            assert!(vcx.debug_bounds("help-back").is_some(),"disabled HelpPanel keeps the selected article content visible");
        }
        if let Some(selector)=selector {
            assert!(vcx.debug_bounds(selector).is_some(),"{kind} content remains visible");
        }
        let control=ax(vcx,label);
        assert_eq!(control["aria"]["disabled"],true);
        assert!(!control["aria"]["on_action"].as_array().is_some_and(|actions|actions.iter().any(|action|action=="Focus")),"{kind} disabled AX control is excluded from focus");
        let before=vcx.read_entity(&view,|view,_|view.events().len());
        if let Some(selector)=selector { click(vcx,selector); } else { click_ax(vcx,label); }
        vcx.read_entity(&view,|view,_|assert_eq!(view.events().len(),before,"{kind} disabled callback"));
        load(&view,vcx,kind,false);
        assert_eq!(ax(vcx,label)["aria"]["disabled"],false);
    }
}

#[gpui::test]
fn disabled_help_wizard_and_hotspot_block_real_actions_and_close_on_reload(cx:&mut TestAppContext) {
    cx.update(init_for_tests);
    let (view,vcx)=cx.add_window_view(|_,_|CatalogueView::new());
    vcx.simulate_resize(size(px(390.),px(844.)));

    load(&view,vcx,"onboarding/OnboardingWizard",false);
    assert_eq!(ax(vcx,"Next")["aria"]["disabled"],false,"enabled Next is rendered and available");
    click_ax(vcx,"Next");
    vcx.read_entity(&view,|view,_|assert_eq!(view.value("control"),Some(&json!(1))));
    load(&view,vcx,"onboarding/OnboardingWizard",true);
    set_selection(&view,vcx,json!(1));
    let before=vcx.read_entity(&view,|view,_|view.events().len());
    click_ax(vcx,"Back");
    click_ax(vcx,"Finish");
    click(vcx,"onboarding-skip");
    vcx.read_entity(&view,|view,_|assert_eq!(view.events().len(),before,"Back/Next/Finish/Skip inert"));

    load(&view,vcx,"onboarding/HelpPanel",true);
    set_selection(&view,vcx,json!("start"));
    let help_before=vcx.read_entity(&view,|view,_|view.events().len());
    for selector in ["help-back","help-contact","help-shortcuts"] { click(vcx,selector); }
    vcx.read_entity(&view,|view,_|assert_eq!(view.events().len(),help_before,"Help back/footer/link state inert"));

    load(&view,vcx,"onboarding/Coachmark",false);
    assert!(a11y_tree(vcx)["frame"]["tab_stop_count"].as_u64().is_some_and(|count|count>0),"enabled Coachmark exposes its interactive controls to tab focus");
    click(vcx,"hotspot-dot");
    assert!(vcx.debug_bounds("popover-panel").is_some(),"enabled hotspot opens");
    load(&view,vcx,"onboarding/Coachmark",true);
    assert!(vcx.debug_bounds("popover-panel").is_none(),"disabled reload closes hotspot");
    click(vcx,"hotspot-dot");
    assert!(vcx.debug_bounds("popover-panel").is_none(),"disabled hotspot remains closed after pointer input");
    assert_eq!(a11y_tree(vcx)["frame"]["tab_stop_count"],json!(0),"disabled Coachmark controls, including the hotspot, are excluded from tab focus");
}
