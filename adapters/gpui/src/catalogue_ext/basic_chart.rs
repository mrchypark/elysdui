use ely_gpui_component::theme::ActiveTheme;
use ely_gpui_component::{
    layout::v_stack,
    typography::{Caption, Label},
};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, PathBuilder, SharedString,
    Styled, WeakEntity, Window, canvas, div, fill, point, px,
};
use serde_json::Value;

use crate::{
    catalogue::{CatalogueView, prop_str},
    dashboard::ScreenNode,
};

#[derive(Clone)]
struct Point {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

pub(crate) fn render(
    kind: &str,
    node: &ScreenNode,
    _eid: &SharedString,
    _state_key: &str,
    _view_state: &CatalogueView,
    _window: &mut Window,
    cx: &mut App,
    _view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    if kind != "basic/chart" {
        return None;
    }
    let bar = prop_str(node, "type").as_deref() == Some("bar");
    let points = points(node, bar);
    let mode = if bar { "bar" } else { "line" };
    let title = prop_str(node, "label").unwrap_or_default();
    let id = node.id.clone();
    let accent = cx.theme().colors.accent;
    let border = cx.theme().colors.border;
    let paint_points = points.clone();
    let mut labels = v_stack().gap_1();
    for (index, item) in node
        .props
        .get("points")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(label) = item
            .get("label")
            .and_then(Value::as_str)
            .filter(|label| !label.is_empty())
        {
            labels = labels.child(
                div()
                    .debug_selector({
                        let id = id.clone();
                        move || format!("basic-chart-{id}-label-{index}")
                    })
                    .child(Label::new(label.to_owned())),
            );
        }
    }
    Some(
        v_stack()
            .gap_1()
            .when(!title.is_empty(), |stack| {
                stack.child(
                    div()
                        .debug_selector({
                            let id = id.clone();
                            move || format!("basic-chart-{id}-caption")
                        })
                        .child(Caption::new(title)),
                )
            })
            .child(
                div()
                    .debug_selector({
                        let id = id.clone();
                        move || format!("basic-chart-{id}-{mode}")
                    })
                    .w_full()
                    .aspect_ratio(320. / 120.)
                    .overflow_hidden()
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                let scale_x = f32::from(bounds.size.width) / 320.;
                                let scale_y = f32::from(bounds.size.height) / 120.;
                                for y in [20., 60., 100.] {
                                    let mut grid = PathBuilder::stroke(px(1.));
                                    grid.move_to(bounds.origin + point(px(0.), px(y * scale_y)));
                                    grid.line_to(
                                        bounds.origin + point(bounds.size.width, px(y * scale_y)),
                                    );
                                    if let Ok(path) = grid.build() {
                                        window.paint_path(path, border);
                                    }
                                }
                                if bar {
                                    for entry in &paint_points {
                                        if entry.width < 0.
                                            || entry.height < 0.
                                            || !(entry.x + entry.width).is_finite()
                                            || !(entry.y + entry.height).is_finite()
                                            || !(entry.x * scale_x).is_finite()
                                            || !(entry.y * scale_y).is_finite()
                                            || !((entry.x + entry.width) * scale_x).is_finite()
                                            || !((entry.y + entry.height) * scale_y).is_finite()
                                        {
                                            continue;
                                        }
                                        window.paint_quad(fill(
                                            gpui::Bounds::from_corners(
                                                bounds.origin
                                                    + point(
                                                        px(entry.x * scale_x),
                                                        px(entry.y * scale_y),
                                                    ),
                                                bounds.origin
                                                    + point(
                                                        px((entry.x + entry.width) * scale_x),
                                                        px((entry.y + entry.height) * scale_y),
                                                    ),
                                            ),
                                            accent,
                                        ));
                                    }
                                } else {
                                    let points: Vec<_> = paint_points
                                        .iter()
                                        .filter(|entry| {
                                            (entry.x * scale_x).is_finite()
                                                && (entry.y * scale_y).is_finite()
                                        })
                                        .collect();
                                    if let Some(first) = points.first() {
                                        let mut line = PathBuilder::stroke(px(2.));
                                        line.move_to(
                                            bounds.origin
                                                + point(
                                                    px(first.x * scale_x),
                                                    px(first.y * scale_y),
                                                ),
                                        );
                                        for entry in points.iter().skip(1) {
                                            line.line_to(
                                                bounds.origin
                                                    + point(
                                                        px(entry.x * scale_x),
                                                        px(entry.y * scale_y),
                                                    ),
                                            );
                                        }
                                        if points.len() > 1 {
                                            if let Ok(path) = line.build() {
                                                window.paint_path(path, accent);
                                            }
                                        }
                                    }
                                    for entry in points {
                                        let center = bounds.origin
                                            + point(px(entry.x * scale_x), px(entry.y * scale_y));
                                        window.paint_quad(
                                            fill(
                                                gpui::Bounds::from_corners(
                                                    center - point(px(3.), px(3.)),
                                                    center + point(px(3.), px(3.)),
                                                ),
                                                accent,
                                            )
                                            .corner_radii(px(3.)),
                                        );
                                    }
                                }
                            },
                        )
                        .size_full(),
                    ),
            )
            .child(labels)
            .into_any_element(),
    )
}

fn points(node: &ScreenNode, bar: bool) -> Vec<Point> {
    node.props
        .get("points")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| {
            let x = value.get("x").and_then(Value::as_f64).unwrap_or_default();
            let y = value.get("y").and_then(Value::as_f64).unwrap_or_default();
            let height = value
                .get("height")
                .and_then(Value::as_f64)
                .unwrap_or_default();
            let width = value
                .get("width")
                .and_then(Value::as_f64)
                .filter(|width| width.is_finite() && *width != 0.)
                .unwrap_or(16.);
            let point = [x as f32, y as f32, width as f32, height as f32];
            if point.iter().all(|value| value.is_finite())
                && (!bar || (x.is_finite() && y.is_finite()))
            {
                Some(Point {
                    x: x as f32,
                    y: y as f32,
                    width: width as f32,
                    height: height as f32,
                })
            } else {
                None
            }
        })
        .collect()
}
