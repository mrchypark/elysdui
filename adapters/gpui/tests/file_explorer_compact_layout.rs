use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{
    px, size, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    TestAppContext,
};
use serde_json::json;

struct CompactHost(Entity<CatalogueView>);

impl Render for CompactHost {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
            .id("file-explorer-compact-host")
            .debug_selector(|| "file-explorer-compact-host".into())
            .size_full()
            .px(px(37.))
            .child(self.0.clone())
    }
}

#[gpui::test]
fn explorer_long_filename_stays_within_its_row_at_normal_and_max_fonts(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(|cx| Theme::update(cx, |theme| theme.touch_mode = true));
    let long_name = "zebra-archive-with-a-deliberately-long-filename.pdf";

    for (width, rem) in [
        (402., 16.),
        (402., 16. * 53. / 17.),
        (820., 16.),
        (820., 16. * 53. / 17.),
    ] {
        for mode in ["icons", "list", "columns"] {
            let (host, vcx) = cx.add_window_view(move |window, cx| {
                window.set_rem_size(px(rem));
                CompactHost(cx.new(|_| CatalogueView::new()))
            });
            let view = vcx.read_entity(&host, |host, _| host.0.clone());
            vcx.simulate_resize(size(px(width), px(10_000.)));
            let screen: Screen = serde_json::from_value(json!({
                "version": "1",
                "id": "files-height",
                "root": {
                    "id": "files",
                    "type": "files/FileExplorer",
                    "props": {
                        "fileView": mode,
                        "path": "Home",
                        "directoryEntries": [
                            {"name": "alpha.md", "bytes": 128, "size": "128 B"},
                            {"name": "beta.md", "bytes": 256, "size": "256 B"},
                            {"name": long_name, "bytes": 512, "size": "512 B"}
                        ]
                    }
                }
            }))
            .unwrap();
            vcx.update(|window, cx| {
                view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
            });
            vcx.run_until_parked();

            let host = vcx.debug_bounds("file-explorer-compact-host").unwrap();
            let outer = vcx.debug_bounds("cat-screen-root").unwrap();
            let inner = vcx.debug_bounds("file-explorer").unwrap();
            assert!(
                outer.left() >= host.left() + px(37.)
                    && outer.right() <= host.right() - px(37.),
                "{mode}/{width}/{rem}: catalogue root must use the host's actual horizontal padding: {outer:?} vs {host:?}"
            );
            assert!(
                inner.bottom() <= outer.bottom(),
                "{mode}/{width}/{rem}: explorer content must contribute to page scroll extent: {inner:?} vs {outer:?}"
            );
            let (label, row) = if mode == "icons" {
                (
                    vcx.debug_bounds("file-name 2").unwrap(),
                    vcx.debug_bounds("file-grid-tile-2").unwrap(),
                )
            } else {
                (
                    vcx.debug_bounds(
                        "list-title-zebra-archive-with-a-deliberately-long-filename.pdf",
                    )
                    .unwrap(),
                    vcx.debug_bounds(
                        "list-item-zebra-archive-with-a-deliberately-long-filename.pdf",
                    )
                    .unwrap(),
                )
            };
            assert!(
                label.left() >= row.left() && label.right() <= row.right(),
                "{mode}/{width}/{rem}: long filename label must stay within its row: {label:?} vs {row:?}"
            );
            assert!(
                row.bottom() <= inner.bottom(),
                "{mode}/{width}/{rem}: long filename row must contribute to page scroll extent: {row:?} vs {inner:?}"
            );
            if mode == "columns" {
                let viewport = vcx.debug_bounds("file-columns").unwrap();
                let column = vcx.debug_bounds("file-columns-level-0").unwrap();
                assert!(
                    column.left() >= viewport.left() && column.right() <= viewport.right(),
                    "{width}/{rem}: first columns level must fit its horizontal viewport: {column:?} vs {viewport:?}"
                );
                assert!(
                    row.left() >= column.left() && row.right() <= column.right(),
                    "{width}/{rem}: long filename row must fit the first columns level: {row:?} vs {column:?}"
                );
                assert!(
                    label.left() >= column.left() && label.right() <= column.right(),
                    "{width}/{rem}: ellipsized long filename must fit the first columns level: {label:?} vs {column:?}"
                );
                assert!(
                    viewport.left() >= outer.left() && viewport.right() <= outer.right(),
                    "{width}/{rem}: columns viewport must fit the measured padded catalogue root: {viewport:?} vs {outer:?}"
                );
            }
            if mode == "list" {
                let metadata = vcx
                    .debug_bounds(
                        "directory-metadata-zebra-archive-with-a-deliberately-long-filename.pdf",
                    )
                    .unwrap();
                assert!(
                    metadata.left() >= row.left() && metadata.right() <= row.right(),
                    "{width}/{rem}: size and date metadata must fit the filename row: {metadata:?} vs {row:?}"
                );
                assert!(
                    metadata.top() >= label.bottom(),
                    "{width}/{rem}: metadata must follow the filename instead of taking its inline width: {metadata:?} vs {label:?}"
                );
            }
            assert!(inner.size.height > px(0.));
        }
    }
}
