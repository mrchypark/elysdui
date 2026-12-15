use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{Bounds, Pixels, TestAppContext, px, size};
use serde_json::json;

const STAGED: &str = "src/very-long-staged-change-name.rs";
const UNSTAGED: &str = "src/very-long-unstaged-change-name.rs";

fn screen() -> Screen {
    serde_json::from_value(json!({
        "version": "1", "id": "git-changes-compact-layout",
        "root": {"id": "changes", "type": "git/ChangesList", "props": {
            "stagedChanges": [{"path": STAGED, "status": "modified"}],
            "changes": [{"path": UNSTAGED, "status": "modified"}]
        }}
    }))
    .expect("valid ChangesList compact-layout screen")
}

fn contains(outer: Bounds<Pixels>, inner: Bounds<Pixels>, name: &str) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "{name} must fit its row: {inner:?} in {outer:?}"
    );
}

#[gpui::test]
fn changes_list_stacks_compact_metadata_and_actions_without_clipping_controls(
    cx: &mut TestAppContext,
) {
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
        vcx.simulate_resize(size(px(width), px(844.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen(), window, cx).unwrap()
            })
        });
        vcx.run_until_parked();

        for (
            row_selector,
            status_selector,
            name_selector,
            folder_selector,
            metadata_selector,
            action_lane_selector,
            actions,
        ) in [
            (
                "changes-row-Staged-src/very-long-staged-change-name.rs",
                "changes-status-Staged-src/very-long-staged-change-name.rs",
                "changes-name-Staged-src/very-long-staged-change-name.rs",
                "changes-folder-Staged-src/very-long-staged-change-name.rs",
                "changes-metadata-Staged-src/very-long-staged-change-name.rs",
                "changes-actions-Staged-src/very-long-staged-change-name.rs",
                [
                    "changes-open-Staged-src/very-long-staged-change-name.rs",
                    "changes-unstage-Staged-src/very-long-staged-change-name.rs",
                    "",
                ],
            ),
            (
                "changes-row-Unstaged-src/very-long-unstaged-change-name.rs",
                "changes-status-Unstaged-src/very-long-unstaged-change-name.rs",
                "changes-name-Unstaged-src/very-long-unstaged-change-name.rs",
                "changes-folder-Unstaged-src/very-long-unstaged-change-name.rs",
                "changes-metadata-Unstaged-src/very-long-unstaged-change-name.rs",
                "changes-actions-Unstaged-src/very-long-unstaged-change-name.rs",
                [
                    "changes-open-Unstaged-src/very-long-unstaged-change-name.rs",
                    "changes-discard-Unstaged-src/very-long-unstaged-change-name.rs",
                    "changes-stage-Unstaged-src/very-long-unstaged-change-name.rs",
                ],
            ),
        ] {
            let row = vcx.debug_bounds(row_selector).expect("changes row");
            let status = vcx.debug_bounds(status_selector).expect("status badge");
            let name = vcx.debug_bounds(name_selector).expect("filename lane");
            let folder = vcx.debug_bounds(folder_selector).expect("folder lane");
            let metadata = vcx.debug_bounds(metadata_selector).expect("metadata lane");
            let action_lane = vcx.debug_bounds(action_lane_selector).expect("action lane");

            for (name, bounds) in [
                ("filename", name),
                ("metadata", metadata),
                ("actions", action_lane),
            ] {
                contains(row, bounds, name);
                assert!(
                    bounds.left() >= px(0.) && bounds.right() <= px(width),
                    "{name} must remain within the {width}px viewport: {bounds:?}"
                );
            }
            assert!(
                name.right() <= action_lane.left() || name.bottom() <= action_lane.top(),
                "filename and action lane must not overlap at {width}px/{rem}px: {name:?}, {action_lane:?}"
            );
            if compact {
                assert!(
                    metadata.bottom() <= action_lane.top(),
                    "compact metadata must flow above actions at {width}px/{rem}px: {metadata:?}, {action_lane:?}"
                );
                assert!(
                    status.right() <= name.left()
                        && status.top() <= name.bottom()
                        && name.top() <= status.bottom(),
                    "compact status and filename must share one row at {width}px/{rem}px: {status:?}, {name:?}"
                );
                assert!(
                    folder.top() >= name.bottom() && folder.top() - name.bottom() <= px(8.),
                    "compact folder must follow the filename with a physical 8px-or-less gap at {width}px/{rem}px: {name:?}, {folder:?}"
                );
                assert!(
                    action_lane.top() - metadata.bottom() <= px(8.),
                    "compact actions must follow metadata with a physical 8px-or-less gap at {width}px/{rem}px: {metadata:?}, {action_lane:?}"
                );
            } else {
                assert!(
                    metadata.right() <= action_lane.left(),
                    "wide metadata and actions must remain side by side at {width}px/{rem}px: {metadata:?}, {action_lane:?}"
                );
            }
            for selector in actions.into_iter().filter(|selector| !selector.is_empty()) {
                let action = vcx.debug_bounds(selector).expect("action control");
                contains(row, action, selector);
                assert!(
                    action.left() >= px(0.) && action.right() <= px(width),
                    "{selector} must remain within the {width}px viewport: {action:?}"
                );
            }
        }

        for status in [
            "changes-status-Staged-src/very-long-staged-change-name.rs",
            "changes-status-Unstaged-src/very-long-unstaged-change-name.rs",
        ] {
            let badge = vcx.debug_bounds(status).expect("status badge");
            assert!(
                badge.size.width < px(width / 2.),
                "status letter must retain intrinsic width: {badge:?}"
            );
        }

        for (heading_selector, count_selector, controls_selector, bulk_selector) in [
            (
                "changes-heading-Staged",
                "changes-count-Staged",
                "changes-header-controls-Staged",
                "changes-all-Staged",
            ),
            (
                "changes-heading-Unstaged",
                "changes-count-Unstaged",
                "changes-header-controls-Unstaged",
                "changes-all-Unstaged",
            ),
        ] {
            let heading = vcx.debug_bounds(heading_selector).expect("section heading");
            let controls = vcx
                .debug_bounds(controls_selector)
                .expect("count and bulk control");
            let count = vcx.debug_bounds(count_selector).expect("section count");
            let bulk = vcx.debug_bounds(bulk_selector).expect("bulk action");
            for (name, bounds) in [("section heading", heading), ("header controls", controls)] {
                assert!(
                    bounds.left() >= px(0.) && bounds.right() <= px(width),
                    "{name} must remain within the {width}px viewport: {bounds:?}"
                );
            }
            assert!(
                heading.right() <= controls.left() || heading.bottom() <= controls.top(),
                "heading and controls must not overlap at {width}px/{rem}px: {heading:?}, {controls:?}"
            );
            if compact {
                assert!(
                    heading.bottom() <= controls.top(),
                    "compact heading/count/bulk controls must stack at {width}px/{rem}px: {heading:?}, {controls:?}"
                );
                assert!(
                    controls.top() - heading.bottom() <= px(8.),
                    "compact heading and controls must use a physical 8px-or-less gap at {width}px/{rem}px: {heading:?}, {controls:?}"
                );
                assert!(
                    count.top() >= controls.top() && count.bottom() <= controls.bottom(),
                    "count must remain inside the compact controls row at {width}px/{rem}px: {count:?}, {controls:?}"
                );
                assert!(
                    count.center().y >= bulk.top() && count.center().y <= bulk.bottom(),
                    "compact count and bulk icon must share a vertical center lane at {width}px/{rem}px: {count:?}, {bulk:?}"
                );
            } else {
                assert!(
                    heading.right() <= controls.left(),
                    "wide heading/count/bulk controls must remain in one row at {width}px/{rem}px: {heading:?}, {controls:?}"
                );
                assert!(
                    (heading.center().y - count.center().y).abs() <= px(1.)
                        && (count.center().y - bulk.center().y).abs() <= px(1.),
                    "wide title, count, and bulk action must share one centered row at {width}px/{rem}px: {heading:?}, {count:?}, {bulk:?}"
                );
            }
        }
        for (header_selector, action_selector) in [
            ("changes-header-Staged", "changes-all-Staged"),
            ("changes-header-Unstaged", "changes-all-Unstaged"),
        ] {
            let header = vcx.debug_bounds(header_selector).expect("section header");
            let action = vcx.debug_bounds(action_selector).expect("bulk action");
            contains(header, action, action_selector);
            assert!(
                action.left() >= px(0.) && action.right() <= px(width),
                "{action_selector} must remain within the {width}px viewport: {action:?}"
            );
        }
    }
}
