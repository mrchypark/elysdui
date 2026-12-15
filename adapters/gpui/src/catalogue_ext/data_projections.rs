use std::{rc::Rc, time::Duration};

use ely_gpui_component::{
    dashboard::{Health, Service, ServiceStatus, UptimeBar},
    layout::v_stack,
    tables::Table,
    terminal::{CommandBlock, CommandState, LogLevel, LogLine, LogViewer},
    typography::Caption,
};
use gpui::{
    AnyElement, App, IntoElement, ParentElement, SharedString, Styled, WeakEntity, Window, div, px,
};
use jiff::civil::date;
use serde_json::Value;

use crate::{
    catalogue::{prop_disabled, CatalogueView},
    dashboard::ScreenNode,
};

#[derive(Debug, PartialEq)]
struct HeatmapProjection {
    columns: Vec<String>,
    rows: Vec<(String, Vec<HeatmapCell>)>,
}

#[derive(Debug, PartialEq)]
struct HeatmapCell {
    value: String,
    level: String,
}

#[derive(Debug, PartialEq)]
struct LogProjection {
    lines: Vec<(String, String, String, String)>,
    least: String,
    query: String,
    follow: bool,
}

#[derive(Debug, PartialEq)]
struct CommandProjection {
    cwd: String,
    command: String,
    output: String,
    state: String,
    status: String,
    duration: String,
}

#[derive(Debug, PartialEq)]
struct UptimeProjection {
    status_label: String,
    services: Vec<(String, Health, Option<f32>, Vec<Option<f32>>)>,
    health_checks: Vec<(String, String, String)>,
}

fn string(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn objects(value: Option<&Value>) -> impl Iterator<Item = &serde_json::Map<String, Value>> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
}

fn cell(cell: &serde_json::Map<String, Value>) -> Option<HeatmapCell> {
    let value = match cell.get("value")? {
        Value::String(value) => value.clone(),
        Value::Number(value) => value.to_string(),
        Value::Bool(value) => value.to_string(),
        _ => return None,
    };
    Some(HeatmapCell {
        value,
        level: string(cell.get("level")),
    })
}

fn heatmap(node: &ScreenNode) -> Option<HeatmapProjection> {
    let mut columns: Vec<_> = objects(node.props.get("columns"))
        .map(|column| string(column.get("label")))
        .collect();
    let mut rows: Vec<_> = objects(node.props.get("heatmapRows"))
        .filter_map(|row| {
            let label = string(row.get("label"));
            let cells: Vec<_> = objects(row.get("cells")).filter_map(cell).collect();
            (!cells.is_empty()).then_some((label, cells))
        })
        .collect();
    if rows.is_empty() {
        let cells: Vec<_> = objects(node.props.get("cells")).filter_map(cell).collect();
        if !cells.is_empty() {
            rows.push((String::new(), cells));
        }
    }
    let width = columns
        .len()
        .max(rows.iter().map(|(_, cells)| cells.len()).max().unwrap_or(0));
    if width == 0 {
        return None;
    }
    columns.resize(width, String::new());
    for (_, cells) in &mut rows {
        cells.resize_with(columns.len(), || HeatmapCell {
            value: String::new(),
            level: String::new(),
        });
    }
    Some(HeatmapProjection { columns, rows })
}

fn log_level(value: &str) -> LogLevel {
    match value.to_ascii_lowercase().as_str() {
        "trace" => LogLevel::Trace,
        "debug" => LogLevel::Debug,
        "warning" | "warn" => LogLevel::Warn,
        "error" | "failed" => LogLevel::Error,
        _ => LogLevel::Info,
    }
}

fn log(node: &ScreenNode) -> LogProjection {
    LogProjection {
        lines: objects(node.props.get("entries"))
            .map(|entry| {
                (
                    string(entry.get("time")),
                    string(entry.get("level")),
                    string(entry.get("target")),
                    string(entry.get("text")),
                )
            })
            .collect(),
        least: string(node.props.get("logLevel")),
        query: string(node.props.get("query")),
        follow: node
            .props
            .get("sourceLayout")
            .and_then(Value::as_bool)
            .unwrap_or(true),
    }
}

fn commands(node: &ScreenNode) -> Vec<CommandProjection> {
    fn append(block: &serde_json::Map<String, Value>, output: &mut Vec<CommandProjection>) {
        output.push(CommandProjection {
            cwd: string(block.get("cwd")),
            command: string(block.get("command")),
            output: string(block.get("output")),
            state: string(block.get("state")),
            status: string(block.get("status")),
            duration: string(block.get("duration")),
        });
        for nested in objects(block.get("commandBlocks")) {
            append(nested, output);
        }
    }
    let mut blocks = Vec::new();
    for block in objects(node.props.get("commandBlocks")) {
        append(block, &mut blocks);
    }
    if !blocks.is_empty() {
        return blocks;
    }
    let command = string(node.props.get("command"));
    (!command.is_empty())
        .then_some(CommandProjection {
            cwd: string(node.props.get("cwd")),
            command,
            output: string(node.props.get("output")),
            state: string(node.props.get("state")),
            status: string(node.props.get("status")),
            duration: string(node.props.get("duration")),
        })
        .into_iter()
        .collect()
}

fn health(value: &str) -> Health {
    match value.to_ascii_lowercase().as_str() {
        "maintenance" => Health::Maintenance,
        "degraded" | "warning" | "pending" => Health::Degraded,
        "partial-outage" | "partial_outage" => Health::PartialOutage,
        "failing" | "failed" | "error" | "major-outage" | "major_outage" => Health::MajorOutage,
        _ => Health::Operational,
    }
}

fn sample(value: &str) -> Option<f32> {
    match value.to_ascii_lowercase().as_str() {
        "ok" | "passing" | "operational" => Some(1.0),
        "warning" | "degraded" => Some(0.995),
        "error" | "failing" | "failed" | "major-outage" | "major_outage" => Some(0.0),
        _ => None,
    }
}

fn percentage(value: &str) -> Option<f32> {
    value
        .trim()
        .strip_suffix('%')
        .and_then(|value| value.trim().parse::<f32>().ok())
        .map(|value| value / 100.0)
        .filter(|value| (0.0..=1.0).contains(value))
}

fn uptime(node: &ScreenNode) -> UptimeProjection {
    let services: Vec<_> = objects(node.props.get("services"))
        .map(|service| {
            let samples: Vec<_> = objects(service.get("samples"))
                .map(|sample_value| sample(&string(sample_value.get("state"))))
                .collect();
            let uptime = percentage(&string(service.get("value"))).or_else(|| {
                let readings: Vec<_> = samples.iter().flatten().copied().collect();
                (!readings.is_empty()).then(|| readings.iter().sum::<f32>() / readings.len() as f32)
            });
            (
                string(service.get("label")),
                Health::Operational,
                uptime,
                samples,
            )
        })
        .collect();
    let service_state: std::collections::BTreeMap<_, _> = objects(node.props.get("serviceStatus"))
        .map(|service| {
            (
                string(service.get("label")),
                (
                    health(&string(service.get("state"))),
                    percentage(&string(service.get("value"))),
                ),
            )
        })
        .collect();
    let mut services: Vec<_> = services
        .into_iter()
        .map(|(label, _, uptime, samples)| {
            let (state, status_uptime) = service_state
                .get(&label)
                .copied()
                .unwrap_or((Health::Operational, None));
            (label, state, uptime.or(status_uptime), samples)
        })
        .collect();
    for (label, (state, uptime)) in service_state {
        if !services.iter().any(|(name, _, _, _)| *name == label) {
            services.push((label, state, uptime, Vec::new()));
        }
    }
    UptimeProjection {
        status_label: string(node.props.get("statusLabel")),
        services,
        health_checks: objects(node.props.get("healthChecks"))
            .map(|check| {
                (
                    string(check.get("label")),
                    string(check.get("state")),
                    string(check.get("detail")),
                )
            })
            .collect(),
    }
}

fn duration(value: &str) -> Duration {
    let value = value.trim();
    for (suffix, unit) in [("ms", 1_u64), ("s", 1_000), ("m", 60_000)] {
        if let Some(number) = value
            .strip_suffix(suffix)
            .and_then(|number| number.trim().parse::<u64>().ok())
        {
            return Duration::from_millis(number.saturating_mul(unit));
        }
    }
    Duration::ZERO
}

fn command_state(command: &CommandProjection) -> CommandState {
    if command.state.eq_ignore_ascii_case("running") {
        return CommandState::Running;
    }
    let code = command
        .status
        .split_whitespace()
        .last()
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or_else(|| i32::from(command.state.eq_ignore_ascii_case("failed")));
    CommandState::Done {
        code,
        took: duration(&command.duration),
    }
}

pub(crate) fn render(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    _: &str,
    _: &CatalogueView,
    _: &mut Window,
    _: &mut App,
    _: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    match kind {
        "tables/HeatmapTable" => {
            let Some(projection) = heatmap(node) else {
                return Some(div().into_any_element());
            };
            let mut headers = vec![String::new()];
            headers.extend(projection.columns);
            let mut table = Table::new(headers);
            for (label, cells) in projection.rows {
                let mut row = vec![div().child(label).into_any_element()];
                row.extend(cells.into_iter().map(|cell| {
                    let mut content = div().flex().flex_col().child(cell.value);
                    if !cell.level.is_empty() {
                        content = content.child(Caption::new(cell.level));
                    }
                    content.into_any_element()
                }));
                table = table.row(row);
            }
            let mut layout = div().flex().flex_col().gap_2();
            if let Some(caption) = node
                .props
                .get("caption")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
            {
                layout = layout.child(Caption::new(caption.to_owned()));
            }
            Some(layout.child(table).into_any_element())
        }
        "terminal/LogViewer" => {
            let projection = log(node);
            let disabled = prop_disabled(node);
            let lines = projection
                .lines
                .into_iter()
                .map(|(at, level, target, message)| LogLine {
                    at: at.into(),
                    level: log_level(&level),
                    target: target.into(),
                    message: message.into(),
                })
                .collect();
            Some(
                LogViewer::new(eid.clone(), Rc::new(lines))
                    .least(log_level(&projection.least))
                    .query(projection.query)
                    .follow(projection.follow)
                    .disabled(disabled)
                    .into_any_element(),
            )
        }
        "terminal/CommandBlock" => {
            let blocks = commands(node);
            let disabled = prop_disabled(node);
            Some(if blocks.is_empty() {
                div().into_any_element()
            } else {
                v_stack()
                    .gap_2()
                    .children(blocks.into_iter().enumerate().map(|(index, block)| {
                        let state = command_state(&block);
                        CommandBlock::new(
                            (eid.clone(), index),
                            block.cwd,
                            block.command,
                            block.output,
                            state,
                        )
                        .disabled(disabled)
                    }))
                    .into_any_element()
            })
        }
        "dashboard/UptimeBar" => {
            let projection = uptime(node);
            Some(if projection.services.is_empty() {
                div().min_h(px(1.)).into_any_element()
            } else {
                let status: Vec<_> = projection
                    .services
                    .iter()
                    .map(|(label, health, uptime, _)| Service {
                        name: label.clone().into(),
                        health: *health,
                        uptime: *uptime,
                    })
                    .collect();
                let mut layout = v_stack().gap_2().child(ServiceStatus::new(status));
                if !projection.status_label.is_empty() {
                    layout = layout.child(Caption::new(projection.status_label));
                }
                for (index, (label, _, _, samples)) in projection.services.into_iter().enumerate() {
                    layout = layout.child(UptimeBar::new(
                        (eid.clone(), index),
                        label,
                        date(1970, 1, 1),
                        samples,
                    ));
                }
                for (label, state, detail) in projection.health_checks {
                    layout = layout.child(Caption::new(format!("{label} · {state} · {detail}")));
                }
                layout.into_any_element()
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn node(props: Value) -> ScreenNode {
        ScreenNode {
            id: "projection".into(),
            node_type: "test".into(),
            props: serde_json::from_value(props).unwrap(),
            bindings: BTreeMap::new(),
            children: Vec::new(),
            event: None,
            events: Vec::new(),
            use_template: None,
            params: BTreeMap::new(),
            param_bindings: BTreeMap::new(),
            slots: BTreeMap::new(),
            when: None,
            repeat: None,
        }
    }

    #[test]
    fn projections_only_use_supplied_values() {
        let heat = heatmap(&node(serde_json::json!({"columns":[{"label":"Mon"}],"heatmapRows":[{"label":"API","cells":[{"value":"88%","level":"warning"}]},{"label":"skip","cells":[]}]}))).unwrap();
        assert_eq!(
            heat.rows[0].1[0],
            HeatmapCell {
                value: "88%".into(),
                level: "warning".into()
            }
        );
        let fallback = heatmap(&node(
            serde_json::json!({"cells":[{"value":"—","level":"unknown"}]}),
        ))
        .unwrap();
        assert_eq!(fallback.rows[0].1[0].value, "—");

        let logs = log(&node(
            serde_json::json!({"entries":[{"time":"10:00","level":"error","target":"api","text":"failed"}],"logLevel":"warning","query":"api","sourceLayout":false}),
        ));
        assert_eq!(
            logs.lines,
            vec![(
                "10:00".into(),
                "error".into(),
                "api".into(),
                "failed".into()
            )]
        );
        assert_eq!(logs.least, "warning");
        assert!(!logs.follow);

        let command = commands(&node(
            serde_json::json!({"commandBlocks":[{"cwd":"/srv","command":"test","output":"ok","state":"done","status":"Exited 0","duration":"3 s","commandBlocks":[{"command":"nested"}]}]}),
        ));
        assert_eq!(command[0].command, "test");
        assert_eq!(command[1].command, "nested");
        assert_eq!(duration(&command[0].duration), Duration::from_secs(3));

        let uptime = uptime(&node(
            serde_json::json!({"statusLabel":"Degraded","services":[{"label":"API","value":"99.50%","samples":[{"state":"ok"},{"state":"warning"}]}],"serviceStatus":[{"label":"API","state":"degraded"}],"healthChecks":[{"label":"DB","state":"passing","detail":"8 ms"}]}),
        ));
        assert_eq!(uptime.services[0].1, Health::Degraded);
        assert_eq!(uptime.services[0].2, Some(0.995));
        assert_eq!(
            uptime.health_checks,
            vec![("DB".into(), "passing".into(), "8 ms".into())]
        );
    }
}
