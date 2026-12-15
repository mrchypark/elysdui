//! Caller-owned frame delivery for `rendering/RenderSurface` host mode.

use std::hash::{DefaultHasher, Hash, Hasher};

use ely_gpui_component::{rendering::RenderSurface, typography::Paragraph};
use gpui::{
    AnyElement, App, Context, DevicePixels, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderImage, SharedString, Size, StatefulInteractiveElement, Styled, WeakEntity,
    Window, div,
};
use image::{Frame, RgbaImage};
use serde_json::json;

use super::{CatalogueError, CatalogueEvent, CatalogueView};
use crate::dashboard::ScreenNode;

/// A physical RGBA frame returned by a RenderSurface host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderSurfaceFrame {
    pub width: u32,
    pub height: u32,
    /// RGBA bytes, in row-major physical pixel order.
    pub pixels: Vec<u8>,
}

/// Result of a caller-owned RenderSurface request.
pub type RenderSurfaceResult = Result<RenderSurfaceFrame, String>;

/// A host request. Its identity fields are intentionally opaque, but a host may
/// pass the request back to `CatalogueView::apply_render_surface_frame`.
#[derive(Clone, Debug)]
pub struct RenderSurfaceRequest {
    pub node_id: String,
    pub component_type: String,
    pub action: String,
    pub request_id: u64,
    pub width: u32,
    pub height: u32,
    pub revision: String,
    owner: u64,
    generation: u64,
    render_version: u64,
    content_revision: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SurfaceKey {
    width: u32,
    height: u32,
    node_render_version: u64,
    content_revision: u64,
    action: String,
}

#[derive(Clone, Debug)]
struct AcceptedFrame {
    key: SurfaceKey,
    pixels_bgra: Vec<u8>,
}

/// Deliberately separate from generic action state: frames are not region responses.
#[derive(Default)]
pub(super) struct HostSurfaceState {
    key: Option<SurfaceKey>,
    pending: Option<RenderSurfaceRequest>,
    accepted: Option<AcceptedFrame>,
    status: Option<String>,
    paint_revision: u64,
    retry: bool,
    task: Option<gpui::Task<()>>,
}

fn checked_pixel_len(width: u32, height: u32) -> Option<usize> {
    usize::try_from(width)
        .ok()?
        .checked_mul(usize::try_from(height).ok()?)?
        .checked_mul(4)
}

fn blank_frame(size: Size<DevicePixels>) -> RenderImage {
    let width = size.width.0.max(1) as u32;
    let height = size.height.0.max(1) as u32;
    RenderImage::new(vec![Frame::new(RgbaImage::new(width, height))])
}

fn bgra_frame(size: Size<DevicePixels>, pixels: Vec<u8>) -> RenderImage {
    let width = size.width.0.max(1) as u32;
    let height = size.height.0.max(1) as u32;
    RgbaImage::from_raw(width, height, pixels)
        .map(|image| RenderImage::new(vec![Frame::new(image)]))
        .unwrap_or_else(|| blank_frame(size))
}

fn status_text(message: String) -> String {
    if message.len() <= crate::profile::MAX_STRING_BYTES {
        message
    } else {
        "Host render surface failed.".into()
    }
}

fn native_revision(
    content_revision: u64,
    node_render_version: u64,
    action: &str,
    paint_revision: u64,
) -> u64 {
    let mut hasher = DefaultHasher::new();
    content_revision.hash(&mut hasher);
    node_render_version.hash(&mut hasher);
    action.hash(&mut hasher);
    paint_revision.hash(&mut hasher);
    hasher.finish()
}

impl CatalogueView {
    fn render_surface_frame_or_request(
        &self,
        node_id: &str,
        action: &str,
        node_render_version: u64,
        content_revision: u64,
        size: Size<DevicePixels>,
    ) -> (Option<Vec<u8>>, bool) {
        let key = SurfaceKey {
            width: size.width.0.max(1) as u32,
            height: size.height.0.max(1) as u32,
            node_render_version,
            content_revision,
            action: action.to_owned(),
        };
        match self.render_surface_states.get(node_id) {
            Some(state) if !state.retry && state.key.as_ref() == Some(&key) => (
                state
                    .accepted
                    .as_ref()
                    .filter(|frame| frame.key == key)
                    .map(|frame| frame.pixels_bgra.clone()),
                false,
            ),
            _ => (None, true),
        }
    }

    fn begin_render_surface_request(
        &mut self,
        node_id: &str,
        component_type: &str,
        action: &str,
        revision: &str,
        node_render_version: u64,
        content_revision: u64,
        size: Size<DevicePixels>,
        cx: &mut Context<Self>,
    ) -> Vec<u8> {
        let width = size.width.0.max(1) as u32;
        let height = size.height.0.max(1) as u32;
        let key = SurfaceKey {
            width,
            height,
            node_render_version,
            content_revision,
            action: action.to_owned(),
        };
        if let Some(state) = self.render_surface_states.get(node_id)
            && !state.retry
            && state.key.as_ref() == Some(&key)
        {
            return state
                .accepted
                .as_ref()
                .filter(|frame| frame.key == key)
                .map(|frame| frame.pixels_bgra.clone())
                .unwrap_or_default();
        }

        let request_id = match self.next_render_surface_request_id.checked_add(1) {
            Some(id) => {
                self.next_render_surface_request_id = id;
                id
            }
            None => {
                let state = self
                    .render_surface_states
                    .entry(node_id.to_owned())
                    .or_default();
                state.status = Some("Render surface request IDs exhausted.".into());
                state.retry = false;
                state.paint_revision = state.paint_revision.wrapping_add(1);
                cx.notify();
                return Vec::new();
            }
        };
        let request = RenderSurfaceRequest {
            node_id: node_id.to_owned(),
            component_type: component_type.to_owned(),
            action: action.to_owned(),
            request_id,
            width,
            height,
            revision: revision.to_owned(),
            owner: self.render_surface_owner,
            generation: self.generation,
            render_version: node_render_version,
            content_revision,
        };
        // A new request deliberately drops an old frame, like assigning canvas.width on web.
        {
            let state = self
                .render_surface_states
                .entry(node_id.to_owned())
                .or_default();
            state.key = Some(key);
            state.task = None;
            state.pending = Some(request.clone());
            state.accepted = None;
            state.status = Some("Waiting for host frame".into());
            state.retry = false;
            state.paint_revision = state.paint_revision.wrapping_add(1);
        }
        self.emit_render_surface_request(
            node_id,
            component_type,
            action,
            request_id,
            width,
            height,
            revision,
            cx,
        );
        if let Some(host) = self.render_surface_host.clone() {
            let task = host(request.clone(), cx);
            let task = cx.spawn(async move |view, cx| {
                let result = task.await;
                let _ = view.update(cx, |view, cx| match result {
                    Ok(frame) => {
                        let _ = view.apply_render_surface_frame(&request, frame, cx);
                    }
                    Err(error) => view.finish_render_surface_error(&request, error, cx),
                });
            });
            // Holding the task in the slot lets full loads, region replacement,
            // and explicit retry cancel the unfinished completion by dropping it.
            if let Some(state) = self.render_surface_states.get_mut(node_id)
                && state
                    .pending
                    .as_ref()
                    .is_some_and(|pending| pending.request_id == request_id)
            {
                state.task = Some(task);
            }
        }
        cx.notify();
        Vec::new()
    }

    fn finish_render_surface_error(
        &mut self,
        request: &RenderSurfaceRequest,
        error: String,
        cx: &mut Context<Self>,
    ) {
        let (owner, generation) = (self.render_surface_owner, self.generation);
        let Some(state) = self.render_surface_states.get_mut(&request.node_id) else {
            return;
        };
        if !request_is_current(owner, generation, state, request) {
            return;
        }
        state.pending = None;
        state.status = Some(status_text(error));
        state.paint_revision = state.paint_revision.wrapping_add(1);
        cx.notify();
    }
}

impl CatalogueView {
    /// Draw-driven host work is not a user interaction, so it remains observable
    /// when the surface is disabled. Normal `trigger_event` calls retain their lock.
    fn emit_render_surface_request(
        &mut self,
        node_id: &str,
        component_type: &str,
        action: &str,
        request_id: u64,
        width: u32,
        height: u32,
        revision: &str,
        cx: &mut Context<Self>,
    ) {
        let key = self.control_key(node_id);
        let node_id = key.as_str();
        let value = json!({
            "action": action,
            "requestId": request_id,
            "width": width,
            "height": height,
            "revision": revision,
        });
        let detail = json!({"value": value, "action": action});
        self.push_event(CatalogueEvent {
            node_id: node_id.to_owned(),
            component_type: component_type.to_owned(),
            event: "ely:action".into(),
            value,
        });
        self.dispatch_actions_impl(node_id, "ely:action", &detail, cx);
        cx.notify();
    }
}

fn request_is_current(
    owner: u64,
    generation: u64,
    state: &HostSurfaceState,
    request: &RenderSurfaceRequest,
) -> bool {
    request.owner == owner
        && request.generation == generation
        && state.pending.as_ref().is_some_and(|pending| {
            pending.request_id == request.request_id
                && pending.render_version == request.render_version
                && pending.content_revision == request.content_revision
                && pending.width == request.width
                && pending.height == request.height
                && pending.node_id == request.node_id
                && pending.component_type == request.component_type
                && pending.action == request.action
                && pending.revision == request.revision
        })
}

pub(super) fn apply_frame(
    view: &mut CatalogueView,
    request: &RenderSurfaceRequest,
    frame: RenderSurfaceFrame,
    cx: &mut Context<CatalogueView>,
) -> Result<bool, CatalogueError> {
    let (owner, generation) = (view.render_surface_owner, view.generation);
    let Some(state) = view.render_surface_states.get_mut(&request.node_id) else {
        return Ok(false);
    };
    if !request_is_current(owner, generation, state, request) {
        return Ok(false);
    }
    let valid = checked_pixel_len(request.width, request.height).is_some_and(|expected_len| {
        frame.width == request.width
            && frame.height == request.height
            && frame.pixels.len() == expected_len
    });
    if !valid {
        // Current malformed results get an error. Stale malformed results returned above
        // without touching a newer accepted frame or its status.
        state.status =
            Some("Host render surface frame dimensions or RGBA pixels are invalid.".into());
        state.paint_revision = state.paint_revision.wrapping_add(1);
        cx.notify();
        return Err(CatalogueError::new(
            "Host render surface frame dimensions or RGBA pixels are invalid.",
        ));
    }
    let mut pixels_bgra = frame.pixels;
    for pixel in pixels_bgra.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    state.accepted = Some(AcceptedFrame {
        key: SurfaceKey {
            width: request.width,
            height: request.height,
            node_render_version: request.render_version,
            content_revision: request.content_revision,
            action: request.action.clone(),
        },
        pixels_bgra,
    });
    state.pending = None;
    state.status = None;
    state.paint_revision = state.paint_revision.wrapping_add(1);
    cx.notify();
    Ok(true)
}

pub(super) fn retry(
    view: &mut CatalogueView,
    node_id: &str,
    cx: &mut Context<CatalogueView>,
) -> bool {
    let key = view.control_key(node_id);
    let Some(state) = view.render_surface_states.get_mut(&key) else {
        return false;
    };
    state.pending = None;
    state.task = None;
    state.accepted = None;
    state.status = None;
    state.retry = true;
    state.paint_revision = state.paint_revision.wrapping_add(1);
    cx.notify();
    true
}

/// Renders the host canvas and requests a physical frame from its draw closure.
pub(super) fn render_host_surface(
    node: &ScreenNode,
    eid: &str,
    ratio: f32,
    revision: u64,
    label: SharedString,
    view_state: &CatalogueView,
    _window: &mut Window,
    _cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let node_id = node.id.clone();
    let component_type = node.node_type.clone();
    let action = node
        .props
        .get("action")
        .and_then(serde_json::Value::as_str)
        .filter(|action| !action.is_empty())
        .unwrap_or("render")
        .to_owned();
    let raw_revision = node
        .props
        .get("revision")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let node_render_version = view_state
        .render_versions
        .get(&node_id)
        .copied()
        .unwrap_or(0);
    let (paint_revision, status) = view_state
        .render_surface_states
        .get(&node_id)
        .map(|state| (state.paint_revision, state.status.clone()))
        .unwrap_or((0, None));
    let native_revision = native_revision(revision, node_render_version, &action, paint_revision);
    let request_view = view.clone();
    let surface = RenderSurface::new(
        ElementId::from(SharedString::from(eid.to_owned())),
        ratio,
        move |size, cx| {
            let (pixels, needs_request) = request_view
                .upgrade()
                .map(|view| {
                    view.read(cx).render_surface_frame_or_request(
                        &node_id,
                        &action,
                        node_render_version,
                        revision,
                        size,
                    )
                })
                .unwrap_or((None, false));
            if needs_request {
                let deferred_view = request_view.clone();
                let node_id = node_id.clone();
                let component_type = component_type.clone();
                let action = action.clone();
                let raw_revision = raw_revision.clone();
                cx.defer(move |cx| {
                    let _ = deferred_view.update(cx, |view, cx| {
                        view.begin_render_surface_request(
                            &node_id,
                            &component_type,
                            &action,
                            &raw_revision,
                            node_render_version,
                            revision,
                            size,
                            cx,
                        );
                    });
                });
            }
            pixels
                .map(|pixels| bgra_frame(size, pixels))
                .unwrap_or_else(|| blank_frame(size))
        },
    )
    .revision(native_revision);
    let image = div()
        .id(SharedString::from(format!("{eid}-host-image")))
        .w_full()
        .min_w_0()
        .relative()
        .child(surface)
        .role(gpui::Role::Image)
        .aria_label(label);
    let mut root = div().w_full().min_w_0().flex().flex_col().child(image);
    if let Some(status) = status {
        root = root.child(
            div()
                .id(SharedString::from(format!("{eid}-host-status")))
                .role(gpui::Role::Status)
                .aria_label(status.clone())
                .child(Paragraph::new(status)),
        );
    }
    root.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{
        HostSurfaceState, RenderSurfaceFrame, RenderSurfaceRequest, SurfaceKey, checked_pixel_len,
        request_is_current,
    };
    use crate::catalogue::CatalogueView;
    use crate::dashboard::Screen;
    use ely_gpui_component::init_for_tests;
    use gpui::{AppContext, TestAppContext, px, size};
    use serde_json::json;
    use std::{cell::RefCell, rc::Rc};

    fn request(id: u64, width: u32, height: u32, version: u64) -> RenderSurfaceRequest {
        RenderSurfaceRequest {
            node_id: "surface".into(),
            component_type: "rendering/RenderSurface".into(),
            action: "render".into(),
            request_id: id,
            width,
            height,
            revision: "r1".into(),
            owner: 7,
            generation: 3,
            render_version: version,
            content_revision: version,
        }
    }

    #[test]
    fn rgba_frames_require_exact_checked_storage() {
        assert_eq!(checked_pixel_len(2, 3), Some(24));
        assert_eq!(checked_pixel_len(u32::MAX, u32::MAX), None);
        let frame = RenderSurfaceFrame {
            width: 2,
            height: 3,
            pixels: vec![0; 24],
        };
        assert_eq!(
            frame.pixels.len(),
            checked_pixel_len(frame.width, frame.height).unwrap()
        );
    }

    #[test]
    fn request_key_deduplicates_only_same_physical_revision() {
        let base = SurfaceKey {
            width: 200,
            height: 100,
            node_render_version: 4,
            content_revision: 7,
            action: "render".into(),
        };
        assert_eq!(
            base,
            SurfaceKey {
                width: 200,
                height: 100,
                node_render_version: 4,
                content_revision: 7,
                action: "render".into()
            }
        );
        assert_ne!(
            base,
            SurfaceKey {
                width: 201,
                height: 100,
                node_render_version: 4,
                content_revision: 7,
                action: "render".into()
            }
        );
        assert_ne!(
            base,
            SurfaceKey {
                width: 200,
                height: 100,
                node_render_version: 4,
                content_revision: 8,
                action: "render".into()
            }
        );
        assert_ne!(
            base,
            SurfaceKey {
                width: 200,
                height: 100,
                node_render_version: 5,
                content_revision: 7,
                action: "render".into()
            }
        );
        assert_ne!(
            base,
            SurfaceKey {
                width: 200,
                height: 100,
                node_render_version: 4,
                content_revision: 7,
                action: "rerender".into()
            }
        );
    }

    #[test]
    fn stale_foreign_and_reloaded_requests_cannot_become_current() {
        let current = request(2, 200, 100, 9);
        let state = HostSurfaceState {
            pending: Some(current.clone()),
            ..Default::default()
        };
        assert!(request_is_current(7, 3, &state, &current));
        assert!(!request_is_current(7, 3, &state, &request(1, 200, 100, 9)));
        assert!(!request_is_current(8, 3, &state, &current));
        assert!(!request_is_current(7, 4, &state, &current));
        assert!(!request_is_current(7, 3, &state, &request(2, 201, 100, 9)));
    }

    #[gpui::test]
    fn host_callback_receives_one_physical_request_per_matching_key(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let calls = seen.clone();
        let (view, vcx) = cx.add_window_view(move |_, _| {
            CatalogueView::new().on_render_surface(move |request, _| {
                calls
                    .borrow_mut()
                    .push((request.width, request.height, request.revision.clone()));
                gpui::Task::ready(Ok(RenderSurfaceFrame {
                    width: request.width,
                    height: request.height,
                    pixels: vec![
                        0;
                        usize::try_from(request.width).unwrap()
                            * usize::try_from(request.height).unwrap()
                            * 4
                    ],
                }))
            })
        });
        vcx.simulate_resize(size(px(200.), px(160.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                let screen: Screen = serde_json::from_value(json!({
                    "version":"1", "id":"surface-host", "root":{
                        "id":"surface", "type":"rendering/RenderSurface",
                        "props":{"field":false,"label":"Host frame","ratio":2,"revision":"r1"}
                    }
                }))
                .unwrap();
                view.load_screen(screen, window, cx).unwrap();
            });
        });
        vcx.run_until_parked();
        vcx.run_until_parked();
        assert_eq!(
            seen.borrow().len(),
            1,
            "unchanged paint must deduplicate host work"
        );
        assert_eq!(seen.borrow()[0].2, "r1");
    }

    #[gpui::test]
    fn disabled_host_surface_still_reports_its_draw_request(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let seen = Rc::new(RefCell::new(0usize));
        let calls = seen.clone();
        let (view, vcx) = cx.add_window_view(move |_, _| {
            CatalogueView::new().on_render_surface(move |request, _| {
                *calls.borrow_mut() += 1;
                gpui::Task::ready(Ok(RenderSurfaceFrame {
                    width: request.width,
                    height: request.height,
                    pixels: vec![
                        0;
                        usize::try_from(request.width).unwrap()
                            * usize::try_from(request.height).unwrap()
                            * 4
                    ],
                }))
            })
        });
        vcx.simulate_resize(size(px(200.), px(160.)));
        vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                let screen: Screen = serde_json::from_value(json!({
                    "version":"1", "id":"disabled-surface-host", "root":{
                        "id":"region", "type":"region", "children":[{
                            "id":"surface", "type":"rendering/RenderSurface",
                            "props":{"disabled":true,"field":false,"label":"Host frame","ratio":2,"revision":"r1"},
                            "events":[{
                                "on":"ely:action", "action":"request-host-frame", "target":"region",
                                "sourceAction":"render",
                                "payload":{"source":{"path":"/action","type":"string"}}
                            }]
                        }]
                    }
                })).unwrap();
                view.load_screen(screen, window, cx).unwrap();
            });
        });
        vcx.run_until_parked();
        vcx.run_until_parked();
        assert_eq!(
            *seen.borrow(),
            1,
            "disabled host mode still needs one physical frame"
        );
        vcx.read_entity(&view, |view, _| {
            let events = view.events();
            assert_eq!(events.len(), 1);
            assert_eq!(events[0].node_id, "surface");
            assert_eq!(events[0].event, "ely:action");
            assert_eq!(events[0].value["action"], json!("render"));
            assert!(events[0].value["requestId"].is_u64());
            assert!(events[0].value["width"].as_u64().is_some());
            assert!(events[0].value["height"].as_u64().is_some());
        });
        vcx.update(|_, cx| {
            view.update(cx, |view, _| {
                let actions = view.drain_actions();
                assert_eq!(actions.len(), 1);
                assert_eq!(actions[0].action, "request-host-frame");
                assert_eq!(actions[0].payload["source"], json!("render"));
            });
        });
    }

    #[gpui::test]
    fn accepts_only_current_exact_frames_and_preserves_newer_state(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
        vcx.update(|_, cx| {
            view.update(cx, |view, cx| {
                view.render_surface_owner = 7;
                view.generation = 3;
                let current = request(2, 2, 1, 9);
                view.render_surface_states.insert(
                    "surface".into(),
                    HostSurfaceState {
                        key: Some(SurfaceKey {
                            width: 2,
                            height: 1,
                            node_render_version: 9,
                            content_revision: 9,
                            action: "render".into(),
                        }),
                        pending: Some(current.clone()),
                        status: Some("Waiting for host frame".into()),
                        ..Default::default()
                    },
                );
                assert!(
                    view.apply_render_surface_frame(
                        &current,
                        RenderSurfaceFrame {
                            width: 2,
                            height: 1,
                            pixels: vec![1, 2, 3, 4, 5, 6, 7, 8]
                        },
                        cx,
                    )
                    .unwrap()
                );
                let accepted = view.render_surface_states["surface"]
                    .accepted
                    .as_ref()
                    .unwrap();
                assert_eq!(accepted.pixels_bgra, vec![3, 2, 1, 4, 7, 6, 5, 8]);
                assert!(view.render_surface_states["surface"].status.is_none());

                let newer = request(3, 2, 1, 10);
                let state = view.render_surface_states.get_mut("surface").unwrap();
                state.key = Some(SurfaceKey {
                    width: 2,
                    height: 1,
                    node_render_version: 10,
                    content_revision: 10,
                    action: "render".into(),
                });
                state.pending = Some(newer.clone());
                state.status = Some("Waiting for host frame".into());
                assert!(
                    !view
                        .apply_render_surface_frame(
                            &current,
                            RenderSurfaceFrame {
                                width: 2,
                                height: 1,
                                pixels: vec![0; 8]
                            },
                            cx,
                        )
                        .unwrap()
                );
                assert_eq!(
                    view.render_surface_states["surface"]
                        .pending
                        .as_ref()
                        .unwrap()
                        .request_id,
                    3
                );
                assert_eq!(
                    view.render_surface_states["surface"].status.as_deref(),
                    Some("Waiting for host frame")
                );

                assert!(
                    view.apply_render_surface_frame(
                        &newer,
                        RenderSurfaceFrame {
                            width: 3,
                            height: 1,
                            pixels: vec![0; 12]
                        },
                        cx,
                    )
                    .is_err()
                );
                assert_eq!(
                    view.render_surface_states["surface"]
                        .pending
                        .as_ref()
                        .unwrap()
                        .request_id,
                    3
                );
                assert_eq!(
                    view.render_surface_states["surface"].status.as_deref(),
                    Some("Host render surface frame dimensions or RGBA pixels are invalid."),
                );

                view.finish_render_surface_error(&newer, "offline".into(), cx);
                assert!(view.render_surface_states["surface"].pending.is_none());
                assert_eq!(
                    view.render_surface_states["surface"].status.as_deref(),
                    Some("offline")
                );
                assert!(!view.render_surface_states["surface"].retry);
                assert!(view.retry_render_surface("surface", cx));
                let retry = &view.render_surface_states["surface"];
                assert!(retry.retry);
                assert!(
                    retry.pending.is_none() && retry.accepted.is_none() && retry.status.is_none()
                );
            });
        });
    }
}
