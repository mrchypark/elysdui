use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn open_screen<'a>(
    children: Value,
    cx: &'a mut TestAppContext,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    cx.update(|cx| {
        init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let screen: Screen = serde_json::from_value(json!({
        "version": "1",
        "id": "new-components-render",
        "root": {
            "id": "root",
            "type": "layout/Stack",
            "children": children
        }
    }))
    .expect("valid screen");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen, window, cx).unwrap();
        });
    });
    vcx.simulate_resize(size(px(900.), px(900.)));
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn layout_and_display_components_render_with_real_ely_widgets(cx: &mut TestAppContext) {
    let (_view, vcx) = open_screen(
        json!([
            {
                "id": "pg-container",
                "type": "basic/page-container",
                "props": {"width": "wide"},
                "children": [
                    {
                        "id": "pg-header",
                        "type": "basic/page-header",
                        "props": {"title": "Deployments", "badge": "Live", "meta": "Production"}
                    },
                    {
                        "id": "flt-bar",
                        "type": "basic/filter-bar",
                        "props": {"ariaLabel": "Filter controls"},
                        "children": [
                            {"id": "flt-in", "type": "basic/input", "props": {"name": "q", "ariaLabel": "Filter"}},
                            {"id": "reset-btn", "type": "basic/button", "props": {"label": "Reset"}}
                        ]
                    },
                    {
                        "id": "frm-grid",
                        "type": "basic/form-grid",
                        "props": {"columns": 2},
                        "children": [
                            {"id": "f1", "type": "basic/input", "props": {"name": "name", "ariaLabel": "Name"}},
                            {"id": "f2", "type": "basic/input", "props": {"name": "email", "ariaLabel": "Email"}}
                        ]
                    },
                    {
                        "id": "av-group",
                        "type": "basic/avatar-group",
                        "props": {
                            "max": 2,
                            "size": "sm",
                            "items": [
                                {"label": "Ada Lovelace", "text": "AL"},
                                {"label": "Grace Hopper", "text": "GH"},
                                {"label": "Alan Turing", "text": "AT"}
                            ]
                        }
                    },
                    {
                        "id": "st-dot",
                        "type": "basic/status-dot",
                        "props": {"status": "online", "label": "Healthy", "pulse": true}
                    },
                    {
                        "id": "spin",
                        "type": "basic/spinner",
                        "props": {"size": "md", "label": "Syncing"}
                    },
                    {
                        "id": "skel",
                        "type": "basic/skeleton",
                        "props": {"lines": 3}
                    },
                    {
                        "id": "btn-grp",
                        "type": "basic/button-group",
                        "children": [
                            {"id": "bg-a", "type": "basic/button", "props": {"label": "Day"}},
                            {"id": "bg-b", "type": "basic/button", "props": {"label": "Week"}}
                        ]
                    },
                    {
                        "id": "in-grp",
                        "type": "basic/input-group",
                        "props": {"prefix": "https://", "suffix": ".dev"},
                        "children": [
                            {"id": "in-grp-field", "type": "basic/input", "props": {"name": "domain", "ariaLabel": "Domain", "placeholder": "app"}}
                        ]
                    }
                ]
            }
        ]),
        cx,
    );

    for selector in [
        "cat-page-container-pg-container",
        "cat-page-header-pg-header",
        "cat-filter-bar-flt-bar",
        "cat-form-grid-frm-grid",
        "cat-avatar-group-av-group",
        "cat-status-dot-st-dot",
        "cat-spinner-spin",
        "cat-skeleton-skel",
        "cat-button-group-btn-grp",
        "cat-input-group-in-grp",
    ] {
        assert!(
            vcx.debug_bounds(selector).is_some(),
            "expected rendered bounds for {selector}"
        );
    }
}

#[gpui::test]
fn interactive_new_components_emit_events_and_update_state(cx: &mut TestAppContext) {
    let (view, vcx) = open_screen(
        json!([
            {
                "id": "seg",
                "type": "basic/segmented-control",
                "props": {
                    "value": "day",
                    "options": [
                        {"value": "day", "label": "Day"},
                        {"value": "week", "label": "Week"}
                    ]
                }
            },
            {
                "id": "sel-card",
                "type": "basic/selectable-card",
                "props": {
                    "type": "checkbox",
                    "label": "Enable backups",
                    "description": "Daily snapshot",
                    "checked": false
                }
            },
            {
                "id": "sel-group",
                "type": "basic/selectable-card-group",
                "props": {
                    "type": "radio",
                    "columns": 2,
                    "value": "starter",
                    "options": [
                        {"value": "starter", "label": "Starter", "description": "Free tier"},
                        {"value": "pro", "label": "Pro", "description": "Team plan"}
                    ]
                }
            },
            {
                "id": "bnr",
                "type": "basic/banner",
                "props": {
                    "variant": "warning",
                    "title": "Maintenance",
                    "content": "Scheduled window",
                    "dismissible": true
                }
            },
            {
                "id": "adlg",
                "type": "basic/alert-dialog",
                "props": {
                    "title": "Delete project",
                    "description": "This cannot be undone.",
                    "confirmLabel": "Delete"
                }
            },
            {
                "id": "drw",
                "type": "basic/drawer",
                "props": {
                    "title": "Bottom sheet",
                    "side": "bottom",
                    "label": "Open bottom drawer",
                    "content": "Drawer details"
                }
            }
        ]),
        cx,
    );

    assert!(vcx.debug_bounds("cat-seg-seg").is_some());
    assert!(vcx.debug_bounds("cat-banner-bnr").is_some());
    assert!(vcx.debug_bounds("cat-alert-dialog-adlg").is_some());

    // Toggle CheckboxCard (`basic/selectable-card`)
    let card_bounds = vcx
        .debug_bounds("cat-sel-card-sel-card")
        .expect("selectable card bounds");
    vcx.simulate_click(card_bounds.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events()
                .iter()
                .any(|e| e.node_id == "sel-card" && e.event == "change" && e.value == json!(true)),
            "selectable-card toggle did not emit change=true: {:?}",
            view.events()
        );
    });

    // Select second RadioCard in `basic/selectable-card-group`
    let pro_card = vcx
        .debug_bounds("cat-sel-group-sel-group-1")
        .expect("second selectable card in group");
    vcx.simulate_click(pro_card.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().iter().any(|e| e.node_id == "sel-group"
                && e.event == "change"
                && e.value == json!("pro")),
            "selectable-card-group did not emit change='pro': {:?}",
            view.events()
        );
    });

    // Open `basic/drawer` with `side="bottom"`
    let drw_trigger = vcx
        .debug_bounds("cat-sheet-open-drw")
        .expect("drawer trigger");
    vcx.simulate_click(drw_trigger.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events()
                .iter()
                .any(|e| e.node_id == "drw" && e.event == "change" && e.value == json!(true)),
            "bottom drawer did not emit open change=true: {:?}",
            view.events()
        );
    });
}

#[gpui::test]
fn sidebar_context_header_and_detail_subbar_render_and_emit_actions(cx: &mut TestAppContext) {
    let (view, vcx) = open_screen(
        json!([
            {
                "id": "ctx-hdr",
                "type": "basic/sidebar-context-header",
                "props": {
                    "backHref": "/w/demo/studio",
                    "backLabel": "←",
                    "title": "Documents",
                    "actions": "+"
                }
            },
            {
                "id": "det-sub",
                "type": "basic/detail-subbar",
                "props": {
                    "backHref": "/w/demo/decisions",
                    "backLabel": "List",
                    "title": "Decision #42",
                    "meta": "Confirmed",
                    "prevHref": "/w/demo/decisions/41",
                    "nextHref": "/w/demo/decisions/43"
                }
            }
        ]),
        cx,
    );

    assert!(
        vcx.debug_bounds("cat-sidebar-context-header-ctx-hdr")
            .is_some()
    );
    assert!(vcx.debug_bounds("cat-detail-subbar-det-sub").is_some());

    let ctx_back = vcx
        .debug_bounds("cat-sidebar-context-header-back-ctx-hdr")
        .expect("sidebar-context-header back button bounds");
    vcx.simulate_click(ctx_back.center(), Modifiers::none());
    vcx.run_until_parked();

    let prev_btn = vcx
        .debug_bounds("cat-detail-subbar-prev-det-sub")
        .expect("detail-subbar prev button bounds");
    vcx.simulate_click(prev_btn.center(), Modifiers::none());
    vcx.run_until_parked();

    let next_btn = vcx
        .debug_bounds("cat-detail-subbar-next-det-sub")
        .expect("detail-subbar next button bounds");
    vcx.simulate_click(next_btn.center(), Modifiers::none());
    vcx.run_until_parked();

    vcx.read_entity(&view, |view, _| {
        assert!(
            view.events().iter().any(|e| {
                e.node_id == "ctx-hdr"
                    && e.event == "ely:action"
                    && e.value == json!("/w/demo/studio")
            }),
            "sidebar-context-header back click missing: {:?}",
            view.events()
        );
        assert!(
            view.events().iter().any(|e| {
                e.node_id == "det-sub"
                    && e.event == "ely:action"
                    && e.value == json!("/w/demo/decisions/41")
            }),
            "detail-subbar prev click missing: {:?}",
            view.events()
        );
        assert!(
            view.events().iter().any(|e| {
                e.node_id == "det-sub"
                    && e.event == "ely:action"
                    && e.value == json!("/w/demo/decisions/43")
            }),
            "detail-subbar next click missing: {:?}",
            view.events()
        );
    });
}
