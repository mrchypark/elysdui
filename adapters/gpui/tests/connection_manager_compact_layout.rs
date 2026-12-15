use ely_gpui_component::{init_for_tests, theme::Theme};
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, Bounds, Pixels, TestAppContext, px, size};
use serde_json::json;

fn contains(outer: Bounds<Pixels>, inner: Bounds<Pixels>) {
    assert!(
        inner.left() >= outer.left()
            && inner.right() <= outer.right()
            && inner.top() >= outer.top()
            && inner.bottom() <= outer.bottom(),
        "connection content must fit its row: {inner:?}, {outer:?}"
    );
}

#[gpui::test]
fn connection_status_and_actions_fit_compact_phone_and_tablet_rows(cx: &mut TestAppContext) {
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
        vcx.simulate_resize(size(px(width), px(4000.)));
        let screen: Screen = serde_json::from_value(json!({
            "version":"1", "id":"connections-layout", "root":{
                "id":"connections", "type":"devtools/ConnectionManager", "props":{
                    "devtools":{"connections":[{"key":"primary", "name":"Primary",
                        "engine":"postgres", "host":"db.example", "state":"connected"}]}
                }
            }
        }))
        .unwrap();
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| view.load_screen(screen, window, cx).unwrap())
        });
        vcx.run_until_parked();
        let row = vcx
            .debug_bounds("list-item-Primary")
            .expect("connection row");
        let title = vcx
            .debug_bounds("list-title-Primary")
            .expect("connection name");
        let status = vcx
            .debug_bounds("connection-status-primary")
            .expect("connection status");
        let edit = vcx
            .debug_bounds("connection-Edit-primary")
            .expect("Edit action");
        let remove = vcx
            .debug_bounds("connection-Remove-primary")
            .expect("Remove action");
        for inner in [title, status, edit, remove] {
            contains(row, inner);
        }
        assert!(row.left() >= px(0.) && row.right() <= px(width));
        assert!(
            title.size.width >= px(100.),
            "name keeps a readable lane: {title:?}"
        );
        assert!(
            edit.right() <= remove.left() || edit.bottom() <= remove.top(),
            "actions do not overlap"
        );
        if compact {
            assert!(
                title.bottom() <= status.top() && title.bottom() <= edit.top(),
                "compact actions follow the name"
            );
        } else {
            assert!(
                title.right() <= status.left(),
                "wide layout keeps separate horizontal lanes"
            );
        }
    }
}
