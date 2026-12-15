//! Transparent bounds observation for diagnostics.

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    Pixels, Window,
};

/// Observes an element's assigned bounds after it has painted.
///
/// This wrapper forwards the child's original layout request and lifecycle calls. It creates no
/// layout node, styles, hitboxes, or accessibility node of its own.
pub(crate) fn observe(
    body: AnyElement,
    callback: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
) -> AnyElement {
    LayoutObserver {
        body,
        callback: Box::new(callback),
    }
    .into_any()
}

struct LayoutObserver {
    body: AnyElement,
    callback: Box<dyn Fn(Bounds<Pixels>, &mut Window, &mut App)>,
}

impl Element for LayoutObserver {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        (self.body.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.body.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.body.paint(window, cx);
        (self.callback)(bounds, window, cx);
    }
}
