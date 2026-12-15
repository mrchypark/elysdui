//! RenderSurface local rendering and pixel contract checks.

use std::hash::{DefaultHasher, Hash, Hasher};

use ely_gpui_component::{
    forms::Slider,
    rendering::RenderSurface,
    theme::ActiveTheme,
    typography::{Label, Paragraph},
};
use gpui::{
    AnyElement, App, DevicePixels, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderImage, SharedString, Size, StatefulInteractiveElement, Styled, WeakEntity, Window, div,
    px,
};
use image::{Frame, RgbaImage};

use super::CatalogueView;
use crate::{
    catalogue::{prop_bool, prop_f64, prop_str},
    dashboard::ScreenNode,
};

/// Produces the local field in BGRA order, matching the GoHTMX RGBA reference.
pub(crate) fn contour_bgra(
    width: u32,
    height: u32,
    position: f64,
    ground: [u8; 4],
    ink: [u8; 4],
) -> Vec<u8> {
    let width = width.max(1);
    let height = height.max(1);
    let reach = height as f64 * 0.22;
    let position = position.clamp(0.0, 1.0);
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            let mut heat = 0.0_f64;
            for (source_x, source_y) in [(position, 0.5), (0.62, 0.3), (0.78, 0.74)] {
                let dx = (x as f64 - source_x * width as f64) / reach;
                let dy = (y as f64 - source_y * height as f64) / reach;
                heat += 1.0 / (1.0 + dx * dx + dy * dy);
            }
            let band = (heat.min(1.0) * 8.0).floor() / 8.0;
            for channel in [2, 1, 0] {
                pixels.push(
                    (ground[channel] as f64 + (ink[channel] as f64 - ground[channel] as f64) * band)
                        .round() as u8,
                );
            }
            pixels.push(255);
        }
    }
    pixels
}

fn rgba_from_color(value: &str) -> Option<[u8; 4]> {
    let value = value.trim();
    if !value.starts_with('#') {
        let (kind, values) = value.split_once('(')?;
        if !matches!(kind.trim(), "rgb" | "rgba") || !values.ends_with(')') {
            return None;
        }
        let values: Vec<_> = values[..values.len() - 1]
            .split(|c: char| c == ',' || c == '/' || c.is_whitespace())
            .filter(|value| !value.is_empty())
            .collect();
        if values.len() != 3 && values.len() != 4 {
            return None;
        }
        let rgb: Vec<u8> = values[..3]
            .iter()
            .map(|value| {
                value
                    .parse::<f64>()
                    .ok()
                    .filter(|value| (0.0..=255.0).contains(value))
                    .map(|value| value.round() as u8)
            })
            .collect::<Option<_>>()?;
        let alpha = match values.get(3) {
            None => 255,
            Some(value) => value
                .parse::<f64>()
                .ok()
                .filter(|value| (0.0..=1.0).contains(value))
                .map(|value| (value * 255.0).round() as u8)?,
        };
        return Some([rgb[0], rgb[1], rgb[2], alpha]);
    }
    let hex = value.strip_prefix('#')?;
    if !hex.is_ascii() || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let hex = match hex.len() {
        3 | 4 => hex.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 | 8 => hex.to_owned(),
        _ => return None,
    };
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some([
        r,
        g,
        b,
        if hex.len() == 8 {
            u8::from_str_radix(&hex[6..8], 16).ok()?
        } else {
            255
        },
    ])
}

fn revision(position: f64, ground: [u8; 4], ink: [u8; 4], raw: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    position.to_bits().hash(&mut hasher);
    ground.hash(&mut hasher);
    ink.hash(&mut hasher);
    raw.hash(&mut hasher);
    hasher.finish()
}

fn header_text(node: &ScreenNode) -> (String, String) {
    (
        prop_str(node, "title")
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "RenderSurface".into()),
        prop_str(node, "description").unwrap_or_default(),
    )
}

fn shows_header(node: &ScreenNode) -> bool {
    !prop_bool(node, "hideHeader")
}

/// Renders the caller-owned local field or delegates host-backed frames.
pub(crate) fn render(
    node: &ScreenNode,
    eid: &str,
    state_key: &str,
    view_state: &CatalogueView,
    _window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let element_id =
        |part: &str| ElementId::from(SharedString::from(format!("{eid}-surface-{part}")));
    let ratio = prop_f64(node, "ratio").filter(|v| *v > 0.0).unwrap_or(2.0) as f32;
    let width = prop_f64(node, "width")
        .filter(|v| *v > 0.0)
        .unwrap_or(720.0) as f32;
    let field = prop_bool(node, "field");
    let disabled = view_state.control_is_disabled(node, state_key);
    let label = prop_str(node, "label")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "Host render surface".into());
    let raw_revision = prop_str(node, "revision").unwrap_or_default();
    let (title, description) = header_text(node);
    let hide_header = !shows_header(node);
    let position = view_state
        .value(state_key)
        .and_then(|value| value.get("position"))
        .and_then(serde_json::Value::as_f64)
        .or_else(|| prop_f64(node, "position"))
        .unwrap_or(0.2)
        .clamp(0.0, 1.0);
    let colors = &cx.theme().colors;
    let ground = prop_str(node, "ground").and_then(|v| rgba_from_color(&v));
    let ink = prop_str(node, "ink").and_then(|v| rgba_from_color(&v));
    let color_error = (prop_str(node, "ground").is_some() && ground.is_none())
        || (prop_str(node, "ink").is_some() && ink.is_none());
    let fallback = |color: gpui::Hsla| {
        let color = gpui::Rgba::from(color);
        [
            (color.r * 255.0).round() as u8,
            (color.g * 255.0).round() as u8,
            (color.b * 255.0).round() as u8,
            255,
        ]
    };
    let ground = ground.unwrap_or_else(|| fallback(colors.sunken));
    let ink = ink.unwrap_or_else(|| fallback(colors.accent));
    let native_revision = revision(position, ground, ink, &raw_revision);
    let body = if field && !color_error {
        let frame_ground = ground;
        let frame_ink = ink;
        let surface = RenderSurface::new(
            ElementId::from(SharedString::from(eid.to_owned())),
            ratio,
            move |size: Size<DevicePixels>, _| {
                let bgra = contour_bgra(
                    size.width.0.max(1) as u32,
                    size.height.0.max(1) as u32,
                    position,
                    frame_ground,
                    frame_ink,
                );
                RenderImage::new(vec![Frame::new(
                    RgbaImage::from_raw(
                        size.width.0.max(1) as u32,
                        size.height.0.max(1) as u32,
                        bgra,
                    )
                    .expect("surface pixels"),
                )])
            },
        )
        .revision(native_revision);
        div()
            .id(element_id("canvas"))
            .debug_selector(|| format!("render-surface-{eid}-canvas"))
            .role(gpui::Role::Image)
            .aria_label(label.clone())
            .child(surface)
            .into_any_element()
    } else if field && color_error {
        div()
            .id(element_id("status"))
            .role(gpui::Role::Status)
            .aria_label("Invalid field colors")
            .child("Invalid field colors")
            .into_any_element()
    } else {
        super::render_surface_host::render_host_surface(
            node,
            eid,
            ratio,
            native_revision,
            label.clone().into(),
            view_state,
            _window,
            cx,
            view,
        )
    };
    let mut root = div()
        .w_full()
        .max_w(px(width))
        .min_w_0()
        .flex()
        .flex_col()
        .gap_2();
    if !hide_header {
        root = root.child(
            div()
                .id(element_id("title"))
                .debug_selector(|| format!("render-surface-{eid}-title"))
                .role(gpui::Role::Heading)
                .aria_label(title.clone())
                .child(Label::new(title)),
        );
        if !description.is_empty() {
            root = root.child(
                div()
                    .id(element_id("description"))
                    .debug_selector(|| format!("render-surface-{eid}-description"))
                    .role(gpui::Role::Label)
                    .aria_label(description.clone())
                    .child(Paragraph::new(description)),
            );
        }
    }
    root = root.child(body);
    if field {
        let v = view.clone();
        let key = state_key.to_owned();
        let kind = node.node_type.clone();
        let slider = Slider::new(element_id("position"), position * 100.0)
            .range(0.0, 100.0)
            .step(5.0)
            .disabled(disabled)
            .aria_label("Source position")
            .on_change(move |next, _, cx| {
                let _ = v.update(cx, |view, cx| {
                    view.trigger_event(
                        &key,
                        &kind,
                        "change",
                        serde_json::json!({"position": next / 100.0}),
                        cx,
                    )
                });
            });
        root = root.child(slider);
    }
    root.id(element_id("root"))
        .role(gpui::Role::Group)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{contour_bgra, header_text, rgba_from_color, shows_header};
    use crate::dashboard::ScreenNode;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Reference {
        cases: Vec<Case>,
    }

    #[derive(Deserialize)]
    struct Case {
        width: u32,
        height: u32,
        position: f64,
        ground: [u8; 4],
        ink: [u8; 4],
        samples: Vec<Sample>,
    }

    #[derive(Deserialize)]
    struct Sample {
        x: u32,
        y: u32,
        rgba: [u8; 4],
    }

    #[test]
    fn local_contour_matches_exported_gohtmx_reference_after_bgra_swizzle() {
        let reference: Reference = serde_json::from_str(include_str!(
            "../../tests/fixtures/render_surface_reference.json"
        ))
        .expect("checked-in GoHTMX contour oracle");
        assert_eq!(reference.cases.len(), 16, "reference coverage changed");

        for case in reference.cases {
            let pixels = contour_bgra(
                case.width,
                case.height,
                case.position,
                case.ground,
                case.ink,
            );
            for sample in case.samples {
                let start = ((sample.y * case.width + sample.x) * 4) as usize;
                let bgra: [u8; 4] = pixels[start..start + 4].try_into().expect("pixel");
                assert_eq!(
                    [bgra[2], bgra[1], bgra[0], bgra[3]],
                    sample.rgba,
                    "{}x{} at {} ({}, {})",
                    case.width,
                    case.height,
                    case.position,
                    sample.x,
                    sample.y
                );
            }
        }
    }

    #[test]
    fn invalid_unicode_colors_are_rejected_without_byte_slicing() {
        assert_eq!(rgba_from_color("#aébcd"), None);
        assert_eq!(rgba_from_color("#한글"), None);
        assert_eq!(rgba_from_color("#bad!"), None);
    }

    #[test]
    fn header_uses_declared_title_or_default_never_the_image_label() {
        let node: ScreenNode = serde_json::from_value(serde_json::json!({
            "id":"surface", "type":"rendering/RenderSurface",
            "props":{"label":"Image name", "description":"Declared description"}
        }))
        .expect("surface node");
        assert_eq!(
            header_text(&node),
            ("RenderSurface".into(), "Declared description".into())
        );
        let titled: ScreenNode = serde_json::from_value(serde_json::json!({
            "id":"surface", "type":"rendering/RenderSurface",
            "props":{"title":"Declared title", "label":"Image name"}
        }))
        .expect("surface node");
        assert_eq!(header_text(&titled).0, "Declared title");
        assert!(shows_header(&titled));
        let hidden: ScreenNode = serde_json::from_value(serde_json::json!({
            "id":"surface", "type":"rendering/RenderSurface", "props":{"hideHeader":true}
        }))
        .expect("surface node");
        assert!(!shows_header(&hidden));
    }
}
