use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::json;

#[gpui::test]
fn basic_nav_tree_renders_subgroups_and_non_toggling_header_actions(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "nav-tree-subgroups",
        "root": {
            "id": "ws-nav",
            "type": "basic/nav-tree",
            "props": {
                "ariaLabel": "Workspace",
                "items": [
                    {"label": "Inbox", "href": "#inbox", "count": "3"}
                ],
                "groups": [
                    {
                        "label": "Panels",
                        "count": "2",
                        "open": true,
                        "actions": "+ New folder",
                        "subgroups": [
                            {
                                "label": "Sales Folder",
                                "count": "1",
                                "open": true,
                                "actions": "Share",
                                "items": [
                                    {"label": "Pipeline Panel", "href": "#pipeline", "current": true}
                                ]
                            },
                            {
                                "label": "Archive Folder",
                                "collapsed": true,
                                "items": [
                                    {"label": "Legacy Panel", "href": "#legacy"}
                                ]
                            }
                        ],
                        "items": [
                            {"label": "Overview", "href": "#overview"}
                        ]
                    }
                ]
            }
        }
    }))
    .expect("valid basic/nav-tree screen");

    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(320.), px(640.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();

    let tree_bounds = vcx
        .debug_bounds("cat-nav-tree-ws-nav")
        .expect("nav-tree renders");
    let sub_bounds = vcx
        .debug_bounds("nav-subgroup")
        .expect("nested subgroup renders");
    let new_folder = vcx
        .debug_bounds("nav-action-+ New folder")
        .expect("group header action renders");
    let share_sales = vcx
        .debug_bounds("nav-action-Share")
        .expect("subgroup header action renders");
    assert!(sub_bounds.left() > tree_bounds.left());

    // Clicking header actions triggers ely:action without collapsing either group or subgroup.
    vcx.simulate_click(new_folder.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.simulate_click(share_sales.center(), Modifiers::none());
    vcx.run_until_parked();

    assert!(
        vcx.debug_bounds("nav-action-Share").is_some(),
        "clicking group/subgroup actions must keep Panels and Sales Folder open"
    );

    let events = vcx.read_entity(&view, |view, _| view.events().to_vec());
    let actions: Vec<String> = events
        .iter()
        .filter(|e| e.event == "ely:action")
        .filter_map(|e| e.value.as_str().map(ToOwned::to_owned))
        .collect();
    assert_eq!(actions, vec!["+ New folder", "Share"]);
}
