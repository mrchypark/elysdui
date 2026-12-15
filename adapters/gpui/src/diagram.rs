//! Native Mermaid layout feeds the fork's existing SVG image renderer.
use crate::profile::{MAX_NODES, MAX_STRING_BYTES};
use mermaid_rs_renderer::{
    LayoutConfig, Theme, compute_layout, parse_mermaid_strict, render::render_svg_with_dimensions,
};

pub(crate) fn render(source: &str, dark: bool) -> Result<String, String> {
    if source.len() > MAX_STRING_BYTES {
        return Err("Diagram source exceeds the SDUI text limit.".into());
    }
    let parsed = parse_mermaid_strict(source).map_err(|error| error.to_string())?;
    if parsed.graph.nodes.len() > MAX_NODES || parsed.graph.edges.len() > MAX_NODES * 4 {
        return Err("Diagram exceeds the SDUI node or edge limit.".into());
    }
    let theme = if dark { Theme::dark() } else { Theme::modern() };
    let config = LayoutConfig::default();
    let layout = compute_layout(&parsed.graph, &theme, &config);
    Ok(render_svg_with_dimensions(
        &layout,
        &theme,
        &config,
        Some((960., 540.)),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caller_mermaid_renders_native_svg_and_labels() {
        for dark in [false, true] {
            let svg = render("graph LR; tokens --> components --> app", dark).unwrap();
            assert!(svg.contains("tokens") && svg.contains("components") && svg.contains("app"));
            let image = gpui::Image::from_bytes(gpui::ImageFormat::Svg, svg.into_bytes())
                .to_image_data(gpui::SvgRenderer::new(std::sync::Arc::new(())))
                .unwrap();
            assert!(
                i32::from(image.size(0).width) <= 1920 && i32::from(image.size(0).height) <= 1080
            );
        }
    }
    #[test]
    fn malformed_or_oversized_diagrams_return_errors() {
        assert!(render("this is not a Mermaid diagram", false).is_err());
        assert!(render(&"x".repeat(MAX_STRING_BYTES + 1), false).is_err());
    }
}
