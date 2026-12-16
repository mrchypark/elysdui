use super::*;
use ely_gpui_component::charts::{
    AdvancedChart, CirclePacking, ContourChart, DifferenceChart, GeoChart, GeoPoint, HexbinChart,
    HorizonChart, ParallelSetsChart, PolarChart, RadialLineChart, RidgelineChart, Series, Slice,
    SurfaceChart, TreeChart, advanced,
};

pub(super) fn render(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    view: &gpui::WeakEntity<CatalogueView>,
    key: &str,
    current: Option<&Value>,
) -> Option<AnyElement> {
    let get = |name: &str| node.props.get(name).unwrap_or(&Value::Null);
    let rows = |name: &str| get(name).as_array().map(Vec::as_slice).unwrap_or_default();
    let num = |x: &Value| x.as_f64().unwrap_or_default();
    let label = |x: &Value| x["label"].as_str().unwrap_or_default().to_owned();
    let id = gpui::ElementId::from(eid.clone());
    let values = || rows("items").iter().map(|x| num(&x["value"]));
    let labels = || rows("items").iter().map(label);
    let points = || rows("points").iter().map(|x| (num(&x["x"]), num(&x["y"])));
    let slices = || {
        rows("slices")
            .iter()
            .map(|x| Slice::new(label(x), num(&x["value"])))
    };
    let chart = match kind {
        "charts/AdvancedChart" => {
            let emit = |event: &'static str| {
                let v = view.clone();
                let k = key.to_owned();
                let ty = node.node_type.clone();
                move |value: Value, cx: &mut App| {
                    let _ = v.update(cx, |this, cx| this.trigger_event(&k, &ty, event, value, cx));
                }
            };
            let select = emit("change");
            let cursor = emit("ely:action");
            let viewport = emit("ely:action");
            let mut line = advanced::Series::line("value");
            for y in values() {
                line.push_y(y).ok()?;
            }
            AdvancedChart::new(id)
                .series(line)
                .selected_x(current.unwrap_or(get("selectedX")).as_f64())
                .show_legend(get("showLegend").as_bool().unwrap_or(true))
                .show_hover(get("showHover").as_bool().unwrap_or(true))
                .revision(get("revision").as_u64().unwrap_or_default())
                .reset_token(get("resetToken").as_u64().unwrap_or_default())
                .on_select(move |x, _, cx| select(json!(x), cx))
                .on_cursor(move |x, _, cx| cursor(json!({"action": "cursor", "x": x}), cx))
                .on_viewport_change(move |vp, _, cx| {
                    let bounds = vp.as_ref().map(|v| [v.x.min, v.x.max, v.y.min, v.y.max]);
                    viewport(json!({"action": "viewport", "bounds": bounds}), cx)
                })
                .size_full()
                .into_any_element()
        }
        "charts/DifferenceChart" => DifferenceChart::new(id, labels())
            .primary(Series::new("value", values()))
            .baseline(Series::new(
                "baseline",
                rows("items").iter().map(|x| num(&x["baseline"])),
            ))
            .into_any_element(),
        "charts/HorizonChart" => HorizonChart::new(id, labels())
            .series(Series::new("value", values()))
            .into_any_element(),
        "charts/RadialLineChart" => RadialLineChart::new(id, labels())
            .series(Series::new("value", values()))
            .into_any_element(),
        "charts/ContourChart" => ContourChart::from_points(id, points()).into_any_element(),
        "charts/HexbinChart" => HexbinChart::new(id).points(points()).into_any_element(),
        "charts/GeoChart" => {
            GeoChart::new(id)
                .points(rows("points").iter().map(|x| {
                    GeoPoint::new(label(x), num(&x["lon"]), num(&x["lat"]), num(&x["value"]))
                }))
                .into_any_element()
        }
        "charts/TreeChart" => TreeChart::from_slices(id, slices()).into_any_element(),
        "charts/CirclePacking" => CirclePacking::new(id, slices()).into_any_element(),
        "charts/PolarChart" => rows("slices")
            .iter()
            .fold(PolarChart::new(id), |c, x| {
                c.slice(label(x), num(&x["value"]))
            })
            .into_any_element(),
        "charts/RidgelineChart" => rows("groups")
            .iter()
            .fold(RidgelineChart::new(id), |c, x| {
                c.group(
                    label(x),
                    x["values"].as_array().into_iter().flatten().map(num),
                )
            })
            .into_any_element(),
        "charts/SurfaceChart" => {
            let grid = rows("grid");
            let cols = grid.first()?.as_array()?.len();
            if grid.len() < 2
                || cols < 2
                || grid
                    .iter()
                    .any(|r| r.as_array().map(Vec::len) != Some(cols))
            {
                return None;
            }
            SurfaceChart::from_grid(
                id,
                cols,
                grid.len(),
                grid.iter()
                    .flat_map(|r| r.as_array().into_iter().flatten().map(num)),
            )
            .into_any_element()
        }
        "charts/ParallelSetsChart" => {
            let names = |v: &Value| v.as_str().unwrap_or_default().to_owned();
            let mut chart = ParallelSetsChart::new(id, rows("dimensions").iter().map(names));
            for r in rows("ribbons") {
                let path = r["path"].as_array()?;
                if path.len() != rows("dimensions").len() {
                    return None;
                }
                chart = chart.ribbon(path.iter().map(names), num(&r["count"]));
            }
            chart.into_any_element()
        }
        _ => return None,
    };
    Some(
        div()
            .debug_selector(|| "native-chart".into())
            .w_full()
            .h(px(240.))
            .child(chart)
            .into_any_element(),
    )
}
