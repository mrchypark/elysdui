use ely_gpui_component::init_for_tests;
use elysdui_gpui::{catalogue::CatalogueView, dashboard::Screen};
use gpui::{AppContext, TestAppContext, px, size};
use serde_json::json;

fn screen(kind: &str) -> Screen {
    serde_json::from_value(json!({
        "version":"1", "id":"caller-avatar-content",
        "root":{"id":"avatars","type":kind,"props":{
            "avatarRows":[[
                {"label":"Dunes","imageURL":"/assets/sample.svg","caption":"picture","size":"xl"},
                {"label":"Aiko Tanaka","initials":"AT","presence":"online","caption":"online","size":"lg"},
                {"label":"Build bot","icon":"◉","caption":"bot","size":"lg"}
            ]]
        }}
    })).expect("valid avatar caller screen")
}

#[gpui::test]
fn avatar_rows_and_avatar_upload_fixture_alias_keep_each_caller_avatar_at_phone_and_tablet_widths(
    cx: &mut TestAppContext,
) {
    cx.update(init_for_tests);
    for (kind, width, rem) in [
        ("data/Avatar", 390., 16.),
        ("data/AvatarUpload", 820., 16. * 53. / 17.),
    ] {
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|window, _| window.set_rem_size(px(rem)));
        vcx.simulate_resize(size(px(width), px(844.)));
        vcx.update(|window, cx| view.update(cx, |view, cx| view.load_screen(screen(kind), window, cx).unwrap()));
        vcx.run_until_parked();
        for selector in [
            "cat-avatar-avatars-0-0",
            "cat-avatar-avatars-0-1",
            "cat-avatar-avatars-0-2",
        ] {
            assert!(vcx.debug_bounds(selector).is_some(), "{selector} remains rendered for {kind}");
        }
    }
}
