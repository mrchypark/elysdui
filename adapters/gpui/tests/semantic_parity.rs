use std::collections::BTreeMap;

use elysdui_gpui::{
    catalogue::{CatalogueContract, CatalogueProperty, CatalogueRegistry},
    dashboard::decode_screen_json,
    resolve::resolve_screen_with_registry,
};
use serde_json::{Value, json};

fn fixture() -> Value {
    serde_json::from_slice(include_bytes!("testdata/semantic_parity.json"))
        .expect("valid generated semantic parity fixture")
}

fn registry() -> CatalogueRegistry {
    let mut registry = CatalogueRegistry::global().clone();
    registry
        .register(CatalogueContract {
            name: "fixture-card".into(),
            container: Some("stack".into()),
            properties: BTreeMap::from([(
                "title".into(),
                CatalogueProperty {
                    value_type: Some("string".into()),
                    required: true,
                    ..Default::default()
                },
            )]),
            slots: BTreeMap::from([(
                "footer".into(),
                json!({"required": true, "allowedTypes": ["text"], "maxNodes": 1}),
            )]),
            ..Default::default()
        })
        .expect("register trusted parity slot contract");
    registry
}

fn remove_control_ids(value: &mut Value) {
    match value {
        Value::Object(object) => {
            object.remove("controlID");
            for value in object.values_mut() {
                remove_control_ids(value);
            }
        }
        Value::Array(values) => {
            for value in values {
                remove_control_ids(value);
            }
        }
        _ => {}
    }
}

fn remove_empty_transport_maps(value: &mut Value) {
    let Value::Object(object) = value else {
        return;
    };
    for key in ["bindings", "params", "paramBindings"] {
        if object
            .get(key)
            .is_some_and(|value| matches!(value, Value::Object(values) if values.is_empty()))
        {
            object.remove(key);
        }
    }
    for value in object.values_mut() {
        match value {
            Value::Object(_) => remove_empty_transport_maps(value),
            Value::Array(values) => {
                for value in values {
                    remove_empty_transport_maps(value);
                }
            }
            _ => {}
        }
    }
}

#[test]
fn raw_resolution_matches_the_generated_go_semantics() {
    let fixture = fixture();
    let source = serde_json::to_vec(&fixture["source"]).expect("encode fixture source");
    let screen = decode_screen_json(&source).expect("decode fixture source");
    let resolved = resolve_screen_with_registry(&screen, &fixture["data"], &registry())
        .expect("resolve generated semantic fixture");

    let mut expected = fixture["resolved"].clone();
    remove_control_ids(&mut expected);
    let mut actual = serde_json::to_value(resolved.root).expect("serialize resolved screen root");
    remove_empty_transport_maps(&mut actual);
    assert_eq!(actual, expected[0]);
}
