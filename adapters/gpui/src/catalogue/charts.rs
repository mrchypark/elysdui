use super::*;

pub(crate) fn render_ely_chart(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    cx: &App,
) -> AnyElement {
    let svg = chart_svg_document(kind, node, &chart_palette(cx));
    let selector = chart_debug_selector(kind);
    let caption = prop_str(node, "caption").unwrap_or_default();
    let aria_label = prop_str(node, "ariaLabel")
        .filter(|label| !label.is_empty())
        .unwrap_or_else(|| caption.clone());
    let description = ["segments", "points", "items", "nodes"]
        .into_iter()
        .filter_map(|key| node.props.get(key).and_then(Value::as_array))
        .flatten()
        .filter_map(|item| item.get("label").and_then(Value::as_str))
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    let plot = div().w_full().aspect_ratio(320. / 180.).child(
        img(ImageSource::Image(Arc::new(Image::from_bytes(
            ImageFormat::Svg,
            svg.into_bytes(),
        ))))
        .size_full(),
    );
    let content = if caption.is_empty() {
        v_stack().w_full().child(plot)
    } else {
        v_stack()
            .w_full()
            .gap_1()
            .child(
                div()
                    .debug_selector(|| "chart-caption".into())
                    .child(Caption::new(caption)),
            )
            .child(plot)
    };
    div()
        .id(eid.clone())
        .role(gpui::Role::Image)
        .aria_label(aria_label)
        .aria_description(description)
        .debug_selector(move || selector.into())
        .w_full()
        .flex()
        .flex_col()
        .child(content)
        .into_any_element()
}

fn chart_debug_selector(kind: &str) -> &'static str {
    match kind {
        "charts/PieChart" => "chart-pie",
        "charts/ScatterChart" => "chart-scatter",
        "charts/BarChart" => "chart-bar",
        "charts/AreaChart" => "chart-area",
        "charts/RadarChart" => "chart-radar",
        "charts/FunnelChart" | "charts/SankeyChart" => "chart-funnel",
        "charts/Bullet Chart" | "charts/ProgressChart" => "chart-bullet",
        "charts/WaterfallChart" => "chart-waterfall",
        "charts/Histogram" | "charts/BoxPlot" | "charts/ViolinPlot" => "chart-histogram",
        "charts/Treemap" | "charts/Sunburst" => "chart-treemap",
        _ => "chart-line",
    }
}

#[derive(Clone)]
struct ChartPalette {
    primary: String,
    border: String,
    surface: String,
    foreground: String,
    chart: [String; 8],
}

fn chart_palette(cx: &App) -> ChartPalette {
    let colors = &cx.theme().colors;
    let theme_palette = cx.theme().palette();
    ChartPalette {
        primary: svg_color(colors.accent),
        border: svg_color(colors.border),
        surface: svg_color(colors.surface),
        foreground: svg_color(colors.fg),
        chart: std::array::from_fn(|index| svg_color(theme_palette.hue(index, "chart SVG"))),
    }
}

fn svg_color(color: Hsla) -> String {
    let rgba = Rgba::from(color);
    format!(
        "#{:02x}{:02x}{:02x}",
        (rgba.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba.b.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn chart_svg_document(kind: &str, node: &ScreenNode, palette: &ChartPalette) -> String {
    let view_box = chart_view_box(prop_str(node, "viewBox").as_deref());
    let body = match kind {
        "charts/PieChart" => chart_paths(node, "segments", palette),
        "charts/ScatterChart" => chart_circles(node, palette),
        "charts/BarChart" => chart_bars(node, palette),
        "charts/AreaChart" => chart_area(node, palette),
        "charts/RadarChart" => chart_radar(node, palette),
        "charts/FunnelChart" | "charts/SankeyChart" => chart_funnel(node, palette),
        "charts/Bullet Chart" | "charts/ProgressChart" => chart_bullet(node, palette),
        "charts/WaterfallChart" => chart_bars(node, palette),
        "charts/Histogram" | "charts/BoxPlot" | "charts/ViolinPlot" => chart_bars(node, palette),
        "charts/Treemap" | "charts/Sunburst" => chart_treemap(node, palette),
        _ => chart_line(node, palette),
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="540" viewBox="{view_box}">{body}</svg>"#
    )
}

fn chart_view_box(raw: Option<&str>) -> String {
    let values: Vec<f64> = raw
        .into_iter()
        .flat_map(|value| value.split(|ch: char| ch == ',' || ch.is_whitespace()))
        .filter(|value| !value.is_empty())
        .filter_map(|value| value.parse::<f64>().ok())
        .collect();
    if values.len() == 4
        && values
            .iter()
            .all(|value| value.is_finite() && (*value as f32).is_finite())
        && values[2] as f32 > 0.0
        && values[3] as f32 > 0.0
    {
        values
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        "0 0 320 180".into()
    }
}

fn chart_paths(node: &ScreenNode, key: &str, palette: &ChartPalette) -> String {
    node.props
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("path").and_then(Value::as_str))
        .filter(|path| !path.trim().is_empty())
        .enumerate()
        .map(|(index, path)| {
            format!(
                r##"<path d="{}" fill="{}" stroke="{}" stroke-width="1"/>"##,
                escape_svg_attr(path),
                chart_color(index, palette),
                palette.surface,
            )
        })
        .collect()
}

fn chart_circles(node: &ScreenNode, palette: &ChartPalette) -> String {
    node.props
        .get("points")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|point| {
            let x = point.get("x").and_then(value_to_f64).unwrap_or(0.0);
            let y = point.get("y").and_then(value_to_f64).unwrap_or(0.0);
            let r = point.get("r").and_then(value_to_f64).unwrap_or(0.0);
            (x.is_finite() && y.is_finite() && r.is_finite() && r >= 0.0).then(|| (x, y, r))
        })
        .enumerate()
        .map(|(index, (x, y, r))| {
            format!(
                r##"<circle cx="{x}" cy="{y}" r="{r}" fill="{}"/>"##,
                chart_color(index, palette)
            )
        })
        .collect()
}

fn chart_bars(node: &ScreenNode, palette: &ChartPalette) -> String {
    node.props
        .get("bars")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|bar| {
            let x = bar.get("x").and_then(value_to_f64).unwrap_or(0.0);
            let y = bar.get("y").and_then(value_to_f64).unwrap_or(0.0);
            let width = bar.get("width").and_then(value_to_f64).unwrap_or(0.0);
            let height = bar.get("height").and_then(value_to_f64).unwrap_or(0.0);
            (x.is_finite()
                && y.is_finite()
                && width.is_finite()
                && height.is_finite()
                && width >= 0.0
                && height >= 0.0)
                .then(|| (x, y, width, height))
        })
        .enumerate()
        .map(|(index, (x, y, width, height))| {
            format!(
                r##"<rect x="{x}" y="{y}" width="{width}" height="{height}" fill="{}"/>"##,
                chart_color(index, palette)
            )
        })
        .collect()
}

fn chart_radar(node: &ScreenNode, palette: &ChartPalette) -> String {
    let polygon = |key: &str,
                   class: &str,
                   fill: &str,
                   fill_opacity: Option<f32>,
                   stroke: &str,
                   stroke_width: u8| {
        prop_str(node, key)
            .filter(|points| !points.trim().is_empty())
            .map(|points| {
                format!(
                    r##"<polygon class="{class}" points="{}" fill="{fill}"{} stroke="{stroke}" stroke-width="{stroke_width}"/>"##,
                    escape_svg_attr(&points),
                    fill_opacity
                        .map(|opacity| format!(r##" fill-opacity="{opacity}""##))
                        .unwrap_or_default(),
                )
            })
            .unwrap_or_default()
    };
    format!(
        "{}{}",
        polygon(
            "gridPoints",
            "ely-data__radar-grid",
            "none",
            None,
            &palette.border,
            1,
        ),
        polygon(
            "points",
            "ely-data__radar",
            &palette.primary,
            Some(0.22),
            &palette.primary,
            2,
        )
    )
}

fn chart_funnel(node: &ScreenNode, palette: &ChartPalette) -> String {
    let links = node
        .props
        .get("links")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|link| link.get("path").and_then(Value::as_str))
        .filter(|path| !path.trim().is_empty())
        .map(|path| {
            format!(
                r##"<path class="ely-data__flow" d="{}" fill="none" stroke="{}"/>"##,
                escape_svg_attr(path),
                palette.primary
            )
        })
        .collect::<String>();
    let nodes = node
        .props
        .get("nodes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let x = item.get("x").and_then(value_to_f64).unwrap_or(0.0);
            let y = item.get("y").and_then(value_to_f64).unwrap_or(0.0);
            let width = item.get("width").and_then(value_to_f64).unwrap_or(0.0);
            let height = item.get("height").and_then(value_to_f64).unwrap_or(0.0);
            let label_y = item.get("labelY").and_then(value_to_f64).unwrap_or(0.0);
            (x.is_finite() && y.is_finite() && width.is_finite() && height.is_finite() && label_y.is_finite() && width >= 0.0 && height >= 0.0).then(|| {
                let label = item.get("label").and_then(Value::as_str).unwrap_or_default();
                format!(r##"<rect class="ely-data__node" x="{x}" y="{y}" width="{width}" height="{height}" fill="{}"/><text x="{x}" y="{label_y}" fill="{}">{}</text>"##, palette.primary, palette.foreground, escape_svg_attr(label))
            })
        })
        .collect::<String>();
    format!("{links}{nodes}")
}

fn chart_treemap(node: &ScreenNode, palette: &ChartPalette) -> String {
    node.props
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(index, item)| {
            let x = item.get("x").and_then(value_to_f64).unwrap_or(0.0);
            let y = item.get("y").and_then(value_to_f64).unwrap_or(0.0);
            let width = item.get("width").and_then(value_to_f64).unwrap_or(0.0);
            let height = item.get("height").and_then(value_to_f64).unwrap_or(0.0);
            let text_x = item.get("textX").and_then(value_to_f64).unwrap_or(0.0);
            let text_y = item.get("textY").and_then(value_to_f64).unwrap_or(0.0);
            (x.is_finite() && y.is_finite() && width.is_finite() && height.is_finite() && text_x.is_finite() && text_y.is_finite() && width >= 0.0 && height >= 0.0).then(|| {
                let label = item.get("label").and_then(Value::as_str).unwrap_or_default();
                format!(r##"<rect class="ely-data__tile" x="{x}" y="{y}" width="{width}" height="{height}" fill="{}"/><text x="{text_x}" y="{text_y}" fill="{}">{}</text>"##, chart_color(index, palette), palette.foreground, escape_svg_attr(label))
            })
        })
        .collect()
}

fn chart_bullet(node: &ScreenNode, palette: &ChartPalette) -> String {
    let max = prop_f64(node, "max")
        .filter(|max| *max > 0.0)
        .unwrap_or(0.0);
    let value = prop_f64(node, "value").filter(|value| *value >= 0.0);
    let target = prop_f64(node, "target").filter(|target| *target >= 0.0);
    if max == 0.0 || (value.is_none() && target.is_none()) {
        return String::new();
    }
    let width = 320.0;
    let value_width = value.unwrap_or(0.0).min(max) / max * width;
    let target_x = target.unwrap_or(0.0).min(max) / max * width;
    format!(
        r##"<rect x="0" y="40" width="{width}" height="40" fill="{}"/><rect x="0" y="50" width="{value_width}" height="20" fill="{}"/><line x1="{target_x}" x2="{target_x}" y1="32" y2="88" stroke="{}" stroke-width="3"/>"##,
        palette.border, palette.primary, palette.foreground,
    )
}

fn chart_area(node: &ScreenNode, palette: &ChartPalette) -> String {
    prop_str(node, "areaPath")
        .filter(|path| !path.trim().is_empty())
        .map(|path| {
            format!(
                r##"<path d="{}" fill="{}" fill-opacity="0.22" stroke="{}" stroke-width="2"/>"##,
                escape_svg_attr(&path),
                palette.primary,
                palette.primary,
            )
        })
        .unwrap_or_else(|| chart_bars(node, palette))
}

fn chart_line(node: &ScreenNode, palette: &ChartPalette) -> String {
    let grid = prop_str(node, "gridPath")
        .filter(|path| !path.trim().is_empty())
        .map(|path| {
            format!(
                r##"<path d="{}" fill="none" stroke="{}" stroke-width="1"/>"##,
                escape_svg_attr(&path),
                palette.border
            )
        })
        .unwrap_or_default();
    let points = prop_str(node, "points")
        .filter(|points| !points.trim().is_empty())
        .map(|points| {
            format!(
                r##"<polyline points="{}" fill="none" stroke="{}" stroke-width="2"/>"##,
                escape_svg_attr(&points),
                palette.primary
            )
        })
        .unwrap_or_default();
    format!("{grid}{points}")
}

fn chart_color(index: usize, palette: &ChartPalette) -> &str {
    &palette.chart[index % palette.chart.len()]
}

fn escape_svg_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ely_gpui_component::init_for_tests;
    use gpui::TestAppContext;

    #[gpui::test]
    fn chart_svg_documents_decode_with_the_native_renderer(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let palette = cx.update(|cx| chart_palette(cx));
        let cases = [
            (
                "charts/PieChart",
                json!({"viewBox": "0 0 100 100", "segments": [{"label": "A", "path": "M50 50 L50 0 A50 50 0 1 1 0 50 Z"}]}),
            ),
            (
                "charts/ScatterChart",
                json!({"viewBox": "0 0 100 100", "points": [{"label": "A", "x": 10, "y": 20, "r": 5}]}),
            ),
            (
                "charts/BarChart",
                json!({"viewBox": "0 0 100 100", "bars": [{"x": 10, "y": 20, "width": 30, "height": 40}]}),
            ),
            (
                "charts/AreaChart",
                json!({"viewBox": "0 0 100 100", "areaPath": "M0 100 L50 20 L100 100 Z"}),
            ),
            (
                "charts/LineChart",
                json!({"viewBox": "0 0 100 100", "gridPath": "M0 50H100", "points": "0,90 50,10 100,70"}),
            ),
            (
                "charts/RadarChart",
                json!({"viewBox": "0 0 100 100", "gridPoints": "50,5 95,40 78,95 22,95 5,40", "points": "50,20 80,42 70,80 30,75 20,45"}),
            ),
            (
                "charts/FunnelChart",
                json!({"viewBox": "0 0 100 100", "links": [{"path": "M10 20H90V80H10Z"}], "nodes": [{"label": "In", "x": 10, "y": 20, "width": 10, "height": 60, "labelY": 15}]}),
            ),
            (
                "charts/Bullet Chart",
                json!({"max": 100, "value": "72", "target": "85"}),
            ),
            (
                "charts/WaterfallChart",
                json!({"viewBox": "0 0 100 100", "bars": [{"x": 10, "y": 20, "width": 30, "height": 40}]}),
            ),
            (
                "charts/Histogram",
                json!({"viewBox": "0 0 100 100", "bars": [{"x": 10, "y": 20, "width": 30, "height": 40}]}),
            ),
            (
                "charts/Treemap",
                json!({"viewBox": "0 0 100 100", "items": [{"label": "Alpha", "x": 0, "y": 0, "width": 50, "height": 100, "textX": 5, "textY": 20}]}),
            ),
        ];
        for (kind, props) in cases {
            let node: ScreenNode = serde_json::from_value(json!({
                "id": "chart",
                "type": kind,
                "props": props,
            }))
            .expect("valid chart node");
            let document = chart_svg_document(kind, &node, &palette);
            Image::from_bytes(ImageFormat::Svg, document.into_bytes())
                .to_image_data(gpui::SvgRenderer::new(Arc::new(())))
                .expect("declared chart geometry must decode as native SVG");
        }
    }

    #[gpui::test]
    fn static_chart_svg_keeps_every_accepted_array_entry(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let palette = cx.update(|cx| chart_palette(cx));
        const COUNT: usize = 2049;
        let links = (0..COUNT)
            .map(|index| json!({"path": format!("M{index} 0H{index}")}))
            .collect::<Vec<_>>();
        let items = (0..COUNT)
            .map(|index| json!({"label": format!("Tile {index}"), "x": index, "y": 0, "width": 1, "height": 1, "textX": index, "textY": 1}))
            .collect::<Vec<_>>();

        let funnel: ScreenNode = serde_json::from_value(json!({
            "id": "funnel", "type": "charts/FunnelChart", "props": {"links": links}
        }))
        .unwrap();
        let treemap: ScreenNode = serde_json::from_value(json!({
            "id": "treemap", "type": "charts/Treemap", "props": {"items": items}
        }))
        .unwrap();

        assert_eq!(
            chart_svg_document("charts/FunnelChart", &funnel, &palette)
                .matches("class=\"ely-data__flow\"")
                .count(),
            COUNT
        );
        assert_eq!(
            chart_svg_document("charts/Treemap", &treemap, &palette)
                .matches("class=\"ely-data__tile\"")
                .count(),
            COUNT
        );
    }

    #[gpui::test]
    fn static_chart_svg_defaults_omitted_optional_coordinates_to_zero(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let palette = cx.update(|cx| chart_palette(cx));
        let funnel: ScreenNode = serde_json::from_value(json!({
            "id": "funnel", "type": "charts/FunnelChart", "props": {"nodes": [{"label": "Source"}]}
        }))
        .unwrap();
        let treemap: ScreenNode = serde_json::from_value(json!({
            "id": "treemap", "type": "charts/Treemap", "props": {"items": [{"label": "Tile"}]}
        }))
        .unwrap();

        assert!(
            chart_svg_document("charts/FunnelChart", &funnel, &palette)
                .contains("x=\"0\" y=\"0\" width=\"0\" height=\"0\"")
        );
        assert!(
            chart_svg_document("charts/Treemap", &treemap, &palette)
                .contains("x=\"0\" y=\"0\" width=\"0\" height=\"0\"")
        );
    }

    #[gpui::test]
    fn chart_viewbox_boundaries_do_not_control_raster_allocation(cx: &mut TestAppContext) {
        cx.update(init_for_tests);
        let palette = cx.update(|cx| chart_palette(cx));
        for view_box in [
            "0 0 100000000 100000000",
            "0 0 1e308 1e308",
            "0 0 1e-308 1e-308",
            "0 0 0 0",
        ] {
            let node: ScreenNode = serde_json::from_value(json!({"id":"bounded-chart","type":"charts/LineChart","props":{"viewBox":view_box,"points":"0,0 10,10"}})).unwrap();
            let svg = chart_svg_document("charts/LineChart", &node, &palette);
            assert!(
                svg.contains("width=\"960\" height=\"540\""),
                "viewBox must not set raster allocation"
            );
            let image = Image::from_bytes(ImageFormat::Svg, svg.into_bytes())
                .to_image_data(gpui::SvgRenderer::new(Arc::new(())))
                .expect("bounded SVG");
            // GPUI oversamples SVG images by two for display quality.
            assert!(i32::from(image.size(0).width) > 0 && i32::from(image.size(0).width) <= 1920);
            assert!(i32::from(image.size(0).height) > 0 && i32::from(image.size(0).height) <= 1080);
        }
    }

    #[gpui::test]
    fn chart_svg_uses_light_and_dark_theme_palette_without_changing_geometry(
        cx: &mut TestAppContext,
    ) {
        use ely_gpui_component::theme::{Mode, Theme};

        cx.update(init_for_tests);
        let node: ScreenNode = serde_json::from_value(json!({
            "id": "radar",
            "type": "charts/RadarChart",
            "props": {
                "viewBox": "0 0 100 100",
                "gridPoints": "50,5 95,40 78,95 22,95 5,40",
                "points": "50,20 80,42 70,80 30,75 20,45"
            }
        }))
        .unwrap();
        let pie: ScreenNode = serde_json::from_value(json!({
            "id": "pie",
            "type": "charts/PieChart",
            "props": {"viewBox": "0 0 100 100", "segments": [{"path": "M0 0H100V100Z"}]}
        }))
        .unwrap();

        let light = cx.update(|cx| {
            Theme::set_mode_now(Mode::Light, cx);
            let palette = chart_palette(cx);
            (
                chart_svg_document("charts/RadarChart", &node, &palette),
                chart_svg_document("charts/PieChart", &pie, &palette),
                palette,
            )
        });
        let dark = cx.update(|cx| {
            Theme::set_mode_now(Mode::Dark, cx);
            let palette = chart_palette(cx);
            (
                chart_svg_document("charts/RadarChart", &node, &palette),
                chart_svg_document("charts/PieChart", &pie, &palette),
                palette,
            )
        });

        for (radar, paths, palette) in [&light, &dark] {
            assert!(radar.contains(&format!(
                r#"class="ely-data__radar-grid" points="50,5 95,40 78,95 22,95 5,40" fill="none" stroke="{}" stroke-width="1""#,
                palette.border
            )));
            assert!(radar.contains(&format!(
                r#"class="ely-data__radar" points="50,20 80,42 70,80 30,75 20,45" fill="{}" fill-opacity="0.22" stroke="{}" stroke-width="2""#,
                palette.primary, palette.primary
            )));
            assert!(paths.contains(&format!(
                r#"d="M0 0H100V100Z" fill="{}" stroke="{}""#,
                palette.chart[0], palette.surface
            )));
            assert!(radar.contains("viewBox=\"0 0 100 100\""));
        }
        assert_ne!(light.0, dark.0);
        assert_ne!(light.1, dark.1);
    }
}
