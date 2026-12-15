use ely_gpui_component::{dashboard::{DashboardGrid, Tile}, init_for_tests};
use gpui::{AppContext, Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window, div, px};

struct GridHost { tiles: Vec<Tile>, changes: usize }

impl Render for GridHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.entity();
        div().w(px(820.)).child(
            DashboardGrid::new("grip-grid", 12, self.tiles.clone(), move |tiles, _, cx| {
                owner.update(cx, |host, cx| { host.tiles = tiles; host.changes += 1; cx.notify(); });
            }).card("one", div().child("First card")),
        )
    }
}

#[gpui::test]
fn separate_move_and_resize_focus_stops_keep_real_arrow_behaviors(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (host, cx) = cx.add_window_view(|_, _| GridHost { tiles: vec![Tile::new("one", (0, 0), (6, 2))], changes: 0 });
    for _ in 0..3 { cx.run_until_parked(); cx.update(|window, _| window.refresh()); }
    cx.run_until_parked();
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("right");
    cx.run_until_parked();
    cx.read_entity(&host, |host, _| {
        assert_eq!((host.tiles[0].x, host.tiles[0].w), (1, 6));
        assert_eq!(host.changes, 1);
    });
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("right");
    cx.run_until_parked();
    cx.read_entity(&host, |host, _| {
        assert_eq!((host.tiles[0].x, host.tiles[0].w), (1, 7));
        assert_eq!(host.changes, 2);
    });
}

#[gpui::test]
fn touch_grips_claim_real_moves_and_resizes_but_cancel_without_committing(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let (host, cx) = cx.add_window_view(|_, _| GridHost { tiles: vec![Tile::new("one", (0, 0), (6, 2))], changes: 0 });
    for _ in 0..3 { cx.run_until_parked(); cx.update(|window, _| window.refresh()); }
    cx.run_until_parked();
    fn gesture(cx: &mut gpui::VisualTestContext, selector: &'static str, dx: f32, dy: f32, cancel: bool) {
        let start = cx.debug_bounds(selector).expect("real grip bounds").center();
        let position = start + gpui::point(px(dx), px(dy));
        let claimed = cx.update(|window, cx| window.dispatch_event(gpui::PlatformInput::TouchDrag(gpui::TouchDragEvent {
            phase: gpui::TouchPhase::Started, start_position: start, position: start,
        }), cx).default_prevented);
        assert!(claimed, "a touch starting on the grip must claim the gesture");
        for phase in [gpui::TouchPhase::Moved, if cancel { gpui::TouchPhase::Cancelled } else { gpui::TouchPhase::Ended }] {
            cx.update(|window, cx| window.dispatch_event(gpui::PlatformInput::TouchDrag(gpui::TouchDragEvent {
                phase, start_position: start, position,
            }), cx));
            cx.run_until_parked();
        }
    }
    gesture(cx, "dashboard-move-one", 80., 0., false);
    cx.read_entity(&host, |host, _| {
        assert_eq!(host.tiles[0].x, 1);
        assert_eq!(host.changes, 1);
    });
    gesture(cx, "dashboard-resize-one", 80., 100., false);
    cx.read_entity(&host, |host, _| {
        assert_eq!(host.tiles[0].w, 7);
        assert!(host.tiles[0].h > 2);
        assert_eq!(host.changes, 2);
    });
    let before = cx.read_entity(&host, |host, _| host.tiles.clone());
    gesture(cx, "dashboard-move-one", 80., 0., true);
    cx.read_entity(&host, |host, _| {
        assert_eq!(host.tiles, before);
        assert_eq!(host.changes, 2);
    });
    let outside = gpui::point(px(800.), px(700.));
    assert!(!cx.update(|window, cx| window.dispatch_event(gpui::PlatformInput::TouchDrag(gpui::TouchDragEvent {
        phase: gpui::TouchPhase::Started, start_position: outside, position: outside,
    }), cx).default_prevented), "touching outside grips must leave scrolling available");
}
