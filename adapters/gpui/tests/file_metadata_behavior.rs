use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};
use serde_json::{Value, json};

fn screen(kind: &str) -> Screen {
    let entries = json!([
        {"name": "alpha.txt", "bytes": 4800, "size": "Caller 4.8 KB", "modified": "Caller later", "modifiedUnix": 99700},
        {"name": "beta.txt", "bytes": 20, "size": "20 B", "modified": "Caller earlier", "modifiedUnix": 99600},
        {"name": "empty-size.txt", "bytes": 4800, "size": "", "modified": "Caller blank size"},
        {"name": "missing.txt", "bytes": 30},
        {"name": "missing-bytes.txt", "modified": "Caller has no byte count"},
        {"name": "numeric-only.txt", "bytes": 35, "modifiedUnix": 99800},
        {"name": "rfc.txt", "bytes": 40, "modified": "2020-01-01T00:00:00Z"},
        {"name": "min-edge.txt", "bytes": 1, "modifiedUnix": -9223372036854775808i64},
        {"name": "negative-edge.txt", "bytes": 2, "modifiedUnix": -1000000000000000i64},
        {"name": "positive-edge.txt", "bytes": 3, "modifiedUnix": 1000000000000000i64},
        {"name": "max-edge.txt", "bytes": 4, "modifiedUnix": 9223372036854775807i64}
    ]);
    let props = match kind {
        "files/FileExplorer" => json!({
            "fileView": "list", "path": "Home", "directoryEntries": entries,
        }),
        "files/FileList" => json!({
            "fileView": "list", "breadcrumbs": [{"label": "Home"}], "directoryEntries": entries,
        }),
        _ => unreachable!("covered file renderer"),
    };
    serde_json::from_value(json!({
        "version": "1", "id": "file-metadata",
        "root": {"id": "files", "type": kind, "props": props}
    }))
    .expect("valid file metadata screen")
}

fn load(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    kind: &str,
) {
    vcx.update(|window, cx| {
        view.update(cx, |view, cx| view.load_screen(screen(kind), window, cx).unwrap())
    });
    vcx.run_until_parked();
}

fn a11y_tree(vcx: &mut gpui::VisualTestContext) -> Value {
    serde_json::from_str(&vcx.update(|window, _| {
        window
            .debug_a11y_tree_json()
            .expect("file metadata accessibility tree")
    }))
    .expect("valid accessibility JSON")
}

#[gpui::test]
fn file_renderers_preserve_modified_labels_and_sort_by_timestamp(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));

    for kind in ["files/FileExplorer", "files/FileList"] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.simulate_resize(size(px(820.), px(1_400.)));
        load(&view, vcx, kind);

        let tree = a11y_tree(vcx);
        for (name, expected) in [
            ("alpha.txt", "Caller later"), ("beta.txt", "Caller earlier"),
            ("rfc.txt", "2020-01-01T00:00:00Z"),
        ] {
            let row = tree["nodes"].as_object().unwrap().values()
                .find(|node| node["aria"]["role"] == "ListItem" && node["aria"]["label"].as_str() == Some(name))
                .expect("accessible file row");
            let description = row["aria"]["description"].as_str().unwrap_or_default();
            assert!(description.contains(expected), "{kind} row {name} preserves {expected:?} in its accessible description: {description:?}");
        }
        let alpha_row = tree["nodes"].as_object().unwrap().values()
            .find(|node| node["aria"]["role"] == "ListItem" && node["aria"]["label"].as_str() == Some("alpha.txt"))
            .expect("accessible caller-sized file row");
        assert!(
            alpha_row["aria"]["description"].as_str().unwrap_or_default().contains("Caller 4.8 KB"),
            "{kind} must retain caller size text rather than derive it from bytes"
        );
        for name in ["empty-size.txt"] {
            let row = tree["nodes"].as_object().unwrap().values()
                .find(|node| node["aria"]["role"] == "ListItem" && node["aria"]["label"].as_str() == Some(name))
                .expect("accessible blank-size file row");
            assert!(
                !row["aria"]["description"].as_str().unwrap_or_default().contains("4.7 KB"),
                "{kind} row {name} must not derive an explicit blank caller size"
            );
        }
        assert!(
            !tree.to_string().contains("years ago"),
            "{kind} must not derive relative display text from modifiedUnix or epoch fallback"
        );

        let alpha = vcx.debug_bounds("directory-entry-alpha.txt").expect("alpha row");
        let beta = vcx.debug_bounds("directory-entry-beta.txt").expect("beta row");
        assert!(alpha.top() < beta.top(), "{kind} initially sorts by name");
        assert!(alpha.size.width > px(0.) && alpha.size.height > px(0.), "{kind} caller-sized row has real geometry");

        let size = vcx.debug_bounds("directory-sort-Size").expect("Size sort header");
        vcx.simulate_click(size.center(), Modifiers::none());
        vcx.run_until_parked();
        let missing_bytes = vcx.debug_bounds("directory-entry-missing-bytes.txt").expect("missing-byte row");
        let min_edge = vcx.debug_bounds("directory-entry-min-edge.txt").expect("one-byte row");
        assert!(
            missing_bytes.top() < min_edge.top(),
            "{kind} uses zero, not an invented 1 KB, when bytes are absent"
        );

        let modified = vcx.debug_bounds("directory-sort-Modified").expect("Modified sort header");
        vcx.simulate_click(modified.center(), Modifiers::none());
        vcx.run_until_parked();

        let positions = [
            vcx.debug_bounds("directory-entry-min-edge.txt").expect("minimum raw timestamp row").top(),
            vcx.debug_bounds("directory-entry-negative-edge.txt").expect("negative raw timestamp row").top(),
            vcx.debug_bounds("directory-entry-empty-size.txt").expect("explicit blank size row").top(),
            vcx.debug_bounds("directory-entry-missing.txt").expect("missing timestamp row").top(),
            vcx.debug_bounds("directory-entry-beta.txt").expect("beta row").top(),
            vcx.debug_bounds("directory-entry-alpha.txt").expect("alpha row").top(),
            vcx.debug_bounds("directory-entry-numeric-only.txt").expect("numeric timestamp row").top(),
            vcx.debug_bounds("directory-entry-rfc.txt").expect("RFC timestamp row").top(),
            vcx.debug_bounds("directory-entry-positive-edge.txt").expect("positive raw timestamp row").top(),
            vcx.debug_bounds("directory-entry-max-edge.txt").expect("maximum raw timestamp row").top(),
        ];
        assert!(
            positions.windows(2).all(|pair| pair[0] < pair[1]),
            "{kind} keeps raw modifiedUnix ordering through invalid Jiff timestamps: {positions:?}"
        );
    }
}
