//! Deterministic SDUI checks for the iOS example host.
//!
//! This module does not create a GPUI window. The iOS host can call
//! `semantic_checks` and serialize the returned values into its own report.

use std::collections::BTreeMap;

use elysdui_gpui::{
    catalogue::{CatalogueContract, CatalogueProperty, CatalogueRegistry},
    dashboard::{DashboardSpec, PersesDocument, Screen, decode_screen_json},
    profile::{Acceptance, ProfileState, RequestPhase, decode_envelope},
    resolve::resolve_screen_with_registry,
};
use serde_json::{Value, json};

const PROFILE_READY: &[u8] =
    include_bytes!("../../../../contracts/native/profile-v1/fixtures/profile-ready.json");
const PROFILE_INVALID: &[u8] =
    include_bytes!("../../../../contracts/native/profile-v1/fixtures/profile-invalid.json");

fn result(id: &str, passed: bool, detail: impl Into<String>, actual: Value) -> Value {
    json!({
        "id": id,
        "status": if passed { "passed" } else { "failed" },
        "detail": detail.into(),
        "actual": actual,
    })
}

fn scenario_registry() -> CatalogueRegistry {
    let mut registry = CatalogueRegistry::global().clone();
    registry
        .register(CatalogueContract {
            name: "scenario/Card".into(),
            container: Some("stack".into()),
            properties: BTreeMap::from([
                (
                    "title".into(),
                    CatalogueProperty {
                        value_type: Some("string".into()),
                        required: true,
                        ..Default::default()
                    },
                ),
                (
                    "count".into(),
                    CatalogueProperty {
                        value_type: Some("integer".into()),
                        min: Some(0.0),
                        max: Some(10.0),
                        ..Default::default()
                    },
                ),
                (
                    "mode".into(),
                    CatalogueProperty {
                        value_type: Some("string".into()),
                        default_value: Some(json!("safe")),
                        ..Default::default()
                    },
                ),
            ]),
            slots: BTreeMap::from([(
                "footer".into(),
                json!({"required": true, "allowedTypes": ["text"], "maxNodes": 1}),
            )]),
            ..Default::default()
        })
        .expect("scenario contract must register once");
    registry
}

fn screen(value: Value) -> Screen {
    serde_json::from_value(value).expect("scenario screen JSON must be valid")
}

fn semantic_source() -> Screen {
    screen(json!({
        "version": "1",
        "id": "semantic-scenario",
        "templates": {
            "row": {
                "params": {
                    "name": {"type": "string", "required": true},
                    "count": {"type": "integer", "default": 7},
                    "enabled": {"type": "boolean", "required": true}
                },
                "root": {
                    "id": "row-card",
                    "type": "scenario/Card",
                    "bindings": {"title": "/@params/name", "count": "/@params/count"},
                    "children": [
                        {"id": "row-text", "type": "text", "bindings": {"text": "/@params/name"}},
                        {"id": "row-enabled", "type": "notice", "props": {"text": "enabled"}, "when": {"op": "eq", "path": "/@params/enabled", "value": true}}
                    ],
                    "slots": {"footer": [{"id": "row-footer", "type": "text", "props": {"text": "footer"}}]}
                }
            }
        },
        "root": {
            "id": "root",
            "type": "layout/Stack",
            "children": [
                {"id": "target", "type": "region", "props": {"label": "target"}},
                {"id": "rows", "use": "row", "repeat": {"items": "/items", "as": "item", "key": "/id"}, "paramBindings": {"name": "/@vars/item/name", "count": "/@vars/item/count", "enabled": "/@vars/item/enabled"}},
                {"id": "default-row", "use": "row", "params": {"name": "Default", "enabled": false}}
            ]
        }
    }))
}

fn error_check(
    id: &str,
    source: Screen,
    data: Value,
    expected: &str,
    registry: &CatalogueRegistry,
) -> Value {
    let before = serde_json::to_value(&source).expect("serialize source");
    match resolve_screen_with_registry(&source, &data, registry) {
        Ok(_) => result(id, false, "resolution unexpectedly succeeded", json!(null)),
        Err(error) => {
            let source_unchanged = serde_json::to_value(&source).ok() == Some(before);
            result(
                id,
                error.message.contains(expected) && source_unchanged,
                format!("expected error containing '{expected}' and no source mutation"),
                json!({"error": error.message, "sourceUnchanged": source_unchanged}),
            )
        }
    }
}

/// Return pure semantic validation results for the iOS simulator host.
pub fn semantic_checks() -> Vec<Value> {
    let registry = scenario_registry();
    let mut checks = Vec::new();

    let data = json!({"items": [
        {"id": "ada", "name": "Ada", "count": 3, "enabled": true},
        {"id": "grace", "name": "Grace", "count": 9, "enabled": false}
    ]});
    match resolve_screen_with_registry(&semantic_source(), &data, &registry) {
        Ok(resolved) => {
            let cards: Vec<_> = resolved
                .root
                .children
                .iter()
                .filter(|node| node.node_type == "scenario/Card")
                .collect();
            let titles: Vec<_> = cards
                .iter()
                .filter_map(|node| node.props.get("title").and_then(Value::as_str))
                .collect();
            let counts: Vec<_> = cards
                .iter()
                .filter_map(|node| node.props.get("count").and_then(Value::as_i64))
                .collect();
            let modes: Vec<_> = cards
                .iter()
                .filter_map(|node| node.props.get("mode").and_then(Value::as_str))
                .collect();
            let notices = cards
                .iter()
                .map(|node| {
                    node.children
                        .iter()
                        .filter(|child| child.node_type == "notice")
                        .count()
                })
                .sum::<usize>();
            let valid_slots = cards.iter().all(|node| {
                node.slots
                    .get("footer")
                    .is_some_and(|footer| footer.len() == 1)
            });
            checks.push(result(
                "raw_bindings_conditions_repeat_templates_slots_defaults",
                titles == ["Ada", "Grace", "Default"] && counts == [3, 9, 7] && modes == ["safe", "safe", "safe"] && notices == 1 && valid_slots,
                "Resolved bindings, conditions, repeat keys, template parameters, required slots, and defaults.",
                json!({"titles": titles, "counts": counts, "modes": modes, "noticeCount": notices, "validSlots": valid_slots}),
            ));
        }
        Err(error) => checks.push(result(
            "raw_bindings_conditions_repeat_templates_slots_defaults",
            false,
            "positive semantic source did not resolve",
            json!({"error": error.message}),
        )),
    }

    let mut missing_binding = semantic_source();
    missing_binding.root.children[1]
        .param_bindings
        .insert("name".into(), "/@vars/item/missing".into());
    checks.push(error_check(
        "missing_raw_binding_is_atomic",
        missing_binding,
        data.clone(),
        "missing",
        &registry,
    ));

    let duplicate_key = semantic_source();
    let mut duplicate_data = data.clone();
    duplicate_data["items"][1]["id"] = json!("ada");
    checks.push(error_check(
        "duplicate_repeat_key_is_rejected",
        duplicate_key,
        duplicate_data,
        "duplicate repeat key",
        &registry,
    ));

    let conditional_region = screen(json!({
        "version": "1", "id": "conditional-region",
        "root": {"id": "region", "type": "region", "when": {"op": "eq", "path": "/enabled", "value": true}}
    }));
    checks.push(error_check(
        "conditional_region_is_rejected",
        conditional_region,
        json!({"enabled": true}),
        "cannot be conditional or repeated",
        &registry,
    ));

    let slot_type = screen(json!({
        "version": "1", "id": "slot-type",
        "root": {"id": "card", "type": "scenario/Card", "props": {"title": "bad"}, "slots": {"footer": [{"id": "bad-footer", "type": "notice", "props": {"text": "bad"}}]}}
    }));
    checks.push(error_check(
        "invalid_slot_type_is_rejected",
        slot_type,
        json!({}),
        "does not allow type",
        &registry,
    ));

    let fractional_count = screen(json!({
        "version": "1", "id": "fractional-count",
        "root": {"id": "card", "type": "scenario/Card", "props": {"title": "bad", "count": 1.5}, "slots": {"footer": [{"id": "footer", "type": "text", "props": {"text": "ok"}}]}}
    }));
    checks.push(error_check(
        "fractional_integer_is_rejected",
        fractional_count,
        json!({}),
        "Expected exact platform integer",
        &registry,
    ));

    let out_of_range_count = screen(json!({
        "version": "1", "id": "range-count",
        "root": {"id": "card", "type": "scenario/Card", "props": {"title": "bad", "count": 11}, "slots": {"footer": [{"id": "footer", "type": "text", "props": {"text": "ok"}}]}}
    }));
    checks.push(error_check(
        "numeric_bounds_are_rejected",
        out_of_range_count,
        json!({}),
        "outside declared bounds",
        &registry,
    ));

    let dashboard = json!({
        "kind": "Dashboard", "metadata": {"name": "ops", "extension": true},
        "spec": {"display": {"name": "Ops"}, "panels": {"cpu/main~prod": {"kind": "Panel", "spec": {"display": {"name": "CPU"}, "plugin": {"kind": "StatChart", "spec": {}}}}}, "layouts": [{"kind": "Grid", "spec": {"columns": 12, "items": [{"x": 0, "y": 0, "width": 1, "height": 1, "content": {"$ref": "#/spec/panels/cpu~1main~0prod"}}]}}], "duration": "1h", "timezone": "UTC"}
    });
    match PersesDocument::from_perses_json(&dashboard.to_string()) {
        Ok(document) => match document.to_perses_json().and_then(|raw| decode_screen_json(&serde_json::to_vec(&document.dashboard.to_elysdui_screen("ops")).unwrap()).map(|_| raw)) {
            Ok(raw) => checks.push(result("dashboard_extensions_and_escaped_keys", raw.contains("\"extension\": true") && document.dashboard.tiles(false).first().is_some_and(|tile| tile.key.as_ref() == "cpu/main~prod"), "Parsed provider extensions and an escaped panel reference.", json!({"tileKey": document.dashboard.tiles(false).first().map(|tile| tile.key.to_string()), "preservedExtension": raw.contains("\"extension\": true")}))),
            Err(error) => checks.push(result("dashboard_extensions_and_escaped_keys", false, "Dashboard conversion or screen decode failed.", json!({"error": error.message}))),
        },
        Err(error) => checks.push(result("dashboard_extensions_and_escaped_keys", false, "Perses document parse failed.", json!({"error": error.message}))),
    }
    let mut zero_tile = dashboard;
    zero_tile["spec"]["layouts"][0]["spec"]["items"][0]["height"] = json!(0);
    checks.push(
        match DashboardSpec::from_perses_json(&zero_tile.to_string()) {
            Err(error) => result(
                "dashboard_zero_tile_is_rejected",
                error.message.contains("non-zero"),
                "Dashboard tiles must have non-zero dimensions.",
                json!({"error": error.message}),
            ),
            Ok(_) => result(
                "dashboard_zero_tile_is_rejected",
                false,
                "zero-sized dashboard tile unexpectedly parsed",
                json!(null),
            ),
        },
    );

    let ready = decode_envelope(PROFILE_READY).expect("profile ready fixture must decode");
    let mut state = ProfileState::new();
    state
        .begin_load(false, ready.request_id.clone())
        .expect("begin profile load");
    let mut invalid_load = ready.clone();
    invalid_load.protocol_version = "2".into();
    let rejected = state.receive(invalid_load).is_err();
    let load_atomic =
        rejected && state.envelope().is_none() && state.phase() == RequestPhase::Sending;
    let loaded = state.receive(ready).expect("ready response must apply") == Acceptance::Applied;
    state.edit("displayName", "Grace");
    let pending = state
        .begin_save("scenario-save")
        .expect("begin profile save");
    let mut invalid_save =
        decode_envelope(PROFILE_INVALID).expect("profile invalid fixture must decode");
    invalid_save.request_id = pending.request_id;
    invalid_save.session_id = state.envelope().unwrap().session_id.clone();
    invalid_save.screen_id = state.envelope().unwrap().screen_id.clone();
    invalid_save.screen_revision = state.envelope().unwrap().screen_revision.clone();
    invalid_save.data_version = state.envelope().unwrap().data_version;
    invalid_save.fields = state.drafts().clone();
    invalid_save.acknowledged_edits = state.edit_revisions().clone();
    let save_applied = state
        .receive(invalid_save)
        .expect("invalid save response must apply")
        == Acceptance::Applied;
    checks.push(result("profile_state_atomicity_and_invalid_save", load_atomic && loaded && save_applied && state.drafts().get("displayName").is_some_and(|value| value == "Grace") && state.field_errors().contains_key("displayName") && state.phase() == RequestPhase::Idle, "Rejected loads leave profile state pending. Invalid saves retain the draft and expose field errors.", json!({"loadAtomic": load_atomic, "draft": state.drafts().get("displayName"), "fieldErrors": state.field_errors(), "phase": format!("{:?}", state.phase())})));

    checks
}
