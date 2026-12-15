use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn props(view: &str) -> Value {
    json!({
        "breadcrumbs": [
            {"label": "Home", "value": "Home"},
            {"label": "Projects", "value": "Home/Projects"},
            {"label": "Atrium", "value": "Home/Projects/Atrium"}
        ],
        "directoryEntries": [
            {"folder": true, "name": "Design", "path": "Home/Projects/Atrium/Design"},
            {"folder": true, "name": "Unknown", "path": "Home/Projects/Atrium/Unknown"},
            {"bytes": 4800, "name": "Brief.md", "path": "Home/Projects/Atrium/Brief.md", "size": "4.8 KB"}
        ],
        "fileView": view,
        "levels": [
            {"name": "Home", "path": "Home", "entries": [{"folder": true, "name": "Projects", "path": "Home/Projects"}]},
            {"name": "Projects", "path": "Home/Projects", "entries": [{"folder": true, "name": "Atrium", "path": "Home/Projects/Atrium"}]},
            {"name": "Atrium", "path": "Home/Projects/Atrium", "entries": [
                {"folder": true, "name": "Design", "path": "Home/Projects/Atrium/Design"},
                {"folder": true, "name": "Unknown", "path": "Home/Projects/Atrium/Unknown"},
                {"bytes": 4800, "name": "Brief.md", "path": "Home/Projects/Atrium/Brief.md", "size": "4.8 KB"}
            ]},
            {"name": "Design", "path": "Home/Projects/Atrium/Design", "entries": [{"bytes": 2100, "name": "Palette.json", "path": "Home/Projects/Atrium/Design/Palette.json", "size": "2.1 KB"}]}
        ],
        "path": "Home/Projects/Atrium"
    })
}

fn screen(view: &str, disabled_ancestor: bool) -> Screen {
    let explorer = json!({"id": "files", "type": "files/FileExplorer", "props": props(view)});
    let root = if disabled_ancestor {
        json!({"id": "locked", "type": "layout/Card", "props": {"disabled": true}, "children": [explorer]})
    } else {
        explorer
    };
    serde_json::from_value(json!({"version": "1", "id": "file-explorer-contract", "root": root}))
        .expect("valid canonical FileExplorer fixture")
}

fn load(
    cx: &mut TestAppContext,
    screen: Screen,
) -> (gpui::Entity<CatalogueView>, &mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    cx.update(|cx| ely_gpui_component::theme::Theme::update(cx, |theme| theme.touch_mode = true));
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(820.), px(844.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn click(vcx: &mut gpui::VisualTestContext, selector: &'static str) {
    let bounds = vcx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    vcx.simulate_click(bounds.center(), Modifiers::none());
    vcx.run_until_parked();
}

fn event_values(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
) -> Vec<Value> {
    vcx.read_entity(view, |view, _| {
        view.events()
            .iter()
            .map(|event| event.value.clone())
            .collect()
    })
}

#[gpui::test]
fn file_explorer_switches_all_views_and_reports_raw_view_contracts(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, screen("list", false));
    assert!(
        vcx.debug_bounds("listing-name").is_some(),
        "starts in list view"
    );
    click(vcx, "segment icons");
    assert!(
        vcx.debug_bounds("file-grid").is_some(),
        "icons view is visible"
    );
    click(vcx, "segment columns");
    assert!(
        vcx.debug_bounds("file-columns").is_some(),
        "columns view is visible"
    );
    click(vcx, "segment list");
    assert!(
        vcx.debug_bounds("listing-name").is_some(),
        "list view returns"
    );
    assert_eq!(
        event_values(&view, vcx),
        vec![
            json!({"action":"set-file-view", "view":"icons"}),
            json!({"name":"fileView", "value":"icons"}),
            json!({"action":"set-file-view", "view":"columns"}),
            json!({"name":"fileView", "value":"columns"}),
            json!({"action":"set-file-view", "view":"list"}),
            json!({"name":"fileView", "value":"list"})
        ]
    );
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.values().is_empty(),
            "view changes remain local and do not become submitted form values"
        )
    });
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen("list", false), window, cx)
                .expect("reload FileExplorer")
        })
    });
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds("listing-name").is_some(),
        "a new screen generation restores its caller view instead of retained local state"
    );
}

#[gpui::test]
fn file_explorer_preserves_raw_paths_for_select_open_and_known_folder_navigation(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load(cx, screen("list", false));
    click(vcx, "list-item-Brief.md");
    click(vcx, "directory-open");
    click(vcx, "list-item-Design");
    click(vcx, "directory-open");
    assert!(
        vcx.debug_bounds("list-item-Palette.json").is_some(),
        "known folder updates visible entries"
    );
    assert_eq!(
        event_values(&view, vcx),
        vec![
            json!({"action":"select-file", "path":"Home/Projects/Atrium/Brief.md"}),
            json!({"action":"open-file", "path":"Home/Projects/Atrium/Brief.md"}),
            json!({"action":"select-file", "path":"Home/Projects/Atrium/Design"}),
            json!({"action":"navigate-file-path", "path":"Home/Projects/Atrium/Design"})
        ]
    );
}

#[gpui::test]
fn file_explorer_unknown_folder_requests_navigation_without_fabricating_entries(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load(cx, screen("list", false));
    click(vcx, "list-item-Unknown");
    click(vcx, "directory-open");
    assert!(
        vcx.debug_bounds("list-item-Brief.md").is_some(),
        "unknown path leaves the supplied directory visible while requesting host data"
    );
    assert!(vcx.debug_bounds("file-explorer-status").is_some());
    assert_eq!(
        event_values(&view, vcx),
        vec![
            json!({"action":"select-file", "path":"Home/Projects/Atrium/Unknown"}),
            json!({"action":"navigate-file-path", "path":"Home/Projects/Atrium/Unknown"})
        ]
    );
}

#[gpui::test]
fn columns_folder_selection_reports_select_before_raw_navigation(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, screen("columns", false));
    assert!(vcx.debug_bounds("file-columns-level-2").is_some());
    click(vcx, "list-item-Design");
    assert!(vcx.debug_bounds("list-item-Palette.json").is_some());
    assert_eq!(
        event_values(&view, vcx),
        vec![
            json!({"action":"select-file", "path":"Home/Projects/Atrium/Design"}),
            json!({"action":"navigate-file-path", "path":"Home/Projects/Atrium/Design"})
        ]
    );
}

#[gpui::test]
fn disabled_ancestor_keeps_file_explorer_controls_and_rows_inert(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, screen("icons", true));
    let before = vcx.read_entity(&view, |view, _| view.values().clone());
    click(vcx, "segment columns");
    click(vcx, "file-grid-tile-0");
    assert!(
        vcx.debug_bounds("file-grid").is_some(),
        "disabled explorer retains its current view"
    );
    vcx.read_entity(&view, |view, _| {
        assert!(view.events().is_empty());
        assert_eq!(
            view.values(),
            &before,
            "disabled explorer has no public local values"
        );
    });
}

#[gpui::test]
fn file_explorer_dispatches_raw_open_path_to_declared_host_binding(cx: &mut TestAppContext) {
    let mut explorer = serde_json::to_value(screen("list", false)).unwrap()["root"].clone();
    explorer["events"] = json!([{"on":"ely:action", "sourceAction":"open-file", "action":"open-caller", "target":"result", "payload":{
        "rawPath":{"path":"/path", "type":"string"}
    }}]);
    let screen: Screen = serde_json::from_value(json!({"version":"1", "id":"explorer-binding", "root":{
        "id":"root", "type":"basic/stack", "children":[{"id":"result", "type":"region"}, explorer]
    }})).unwrap();
    let (view, vcx) = load(cx, screen);
    click(vcx, "list-item-Brief.md");
    click(vcx, "directory-open");
    let actions = vcx.update(|_, cx| view.update(cx, |view, _| view.drain_actions()));
    assert_eq!(actions.len(), 1, "only the declared open action dispatches");
    assert_eq!(
        serde_json::to_value(&actions[0].payload).unwrap(),
        json!({"rawPath":"Home/Projects/Atrium/Brief.md"})
    );
    vcx.read_entity(&view, |view, _| {
        assert!(
            view.values().is_empty(),
            "selection is local and is not submitted form state"
        )
    });
}

#[gpui::test]
fn file_list_uses_the_same_raw_directory_selection_and_open_contract(cx: &mut TestAppContext) {
    let mut source = serde_json::to_value(screen("list", false)).unwrap();
    source["root"]["type"] = json!("files/FileList");
    let (view, vcx) = load(cx, serde_json::from_value(source).unwrap());
    click(vcx, "list-item-Brief.md");
    click(vcx, "directory-open");
    assert_eq!(
        event_values(&view, vcx),
        vec![
            json!({"action":"select-file", "path":"Home/Projects/Atrium/Brief.md"}),
            json!({"action":"open-file", "path":"Home/Projects/Atrium/Brief.md"})
        ]
    );
    click(vcx, "segment icons");
    assert!(vcx.debug_bounds("file-grid").is_some());
}

#[gpui::test]
fn directory_path_without_breadcrumbs_preserves_uri_routes(cx: &mut TestAppContext) {
    let source: Screen = serde_json::from_value(json!({"version":"1", "id":"uri-directory", "root":{
        "id":"files", "type":"files/FileExplorer", "props":{
            "path":"host://workspace/current", "fileView":"list", "directoryEntries":[
                {"name":"Docs", "path":"host://workspace/current/docs", "folder":true}
            ], "levels":[
                {"path":"host://workspace", "name":"Host Workspace", "entries":[{"name":"Current Folder", "folder":true, "path":"host://workspace/current"}]},
                {"path":"host://workspace/current", "name":"Current Folder", "entries":[{"name":"Docs", "path":"host://workspace/current/docs", "folder":true}]},
                {"path":"host://workspace/current/docs", "name":"Docs", "entries":[{"name":"Readme.txt", "path":"host://workspace/current/docs/readme"}]}
            ]
        }
    }})).unwrap();
    let (view, vcx) = load(cx, source);
    click(vcx, "list-item-Docs");
    click(vcx, "directory-open");
    assert!(vcx.debug_bounds("list-item-Readme.txt").is_some());
    assert_eq!(
        event_values(&view, vcx).last(),
        Some(&json!({"action":"navigate-file-path", "path":"host://workspace/current/docs"}))
    );
}

#[gpui::test]
fn explicit_empty_current_directory_does_not_fall_back_to_level_rows(cx: &mut TestAppContext) {
    let mut source = serde_json::to_value(screen("list", false)).unwrap();
    source["root"]["props"]["directoryEntries"] = json!([]);
    let (_, vcx) = load(cx, serde_json::from_value(source).unwrap());
    assert!(
        vcx.debug_bounds("list-item-Brief.md").is_none(),
        "explicit empty current rows are not replaced with the preloaded level's entries"
    );
}
