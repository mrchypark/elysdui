use std::{collections::BTreeMap, fs, path::PathBuf};

use elysdui_gpui::profile::{
    Acceptance, MAX_STRING_BYTES, ProfileEnvelope, ProfileState, ResponseStatus, decode_envelope,
    validate_envelope,
};
use serde_json::{Value, json};

fn fixture_bytes(name: &str) -> Vec<u8> {
    fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("contracts/native/profile-v1/fixtures")
            .join(format!("{name}.json")),
    )
    .expect("read profile fixture")
}

fn fixture(name: &str) -> ProfileEnvelope {
    decode_envelope(&fixture_bytes(name)).expect("decode profile fixture")
}

fn loaded_state() -> ProfileState {
    let ready = fixture("profile-ready");
    let mut state = ProfileState::new();
    state.begin_load(false, ready.request_id.clone()).unwrap();
    assert_eq!(state.receive(ready).unwrap(), Acceptance::Applied);
    state
}

#[test]
fn same_version_conflict_keeps_the_existing_baseline() {
    let mut state = loaded_state();
    let original_region = state.envelope().unwrap().region.clone();
    let original_csrf = state.envelope().unwrap().csrf_token.clone();
    state.edit("displayName", "Local edit");
    let pending = state.begin_save("save-1").unwrap();

    let mut conflict = fixture("profile-ready");
    conflict.request_id = pending.request_id;
    conflict.status = ResponseStatus::Conflict;
    conflict.fields = BTreeMap::from([("displayName".into(), "Stale replacement".into())]);
    conflict.acknowledged_edits = BTreeMap::from([("displayName".into(), 1)]);
    conflict.message = "The profile changed elsewhere.".into();
    conflict.csrf_token = "stale-csrf-token".into();
    conflict.region.children[0].children[0].props.text = Some("Stale region".into());

    assert_eq!(state.receive(conflict).unwrap(), Acceptance::Applied);
    assert_eq!(state.baseline()["displayName"], "Ada");
    assert_eq!(state.drafts()["displayName"], "Local edit");
    assert_eq!(state.envelope().unwrap().region, original_region);
    assert_eq!(state.envelope().unwrap().csrf_token, original_csrf);
}

#[test]
fn fresh_request_ids_cannot_be_reused_for_loads_or_saves() {
    let mut state = ProfileState::new();
    let initial = state.begin_load(false, "load-1").unwrap();
    let mut ready = fixture("profile-ready");
    ready.request_id = initial.request_id.clone();
    assert_eq!(state.receive(ready).unwrap(), Acceptance::Applied);
    assert_eq!(initial.request_id, "load-1");
    assert!(state.begin_load(true, "load-1").is_err());

    let save = state.begin_save("save-1").unwrap();
    state.fail(&save.request_id, "temporary", true);
    assert_eq!(state.retry().unwrap(), save);
    state.fail("save-1", "temporary", false);
    assert!(state.begin_save("save-1").is_err());
}

#[test]
fn rendered_strings_are_utf8_byte_bounded_and_unknown_metadata_stays_unmaterialized() {
    let too_long = "é".repeat(MAX_STRING_BYTES / 2 + 1);
    let mut cases: Vec<(&str, Box<dyn FnMut(&mut ProfileEnvelope)>)> = vec![
        (
            "text",
            Box::new({
                let value = too_long.clone();
                move |env| env.region.children[0].children[0].props.text = Some(value.clone())
            }),
        ),
        (
            "notice text",
            Box::new({
                let value = too_long.clone();
                move |env| env.region.children[0].children[1].props.text = Some(value.clone())
            }),
        ),
        (
            "notice title",
            Box::new({
                let value = too_long.clone();
                move |env| env.region.children[0].children[1].props.title = Some(value.clone())
            }),
        ),
        (
            "input label",
            Box::new({
                let value = too_long.clone();
                move |env| {
                    env.region.children[0].children[2].children[0].props.label = Some(value.clone())
                }
            }),
        ),
        (
            "input placeholder",
            Box::new({
                let value = too_long.clone();
                move |env| {
                    env.region.children[0].children[2].children[0]
                        .props
                        .placeholder = Some(value.clone())
                }
            }),
        ),
        (
            "status message",
            Box::new(move |env| env.message = too_long.clone()),
        ),
    ];
    for (name, case) in &mut cases {
        let mut env = fixture("profile-ready");
        case(&mut env);
        assert!(
            validate_envelope(&env).is_err(),
            "{name} must be bounded by bytes"
        );
    }

    let mut raw: Value = serde_json::from_slice(&fixture_bytes("profile-ready")).unwrap();
    raw["futureMetadata"] = json!({"nested": ["ignored", {"value": true}]});
    raw["region"]["children"][0]["children"][0]["props"]["metadata"] =
        json!({"source": "untrusted"});
    let decoded = decode_envelope(&serde_json::to_vec(&raw).unwrap()).unwrap();
    let serialized = serde_json::to_value(decoded).unwrap();
    assert!(serialized.get("futureMetadata").is_none());
    assert!(
        serialized["region"]["children"][0]["children"][0]["props"]
            .get("metadata")
            .is_none()
    );
}
