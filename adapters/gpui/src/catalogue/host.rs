//! Window and dock operations are initiated by the application host.
//! A server-provided screen cannot open windows or inspect the host by itself.
use super::CatalogueView;
use ely_gpui_component::shell::{Hosted, open_hosted};
use gpui::{App, Entity, Pixels, SharedString, Size, Task, Window, WindowHandle};
use gpui_kit::component::dock::{self, DockArea, DockLayout, DockSkin};

/// Open an already initialized SDUI view in an Ely host window.
pub fn open_window(
    title: impl Into<SharedString>,
    size: Size<Pixels>,
    view: Entity<CatalogueView>,
    cx: &mut App,
) -> Task<gpui::Result<WindowHandle<Hosted<Entity<CatalogueView>>>>> {
    open_hosted(title, size, view, cx)
}

/// Each tab owns its SDUI view. Kit creates DragPanelPreview during a drag.
pub fn dock_tabs(
    id: impl Into<SharedString>,
    first: (SharedString, Entity<CatalogueView>),
    others: impl IntoIterator<Item = (SharedString, Entity<CatalogueView>)>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<DockArea> {
    use gpui::AppContext;
    let (area, _) = DockSkin::dock_area(id, None, window, cx);
    let mut tabs = DockLayout::tabs();
    for (title, view) in std::iter::once(first).chain(others) {
        let panel = cx.new(|cx| ScreenPanel {
            title,
            view,
            focus: cx.focus_handle(),
        });
        tabs = tabs.panel_view(dock::panel_handle(panel), cx);
    }
    area.update(cx, |area, cx| area.set_center(tabs, window, cx));
    area
}

struct ScreenPanel {
    title: SharedString,
    view: Entity<CatalogueView>,
    focus: gpui::FocusHandle,
}
impl gpui::EventEmitter<dock::PanelEvent> for ScreenPanel {}
impl gpui::Focusable for ScreenPanel {
    fn focus_handle(&self, _: &App) -> gpui::FocusHandle {
        self.focus.clone()
    }
}
impl gpui::Render for ScreenPanel {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        use gpui::{InteractiveElement, ParentElement, Styled};
        gpui::div()
            .size_full()
            .track_focus(&self.focus)
            .child(self.view.clone())
    }
}
impl dock::BasePanel for ScreenPanel {
    fn panel_name(&self) -> &'static str {
        "elysdui-screen"
    }
}
impl dock::Panel for ScreenPanel {
    fn title(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        self.title.clone()
    }
}

/// The Kit inspector is only available in debug builds.
#[cfg(debug_assertions)]
pub fn inspector(window: &mut Window, cx: &mut App) -> Entity<gpui_kit::component::DivInspector> {
    use gpui::AppContext;
    cx.new(|cx| gpui_kit::component::DivInspector::new(window, cx))
}
