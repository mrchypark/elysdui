use ely_gpui_component::init_for_tests;
use elysdui_gpui::catalogue::{host, CatalogueView};
use gpui::{
    px, size, AppContext as _, Context, Entity, IntoElement, Modifiers, MouseButton, ParentElement,
    Render, Styled, TestAppContext, Window,
};
use gpui_kit::component::dock::{DockArea, DockPlacement, PanelId};

struct DockHost {
    dock: Entity<DockArea>,
}

fn active_tab(dock: &Entity<DockArea>, cx: &mut gpui::VisualTestContext) -> Option<usize> {
    cx.update(|_, app| {
        dock.read(app)
            .dump(app)
            .center
            .children
            .first()
            .expect("StackPanel center must contain the TabPanel")
            .info
            .active_index()
    })
}

fn panel_order(dock: &Entity<DockArea>, cx: &mut gpui::VisualTestContext) -> Vec<PanelId> {
    cx.update(|_, app| {
        dock.read(app)
            .layout(DockPlacement::Center)
            .expect("the host always has a center layout")
            .panels()
            .collect()
    })
}

impl Render for DockHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div().size_full().child(self.dock.clone())
    }
}

#[gpui::test]
fn host_open_window_creates_a_hosted_catalogue_window(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let view = cx.new(|_| CatalogueView::new());
    let before = cx.update(|cx| cx.windows().len());

    let opened =
        cx.update(|cx| host::open_window("Catalogue", size(px(480.), px(320.)), view.clone(), cx));
    let window = cx
        .foreground_executor()
        .block_test(opened)
        .expect("host window opens");

    assert!(
        cx.update(|cx| cx.windows().contains(&window.into())),
        "the host must return a live application window"
    );
    assert_eq!(
        cx.update(|cx| cx.windows().len()),
        before + 1,
        "opening a catalogue host must add exactly one window"
    );
}

#[gpui::test]
fn host_tabs_reorder_after_a_real_pointer_drag(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    cx.update(gpui_kit::init);
    let (host, vcx) = cx.add_window_view(|window, cx| {
        let first = cx.new(|_| CatalogueView::new());
        let second = cx.new(|_| CatalogueView::new());
        let dock = host::dock_tabs(
            "catalogue-tabs",
            ("First".into(), first),
            [("Second".into(), second)],
            window,
            cx,
        );
        DockHost { dock }
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    let dock = vcx.read_entity(&host, |host, _| host.dock.clone());
    let before_order = panel_order(&dock, vcx);
    assert_eq!(before_order.len(), 2, "the host created both tab panels");
    assert_eq!(
        active_tab(&dock, vcx),
        Some(0),
        "the first tab starts active"
    );

    let source = vcx.debug_bounds("dock-tab-0").expect("first rendered tab");
    let target = vcx.debug_bounds("dock-tab-1").expect("second rendered tab");
    vcx.simulate_mouse_down(source.center(), MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(
        source.center() + gpui::point(px(8.), px(0.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    vcx.simulate_mouse_move(target.center(), Some(MouseButton::Left), Modifiers::none());
    vcx.simulate_mouse_up(target.center(), MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();

    assert_eq!(
        panel_order(&dock, vcx),
        vec![before_order[1], before_order[0]],
        "the real drag must move the first panel after the second panel"
    );
    assert_eq!(
        active_tab(&dock, vcx),
        Some(1),
        "dropping the first tab on the second tab must activate its new slot"
    );
}
