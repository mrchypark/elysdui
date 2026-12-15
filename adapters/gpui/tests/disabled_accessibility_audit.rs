use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::PathBuf,
};

use ely_gpui_component::init_for_tests;
use elysdui_gpui::{
    catalogue::{CatalogueRegistry, CatalogueView},
    dashboard::{Screen, ScreenNode},
};
use flate2::read::GzDecoder;
use gpui::{AppContext, TestAppContext, px, size};
use serde::Deserialize;
use serde_json::{Map, Value, json};

#[derive(Deserialize)]
struct CatalogueFixture {
    name: String,
    props: BTreeMap<String, Value>,
}

fn load_catalogue_fixtures() -> Vec<CatalogueFixture> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("gohtmx")
        .join("testdata")
        .join("catalogue_fixtures.json.gz");
    let compressed = fs::read(path).expect("read catalogue fixtures");
    let mut decoder = GzDecoder::new(&compressed[..]);
    let mut raw = Vec::new();
    decoder
        .read_to_end(&mut raw)
        .expect("decompress catalogue fixtures");
    serde_json::from_slice(&raw).expect("parse catalogue fixtures")
}

fn screen(name: &str, index: usize, props: BTreeMap<String, Value>) -> Screen {
    Screen {
        version: "1".into(),
        id: format!("disabled-a11y-{index}"),
        loader: None,
        templates: BTreeMap::new(),
        root: ScreenNode {
            id: format!("fixture-{index}"),
            node_type: name.into(),
            props,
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
        },
    }
}

fn node_context(node_id: &str, node: &Value) -> Value {
    let aria = node.get("aria").and_then(Value::as_object);
    json!({
        "nodeId": node_id,
        "nodeRole": aria.and_then(|aria| aria.get("role")).cloned(),
        "label": aria.and_then(|aria| aria.get("label")).cloned(),
        "actions": aria.and_then(|aria| aria.get("on_action")).cloned().unwrap_or_else(|| json!([])),
        "disabled": aria.and_then(|aria| aria.get("disabled")).cloned(),
    })
}

fn actionable(actions: &[Value]) -> bool {
    actions.iter().filter_map(Value::as_str).any(|action| action != "Focus")
}

fn collect_candidates(
    nodes: &Map<String, Value>,
    node_id: &str,
    ancestors: &[Value],
    candidates: &mut Vec<Value>,
) {
    let Some(node) = nodes.get(node_id) else {
        return;
    };
    let context = node_context(node_id, node);
    assert!(context["disabled"].is_boolean(), "debug tree must serialize actual disabled semantics for {node_id}");
    let actions = context["actions"].as_array().cloned().unwrap_or_default();
    let disabled = context["disabled"].as_bool();
    if actionable(&actions) && disabled != Some(true) {
        candidates.push(json!({
            "nodeId": node_id,
            "nodeRole": context["nodeRole"].clone(),
            "label": context["label"].clone(),
            "actions": actions,
            "disabled": context["disabled"].clone(),
            "ancestorContext": ancestors,
        }));
    }

    let mut next_ancestors = ancestors.to_vec();
    next_ancestors.push(context);
    for child in node
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        collect_candidates(nodes, child, &next_ancestors, candidates);
    }
}

#[cfg(feature = "diagnostics")]
fn candidates(tree: &Value) -> Vec<Value> {
    let nodes = tree
        .get("nodes")
        .and_then(Value::as_object)
        .expect("debug accessibility JSON has a nodes object");
    let mut candidates = Vec::new();
    if let Some(root) = tree.get("root").and_then(Value::as_str) {
        collect_candidates(nodes, root, &[], &mut candidates);
    }
    candidates
}

#[cfg(feature = "diagnostics")]
fn candidate_identity(candidate: &Value) -> Value {
    let context = |context: &Value| {
        json!({
            "nodeRole": context["nodeRole"].clone(),
            "label": context["label"].clone(),
            "actions": context["actions"].clone(),
            "disabled": context["disabled"].clone(),
        })
    };
    json!({
        "nodeRole": candidate["nodeRole"].clone(),
        "label": candidate["label"].clone(),
        "actions": candidate["actions"].clone(),
        "disabled": candidate["disabled"].clone(),
        "ancestorContext": candidate["ancestorContext"]
            .as_array()
            .into_iter()
            .flatten()
            .map(context)
            .collect::<Vec<_>>(),
    })
}

#[cfg(feature = "diagnostics")]
fn normalized_aria_tree(tree: &Value) -> Value {
    fn node(nodes: &Map<String, Value>, node_id: &str) -> Value {
        let current_node = nodes.get(node_id).expect("accessibility child exists");
        let mut aria = current_node
            .get("aria")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if let Some(actions) = aria.get_mut("on_action").and_then(Value::as_array_mut) {
            actions.retain(|action| action != "Focus");
            if actions.is_empty() {
                aria.remove("on_action");
            }
        }
        let children = current_node
            .get("children")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|child| node(nodes, child))
            .collect::<Vec<_>>();
        json!({"aria": aria, "children": children})
    }

    let nodes = tree
        .get("nodes")
        .and_then(Value::as_object)
        .expect("debug accessibility JSON has a nodes object");
    tree.get("root")
        .and_then(Value::as_str)
        .map(|root| node(nodes, root))
        .unwrap_or(Value::Null)
}

#[cfg(feature = "diagnostics")]
fn snapshot(view: &gpui::Entity<CatalogueView>, vcx: &mut gpui::VisualTestContext) -> Value {
    vcx.read_entity(view, |view, _| {
        json!({"events": view.events(), "values": view.values()})
    })
}

#[cfg(feature = "diagnostics")]
fn tree(vcx: &mut gpui::VisualTestContext) -> Option<Value> {
    vcx.update(|window, _| window.debug_a11y_tree_json())
        .map(|tree| serde_json::from_str(&tree).expect("valid accessibility tree JSON"))
}

#[cfg(feature = "diagnostics")]
#[derive(Default)]
struct ReplayCounts {
    executed: usize,
    clicks: usize,
    non_click_actions: usize,
    leaks: usize,
    aria_reviews: usize,
    replay_mismatches: usize,
    unsupported: BTreeMap<String, usize>,
}

#[cfg(feature = "diagnostics")]
fn supported_action(name: &str) -> Option<gpui::AccessibleAction> {
    match name {
        "Click" => Some(gpui::AccessibleAction::Click),
        "Focus" => Some(gpui::AccessibleAction::Focus),
        "Increment" => Some(gpui::AccessibleAction::Increment),
        "Decrement" => Some(gpui::AccessibleAction::Decrement),
        _ => None,
    }
}

#[cfg(feature = "diagnostics")]
fn replay_actions(
    view: &gpui::Entity<CatalogueView>,
    vcx: &mut gpui::VisualTestContext,
    fixture_name: &str,
    fixture_index: usize,
    actual_props: &BTreeMap<String, Value>,
    initial_candidates: &[Value],
    all_actions: bool,
) -> (Vec<Value>, ReplayCounts) {
    let mut edges = Vec::new();
    let mut counts = ReplayCounts::default();

    for (candidate_ordinal, candidate) in initial_candidates.iter().enumerate() {
        for action in candidate["actions"].as_array().into_iter().flatten() {
            let Some(action_name) = action.as_str() else {
                continue;
            };
            if !all_actions && action_name != "Click" {
                continue;
            }
            let Some(accessible_action) = supported_action(action_name) else {
                if all_actions {
                    *counts.unsupported.entry(action_name.to_owned()).or_default() += 1;
                    edges.push(json!({
                        "candidateOrdinal": candidate_ordinal,
                        "candidate": candidate,
                        "action": action_name,
                        "result": "unverified_unsupported_or_data_requiring_action",
                        "reason": "audit replays only Click, Focus, Increment, and Decrement without action data",
                        "requiresManualClassification": true,
                    }));
                }
                continue;
            };
            counts.executed += 1;
            if action_name == "Click" {
                counts.clicks += 1;
            } else {
                counts.non_click_actions += 1;
            }

            let load_error = vcx.update(|window, cx| {
                view.update(cx, |view, cx| {
                    view.load_screen(
                        screen(fixture_name, fixture_index, actual_props.clone()),
                        window,
                        cx,
                    )
                    .err()
                    .map(|error| error.to_string())
                })
            });
            if let Some(error) = load_error {
                counts.replay_mismatches += 1;
                edges.push(json!({
                    "candidateOrdinal": candidate_ordinal,
                    "candidate": candidate,
                    "action": action_name,
                    "result": "unverified_replay_mismatch",
                    "reason": "isolated fixture reload failed",
                    "error": error,
                    "requiresManualClassification": true,
                }));
                continue;
            }
            vcx.run_until_parked();

            let Some(before_tree) = tree(vcx) else {
                counts.replay_mismatches += 1;
                edges.push(json!({
                    "candidateOrdinal": candidate_ordinal,
                    "candidate": candidate,
                    "action": action_name,
                    "result": "unverified_replay_mismatch",
                    "reason": "isolated fixture reload produced no accessibility tree",
                    "requiresManualClassification": true,
                }));
                continue;
            };
            let fresh_candidates = candidates(&before_tree);
            let Some(fresh) = fresh_candidates.get(candidate_ordinal) else {
                counts.replay_mismatches += 1;
                edges.push(json!({
                    "candidateOrdinal": candidate_ordinal,
                    "candidate": candidate,
                    "action": action_name,
                    "result": "unverified_replay_mismatch",
                    "reason": "candidate is absent after isolated reload",
                    "requiresManualClassification": true,
                }));
                continue;
            };
            if candidate_identity(fresh) != candidate_identity(candidate) {
                counts.replay_mismatches += 1;
                edges.push(json!({
                    "candidateOrdinal": candidate_ordinal,
                    "candidate": candidate,
                    "freshCandidate": fresh,
                    "action": action_name,
                    "result": "unverified_replay_mismatch",
                    "reason": "stable candidate traversal changed after isolated reload",
                    "requiresManualClassification": true,
                }));
                continue;
            }

            let node_id = fresh["nodeId"].as_str().expect("candidate node ID");
            let accesskit_id = before_tree["nodes"][node_id]["accesskit_id"]
                .as_str()
                .expect("candidate accesskit node ID")
                .parse::<u64>()
                .expect("numeric candidate accesskit node ID");
            let before_state = snapshot(view, vcx);
            let before_aria = normalized_aria_tree(&before_tree);
            vcx.update(|window, cx| {
                window.simulate_a11y_action(
                    gpui::accesskit::ActionRequest {
                        action: accessible_action,
                        target_tree: gpui::accesskit::TreeId::ROOT,
                        target_node: gpui::accesskit::NodeId(accesskit_id),
                        data: None,
                    },
                    cx,
                );
            });
            vcx.run_until_parked();

            let after_state = snapshot(view, vcx);
            let after_tree = tree(vcx);
            let (result, after_aria) = match after_tree {
                None => {
                    counts.replay_mismatches += 1;
                    ("unverified_replay_mismatch", Value::Null)
                }
                Some(after_tree) => {
                    let after_aria = normalized_aria_tree(&after_tree);
                    if before_state != after_state {
                        counts.leaks += 1;
                        ("event_or_value_leak", after_aria)
                    } else if action_name == "Focus" || before_aria != after_aria {
                        counts.aria_reviews += 1;
                        ("aria_change_review", after_aria)
                    } else {
                        ("no_event_or_value_leak", after_aria)
                    }
                }
            };
            let mut edge = json!({
                "candidateOrdinal": candidate_ordinal,
                "candidate": candidate,
                "action": action_name,
                "result": result,
                "before": before_state,
                "after": after_state,
                "requiresManualClassification": true,
            });
            if result == "unverified_replay_mismatch" || before_aria != after_aria {
                edge["normalizedAriaBefore"] = before_aria;
                edge["normalizedAriaAfter"] = after_aria;
            }
            edges.push(edge);
        }
    }
    (edges, counts)
}

#[cfg(feature = "diagnostics")]
fn non_click_actionable_count(candidates: &[Value]) -> usize {
    candidates
        .iter()
        .filter(|candidate| {
            let actions = candidate["actions"].as_array().map(Vec::as_slice).unwrap_or_default();
            actions.iter().any(|action| action != "Focus")
                && !actions.iter().any(|action| action == "Click")
        })
        .count()
}

#[cfg(feature = "diagnostics")]
#[gpui::test]
#[ignore = "candidate audit; run with --features diagnostics and SDUI_DISABLED_A11Y_REPORT=/path/report.json"]
fn disabled_catalogue_accessibility_audit(cx: &mut TestAppContext) {
    cx.update(init_for_tests);
    let report_path = std::env::var("SDUI_DISABLED_A11Y_REPORT")
        .expect("set SDUI_DISABLED_A11Y_REPORT to the JSON report path");
    let execute_clicks = std::env::var("SDUI_DISABLED_EXECUTE_CLICKS")
        .is_ok_and(|value| value == "1");
    let execute_actions = std::env::var("SDUI_DISABLED_EXECUTE_ACTIONS")
        .is_ok_and(|value| value == "1");
    let execute_replays = execute_clicks || execute_actions;
    let registry = CatalogueRegistry::global();
    let fixtures = load_catalogue_fixtures();
    assert_eq!(fixtures.len(), 2181, "audit uses the current fixture gzip");
    let (view, vcx) = cx.add_window_view(|_, _| CatalogueView::new());
    vcx.simulate_resize(size(px(390.), px(844.)));

    let mut applicable_indices = BTreeSet::new();
    let mut fixture_reports = Vec::new();
    let mut render_errors = Vec::new();
    let mut replay_counts = ReplayCounts::default();
    let mut non_click_actionable_candidates = 0usize;

    for (index, fixture) in fixtures.into_iter().enumerate() {
        let contract = registry
            .get(&fixture.name)
            .unwrap_or_else(|| panic!("fixture {index} ({}) has no catalogue contract", fixture.name));
        if contract
            .properties
            .get("disabled")
            .and_then(|property| property.value_type.as_deref())
            != Some("boolean")
        {
            continue;
        }
        applicable_indices.insert(index);

        let mut actual_props = fixture.props;
        actual_props.insert("disabled".into(), Value::Bool(true));
        let fixture_name = fixture.name;
        let load_error = vcx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.load_screen(screen(&fixture_name, index, actual_props.clone()), window, cx)
                    .err()
                    .map(|error| error.to_string())
            })
        });
        if let Some(error) = load_error {
            let entry = json!({
                "fixtureIndex": index,
                "fixtureName": fixture_name,
                "actualProps": actual_props,
                "classification": "render_error",
                "error": error,
            });
            render_errors.push(entry.clone());
            fixture_reports.push(entry);
            continue;
        }

        vcx.run_until_parked();
        let tree = vcx.update(|window, _| window.debug_a11y_tree_json());
        let Some(tree) = tree else {
            fixture_reports.push(json!({
                "fixtureIndex": index,
                "fixtureName": fixture_name,
                "actualProps": actual_props,
                "classification": "hidden",
                "reason": "debug_a11y_tree_json returned no tree",
            }));
            continue;
        };
        let tree: Value = serde_json::from_str(&tree).unwrap_or_else(|error| {
            panic!("fixture {index} ({fixture_name}) returned invalid accessibility JSON: {error}")
        });
        let nodes = tree
            .get("nodes")
            .and_then(Value::as_object)
            .expect("debug accessibility JSON has a nodes object");
        let candidates = candidates(&tree);
        let classification = if tree.get("root").and_then(Value::as_str).is_none() || nodes.is_empty() {
            "hidden"
        } else if candidates.is_empty() {
            "not_applicable"
        } else {
            "candidate"
        };
        let mut fixture_report = json!({
            "fixtureIndex": index,
            "fixtureName": fixture_name.clone(),
            "actualProps": actual_props.clone(),
            "classification": classification,
            "candidateControls": candidates,
        });
        if execute_replays {
            let candidate_controls = fixture_report["candidateControls"]
                .as_array()
                .expect("candidate controls")
                .clone();
            let non_click_candidates = non_click_actionable_count(&candidate_controls);
            non_click_actionable_candidates += non_click_candidates;
            let (edges, counts) = replay_actions(
                &view,
                vcx,
                &fixture_name,
                index,
                &actual_props,
                &candidate_controls,
                execute_actions,
            );
            replay_counts.executed += counts.executed;
            replay_counts.clicks += counts.clicks;
            replay_counts.non_click_actions += counts.non_click_actions;
            replay_counts.leaks += counts.leaks;
            replay_counts.aria_reviews += counts.aria_reviews;
            replay_counts.replay_mismatches += counts.replay_mismatches;
            for (action, count) in counts.unsupported {
                *replay_counts.unsupported.entry(action).or_default() += count;
            }
            fixture_report["clickReplay"] = json!(edges);
            fixture_report["nonClickActionableCandidatesUnverified"] =
                json!(if execute_actions { 0 } else { non_click_candidates });
            if execute_actions {
                fixture_report["actionReplay"] = json!({
                    "mode": "Click,Focus,Increment,Decrement",
                    "nonClickActionableCandidates": non_click_candidates,
                });
            }
        }
        fixture_reports.push(fixture_report);
    }

    let mut report = json!({
        "audit": "candidate-only disabled accessibility audit; ancestor context is evidence, not inherited disabled semantics",
        "applicableFixtureCount": applicable_indices.len(),
        "fixtures": fixture_reports,
        "renderErrors": render_errors,
    });
    if execute_replays {
        report["clickReplaySummary"] = json!({
            "executedClickCandidates": replay_counts.clicks,
            "nonClickActionableCandidatesUnverified": if execute_actions { 0 } else { non_click_actionable_candidates },
            "eventOrValueLeaks": replay_counts.leaks,
            "ariaChangeReviews": replay_counts.aria_reviews,
            "unverifiedReplayMismatches": replay_counts.replay_mismatches,
        });
        if execute_actions {
            report["actionReplaySummary"] = json!({
                "mode": "Click,Focus,Increment,Decrement",
                "executedSupportedActions": replay_counts.executed,
                "executedNonClickActions": replay_counts.non_click_actions,
                "unsupportedOrDataRequiringActionsUnverified": replay_counts.unsupported.clone(),
            });
        }
    }
    fs::write(&report_path, serde_json::to_vec_pretty(&report).expect("serialize audit report"))
        .expect("write SDUI_DISABLED_A11Y_REPORT");

    let reported_indices: BTreeSet<usize> = report["fixtures"]
        .as_array()
        .expect("audit report fixtures array")
        .iter()
        .filter_map(|fixture| fixture["fixtureIndex"].as_u64())
        .map(|index| index as usize)
        .collect();
    assert_eq!(reported_indices, applicable_indices, "report covers every applicable fixture");
    let fixture_render_errors: Vec<&Value> = report["fixtures"]
        .as_array()
        .expect("audit report fixtures array")
        .iter()
        .filter(|fixture| fixture["classification"] == "render_error")
        .collect();
    let reported_render_errors = report["renderErrors"]
        .as_array()
        .expect("audit report renderErrors array");
    assert_eq!(fixture_render_errors.len(), render_errors.len());
    assert_eq!(reported_render_errors.len(), fixture_render_errors.len());
    assert!(
        reported_render_errors
            .iter()
            .zip(fixture_render_errors)
            .all(|(reported, fixture)| reported == fixture),
        "report retains every render error"
    );
    if execute_replays {
        assert_eq!(
            replay_counts.leaks,
            0,
            "disabled action replay leaked events or values; report was written to {report_path}"
        );
    }
}
