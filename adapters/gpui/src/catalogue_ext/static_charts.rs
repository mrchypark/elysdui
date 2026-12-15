use gpui::{AnyElement, App, SharedString};

use crate::{catalogue::render_ely_chart, dashboard::ScreenNode};

pub(crate) fn render(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    cx: &App,
) -> Option<AnyElement> {
    match kind {
        "charts/SankeyChart"
        | "charts/Treemap"
        | "charts/Sunburst"
        | "charts/BoxPlot"
        | "charts/ViolinPlot"
        | "charts/ProgressChart" => Some(render_ely_chart(kind, node, eid, cx)),
        _ => None,
    }
}
