use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(disabled: bool) -> Screen {
    serde_json::from_value(json!({
        "version": "1",
        "id": "connection-manager-form-contract",
        "root": {
            "id": "connections",
            "type": "devtools/ConnectionManager",
            "props": {
                "disabled": disabled,
                "devtools": {
                    "connections": [
                        {"key": "primary", "name": "Primary", "engine": "PostgreSQL", "host": "db.primary", "port": 5432, "database": "catalogue", "user": "alice", "password": "secret", "tls": true},
                        {"key": "replica", "name": "Replica", "engine": "MySQL", "host": "db.replica", "port": 3306, "database": "readers", "user": "bob", "password": "hidden", "tls": false}
                    ],
                    "editing": {"key": "primary", "name": "Primary", "engine": "PostgreSQL", "host": "db.primary", "port": 5432, "database": "catalogue", "user": "alice", "password": "secret", "tls": true},
                    "test": {"state": "passed", "ms": 12.5}
                }
            }
        }
    }))
    .expect("valid ConnectionManager screen")
}

fn load<'a>(
    cx: &'a mut TestAppContext,
    disabled: bool,
) -> (gpui::Entity<CatalogueView>, &'a mut gpui::VisualTestContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(900.), px(1000.)));
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.load_screen(screen(disabled), window, cx)
                .expect("ConnectionManager screen loads")
        })
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn connection_manager_edits_the_local_form_and_emits_web_actions_with_current_connection(
    cx: &mut TestAppContext,
) {
    let (view, vcx) = load(cx, false);
    assert!(vcx.debug_bounds("connection-form").is_some(), "native form renders next to the list");
    assert!(vcx.debug_bounds("connection-form-test").is_some(), "test control renders");
    assert!(vcx.debug_bounds("connection-form-save").is_some(), "save control renders");
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().expect("a11y tree"));
    assert!(tree.contains("Connected in 12.5 ms"), "caller test status is rendered");

    let edit = vcx
        .debug_bounds("connection-Edit-replica")
        .expect("edit action for replica");
    vcx.simulate_click(edit.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty(), "Edit is local-only"));

    let save = vcx
        .debug_bounds("connection-form-save")
        .expect("save action after Edit");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("save action");
        assert_eq!(event.event, "ely:action");
        assert_eq!(event.value["action"], "save-connection");
        assert_eq!(event.value["connection"]["key"], "replica");
        assert_eq!(event.value["connection"]["engine"], "MySQL");
        assert_eq!(event.value["connection"]["host"], "db.replica");
        assert_eq!(event.value["connection"]["port"], 3306);
        assert_eq!(event.value["connection"]["tls"], false);
    });

    let test = vcx
        .debug_bounds("connection-form-test")
        .expect("test action after Edit");
    vcx.simulate_click(test.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("test action");
        assert_eq!(event.value["action"], "test-connection");
        assert_eq!(event.value["connection"]["key"], "replica");
    });

    let remove = vcx
        .debug_bounds("connection-Remove-primary")
        .expect("remove action");
    vcx.simulate_click(remove.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("remove action");
        assert_eq!(event.value, json!({"action": "remove-connection", "key": "primary"}));
    });
    let count = vcx.read_entity(&view, |view, _| view.events().len());
    let new = vcx.debug_bounds("connection-manager-new").expect("New action");
    vcx.simulate_click(new.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert_eq!(view.events().len(), count, "New only creates a local draft"));
    let name = vcx.debug_bounds("connection-form-input-name").expect("new connection name input");
    vcx.simulate_click(name.center(), Modifiers::none());
    vcx.simulate_input("Created");
    vcx.run_until_parked();
    let save = vcx.debug_bounds("connection-form-save").expect("new connection Save");
    vcx.simulate_click(save.center(), Modifiers::none());
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| {
        let event = view.events().last().expect("new connection save");
        assert_eq!(view.events().len(), count + 1);
        assert_eq!(event.value["connection"]["key"], "local-1", "editing does not consume new-connection serials");
        assert_eq!(event.value["connection"]["name"], "Created");
        assert_eq!(event.value["connection"]["host"], "localhost");
    });

}

#[gpui::test]
fn disabled_connection_manager_keeps_form_readable_but_inert(cx: &mut TestAppContext) {
    let (view, vcx) = load(cx, true);
    for selector in [
        "connection-Edit-primary",
        "connection-Remove-primary",
        "connection-form-test",
        "connection-form-save",
    ] {
        let control = vcx.debug_bounds(selector).expect("disabled control remains visible");
        vcx.simulate_click(control.center(), Modifiers::none());
    }
    vcx.simulate_keystrokes("tab space enter");
    vcx.run_until_parked();
    vcx.read_entity(&view, |view, _| assert!(view.events().is_empty(), "disabled actions emit nothing"));
    assert!(vcx.update(|window, cx| { window.focus_next(cx); window.focused(cx) }).is_none());

    let tree: Value = serde_json::from_str(
        &vcx.update(|window, _| window.debug_a11y_tree_json().expect("a11y tree")),
    )
    .expect("a11y JSON");
    for label in ["Test", "Save", "Use TLS"] {
        assert!(
            tree["nodes"].as_object().expect("a11y nodes").values().any(|node| {
                node["aria"]["label"] == label && node["aria"]["disabled"] == true
            }),
            "disabled {label} exposes native accessibility semantics"
        );
    }
}

#[gpui::test]
fn connection_form_reflows_host_port_and_actions_for_compact_max_font(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    for (width, rem, compact) in [
        (402., 16., true),
        (402., 16. * 53. / 17., true),
        (820., 16., false),
        (820., 16. * 53. / 17., true),
    ] {
        let (view, vcx) = cx.add_window_view(move |window, _| {
            window.set_rem_size(px(rem));
            CatalogueView::new()
        });
        vcx.simulate_resize(size(px(width), px(3000.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen(false), window, cx)
                    .expect("ConnectionManager screen loads")
            })
        });
        vcx.run_until_parked();
        let form = vcx.debug_bounds("connection-form").expect("form");
        let host = vcx.debug_bounds("connection-form-host").expect("host");
        let port = vcx.debug_bounds("connection-form-port").expect("port");
        let actions = vcx.debug_bounds("connection-form-actions").expect("actions");
        let test = vcx.debug_bounds("connection-form-test").expect("test");
        let save = vcx.debug_bounds("connection-form-save").expect("save");
        for bounds in [form, host, port, actions, test, save] {
            assert!(bounds.left() >= px(0.) && bounds.right() <= px(width), "control fits {width}px: {bounds:?}");
        }
        if compact {
            assert!(host.bottom() <= port.top(), "compact host and port stack");
            assert!(test.bottom() <= save.top(), "compact actions stack");
        } else {
            assert!(host.right() <= port.left(), "wide host and port share a row");
            assert!(test.right() <= save.left(), "wide actions share a row");
        }
    }
}

#[gpui::test]
fn connection_test_time_preserves_fractional_values_beyond_u32(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(900.), px(1800.)));
    let mut source = screen(false);
    source.root.props.get_mut("devtools").unwrap()["test"]["ms"] = json!(4294967296.5_f64);
    vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(source, window, cx).unwrap()));
    vcx.run_until_parked();
    let tree = vcx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(tree.contains("Connected in 4294967296.5 ms"), "elapsed time must not truncate or wrap: {tree}");
}
