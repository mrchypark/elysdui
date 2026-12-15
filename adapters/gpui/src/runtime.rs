//! Host action messages and successful-control collection for the GPUI runtime.
use std::collections::BTreeMap;

use jiff::civil::{Date, ISOWeekDate, Weekday};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use url::Url;

use crate::{catalogue::{canonical_component_type, CatalogueError, CatalogueRegistry}, dashboard::ScreenNode, profile::MAX_STRING_BYTES};

pub const MAX_QUEUED_EVENTS: usize = 256;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EventBinding {
    pub on: String,
    pub action: String,
    pub target: String,
    #[serde(default)]
    pub source_action: String,
    #[serde(default)]
    pub payload: BTreeMap<String, PayloadBinding>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PayloadBinding {
    pub path: String,
    #[serde(rename = "type")]
    pub value_type: String,
}

/// The host supplies transport, authentication, CSRF and business authorization.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionRequest {
    pub request_id: u64,
    pub generation: u64,
    pub screen_id: String,
    pub node_id: String,
    pub event: String,
    pub action: String,
    pub target: String,
    pub payload: BTreeMap<String, Value>,
    pub fields: BTreeMap<String, Vec<Value>>,
}

pub fn bindings(node: &ScreenNode) -> Result<Vec<EventBinding>, CatalogueError> {
    if node.event.is_some() && !node.events.is_empty() || node.events.len() > 16 {
        return Err(CatalogueError::new("Use one event or at most 16 events."));
    }
    node.event
        .iter()
        .chain(node.events.iter())
        .map(|raw| {
            serde_json::from_value(raw.clone())
                .map_err(|e| CatalogueError::new(format!("Invalid event on {}: {e}", node.id)))
        })
        .collect()
}

pub fn find_node<'a>(root: &'a ScreenNode, id: &str) -> Option<&'a ScreenNode> {
    if root.id == id {
        return Some(root);
    }
    root.children
        .iter()
        .chain(root.slots.values().flatten())
        .find_map(|child| find_node(child, id))
}

pub fn replace_node(root: &mut ScreenNode, id: &str, replacement: &ScreenNode) -> bool {
    if root.id == id {
        *root = replacement.clone();
        return true;
    }
    root.children
        .iter_mut()
        .chain(root.slots.values_mut().flatten())
        .any(|child| replace_node(child, id, replacement))
}

pub fn is_region(node: &ScreenNode) -> bool {
    node.node_type == "region" || node.node_type == "basic/region"
}

pub fn enclosing_form<'a>(root: &'a ScreenNode, id: &str) -> Option<&'a ScreenNode> {
    fn visit<'a>(
        node: &'a ScreenNode,
        id: &str,
        form: Option<&'a ScreenNode>,
    ) -> Option<&'a ScreenNode> {
        let form = if node.node_type == "form" || node.node_type == "basic/form" {
            Some(node)
        } else {
            form
        };
        if node.id == id {
            return form;
        }
        node.children
            .iter()
            .chain(node.slots.values().flatten())
            .find_map(|child| visit(child, id, form))
    }
    visit(root, id, None)
}

/// Repeated field names keep independent controls and repeated submitted values.
pub fn successful_controls(
    root: &ScreenNode,
    values: &BTreeMap<String, Value>,
) -> BTreeMap<String, Vec<Value>> {
    fn visit(
        node: &ScreenNode,
        values: &BTreeMap<String, Value>,
        fields: &mut BTreeMap<String, Vec<Value>>,
    ) {
        if node.props.get("disabled").and_then(Value::as_bool) == Some(true) {
            return;
        }
        let kind = node.node_type.as_str();
        if kind.starts_with("generative/")
            && canonical_component_type(kind, CatalogueRegistry::global().get(kind))
                == "generative/ImageGenerationPanel"
        {
            let push = |fields: &mut BTreeMap<String, Vec<Value>>, name: &str, value: Value| {
                if !name.starts_with('_') {
                    fields.entry(name.to_owned()).or_default().push(value);
                }
            };
            let current = |suffix: &str, prop: &str| {
                values
                    .get(&format!("{}:{suffix}", node.id))
                    .or_else(|| node.props.get(prop))
                    .cloned()
                    .unwrap_or_else(|| json!(""))
            };
            let prompt_name = node.props.get("name").and_then(Value::as_str).unwrap_or("prompt");
            push(fields, prompt_name, values.get(&node.id).or_else(|| node.props.get("value")).cloned().unwrap_or_else(|| json!("")));
            let negative = values.get(&format!("{}:negativePrompt", node.id)).and_then(Value::as_array)
                .map(|tags| Value::String(tags.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(",")))
                .unwrap_or_else(|| node.props.get("negativePrompt").cloned().unwrap_or_else(|| json!("")));
            push(fields, "negativePrompt", negative);
            push(fields, "seed", current("seed", "seed"));
            let style = values
                .get(&format!("{}:style", node.id))
                .filter(|value| !value.as_str().is_some_and(str::is_empty))
                .cloned()
                .or_else(|| {
                    node.props
                        .get("style")
                        .filter(|value| !value.as_str().is_some_and(str::is_empty))
                        .cloned()
                })
                .or_else(|| node.props.get("options").and_then(Value::as_array).and_then(|options| options.iter().find(|option| option.get("selected").and_then(Value::as_bool) == Some(true)).and_then(|option| option.get("value")).cloned()))
                .unwrap_or_else(|| json!(""));
            push(fields, "style", style);
            push(fields, "aspectRatio", current("aspectRatio", "aspectRatio"));
            for child in node.children.iter().chain(node.slots.values().flatten()) {
                visit(child, values, fields);
            }
            return;
        }
        let input_type = node
            .props
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("text");
        let choice = input_type == "checkbox"
            || input_type == "radio"
            || matches!(
                kind,
                "checkbox"
                    | "switch"
                    | "basic/checkbox"
                    | "basic/switch"
                    | "forms/Checkbox"
                    | "forms/CheckboxCard"
                    | "forms/Switch"
            );
        let multi_select = matches!(kind, "basic/multi-select" | "forms/MultiSelect");
        let single_select = matches!(
            kind,
            "select" | "basic/select" | "forms/Select" | "forms/TimezoneSelect"
        );
        let button = kind == "button" || kind.contains("Button") || kind == "basic/button";
        let document_kind = if kind.starts_with("documents/") {
            crate::catalogue::canonical_component_type(kind, crate::catalogue::CatalogueRegistry::global().get(kind))
        } else {
            String::new()
        };
        if matches!(document_kind.as_str(), "documents/RichTextEditor" | "documents/MarkdownEditor") {
            let rich = document_kind == "documents/RichTextEditor";
            let name = node.props.get("name").and_then(Value::as_str)
                .unwrap_or(if rich { "content" } else { "markdown" });
            if !name.starts_with('_') {
                let value = values.get(&format!("{}:{name}", node.id))
                    .or_else(|| values.get(&node.id).filter(|value| value.is_string()))
                    .or_else(|| node.props.get(if rich { "content" } else { "value" }))
                    .cloned().unwrap_or_else(|| json!(""));
                fields.entry(name.to_owned()).or_default().push(value);
            }
        } else if !button
            && let Some(name) = node
                .props
                .get("name")
                .and_then(Value::as_str)
                .filter(|s| !s.starts_with('_'))
        {
            if kind == "forms/DateRangePicker" {
                let value = |key: &str, prop: &str| {
                    values
                        .get(key)
                        .or_else(|| node.props.get(prop))
                        .filter(|value| !value.is_null())
                        .cloned()
                        .unwrap_or_else(|| json!(""))
                };
                fields
                    .entry(name.to_owned())
                    .or_default()
                    .push(value(&node.id, "value"));
                fields
                    .entry(format!("{name}_end"))
                    .or_default()
                    .push(value(&format!("{}:end", node.id), "end"));
            } else {
                let current = values.get(&node.id).or_else(|| node.props.get("value"));
                let checked = current
                    .and_then(Value::as_bool)
                    .or_else(|| node.props.get("checked").and_then(Value::as_bool))
                    .unwrap_or(false);
                if !choice || checked {
                    if multi_select {
                        let selected: Vec<Value> = current
                            .and_then(|value| match value {
                                Value::Array(values) => Some(values.iter()),
                                Value::String(_) => Some(std::slice::from_ref(value).iter()),
                                _ => None,
                            })
                            .into_iter()
                            .flatten()
                            .filter(|value| {
                                let Some(value) = value.as_str() else {
                                    return false;
                                };
                                node.props
                                    .get("options")
                                    .and_then(Value::as_array)
                                    .into_iter()
                                    .flatten()
                                    .any(|option| {
                                        option
                                            .get("value")
                                            .or_else(|| option.get("id"))
                                            .or_else(|| option.get("name"))
                                            .or_else(|| option.get("label"))
                                            .and_then(Value::as_str)
                                            == Some(value)
                                            && option.get("disabled").and_then(Value::as_bool)
                                                != Some(true)
                                    })
                            })
                            .cloned()
                            .collect();
                        if !selected.is_empty() {
                            fields.entry(name.to_owned()).or_default().extend(selected);
                        }
                    } else if single_select {
                        let selected = current.and_then(Value::as_str).filter(|value| {
                            node.props
                                .get("options")
                                .and_then(Value::as_array)
                                .into_iter()
                                .flatten()
                                .any(|option| {
                                    (option.as_str() == Some(value)
                                        || option
                                            .get("value")
                                            .or_else(|| option.get("id"))
                                            .or_else(|| option.get("name"))
                                            .or_else(|| option.get("label"))
                                            .and_then(Value::as_str)
                                            == Some(value))
                                        && option.get("disabled").and_then(Value::as_bool)
                                            != Some(true)
                                })
                        });
                        if let Some(selected) = selected {
                            fields
                                .entry(name.to_owned())
                                .or_default()
                                .push(json!(selected));
                        }
                    } else {
                        let value = if choice {
                            node.props
                                .get("value")
                                .cloned()
                                .unwrap_or_else(|| json!("on"))
                        } else {
                            current.cloned().unwrap_or_else(|| json!(""))
                        };
                        let entries = fields.entry(name.to_owned()).or_default();
                        if let Value::Array(items) = value {
                            entries.extend(items);
                        } else {
                            entries.push(value);
                        }
                    }
                }
                if matches!(input_type, "text" | "search")
                    && let Some(dirname) = node
                        .props
                        .get("dirname")
                        .and_then(Value::as_str)
                        .filter(|name| !name.is_empty() && !name.starts_with('_'))
                {
                    let direction = node
                        .props
                        .get("dir")
                        .and_then(Value::as_str)
                        .filter(|direction| matches!(*direction, "ltr" | "rtl" | "auto"))
                        .unwrap_or("ltr");
                    fields
                        .entry(dirname.to_owned())
                        .or_default()
                        .push(json!(direction));
                }
                if kind == "forms/QuarterPicker"
                    && (node
                        .props
                        .get("year")
                        .and_then(Value::as_str)
                        .is_some_and(|year| !year.is_empty())
                        || node
                            .props
                            .get("yearLabel")
                            .and_then(Value::as_str)
                            .is_some_and(|label| !label.is_empty()))
                {
                    let year = values
                        .get(&format!("{}:year", node.id))
                        .or_else(|| node.props.get("year"))
                        .cloned()
                        .unwrap_or_else(|| json!(""));
                    fields.entry(format!("{name}_year")).or_default().push(year);
                }
            }
        }
        if let Some(definitions) = node.props.get("fields").and_then(Value::as_array) {
            for (index, field) in definitions.iter().enumerate() {
                if field.get("disabled").and_then(Value::as_bool) == Some(true) {
                    continue;
                }
                let Some(name) = field
                    .get("name")
                    .and_then(Value::as_str)
                    .filter(|n| !n.starts_with('_'))
                else {
                    continue;
                };
                let key = format!("{}:{name}", node.id);
                let value = values
                    .get(&format!("{}:field-{index}", node.id))
                    .or_else(|| values.get(&key))
                    .or_else(|| field.get("value"))
                    .cloned()
                    .unwrap_or_else(|| json!(""));
                fields.entry(name.to_owned()).or_default().push(value);
            }
        }
        for child in node.children.iter().chain(node.slots.values().flatten()) {
            visit(child, values, fields);
        }
    }
    let mut fields = BTreeMap::new();
    visit(root, values, &mut fields);
    fields
}

pub fn extract_payload(
    binding: &EventBinding,
    detail: &Value,
) -> Result<BTreeMap<String, Value>, CatalogueError> {
    fn check(value: &Value, depth: usize, count: &mut usize, bytes: &mut usize) -> bool {
        *count += 1;
        if depth > 32 || *count > 4096 {
            return false;
        }
        match value {
            Value::String(text) => {
                *bytes += text.len();
            }
            Value::Array(items) => {
                for item in items {
                    if !check(item, depth + 1, count, bytes) {
                        return false;
                    }
                }
            }
            Value::Object(map) => {
                for (key, item) in map {
                    *bytes += key.len();
                    if !check(item, depth + 1, count, bytes) {
                        return false;
                    }
                }
            }
            _ => {}
        }
        *bytes <= crate::profile::MAX_RESPONSE_BYTES
    }
    if !check(detail, 1, &mut 0, &mut 0) {
        return Err(CatalogueError::new("Event detail exceeds data limits."));
    }
    let mut payload = BTreeMap::new();
    for (name, spec) in &binding.payload {
        let Some(value) = detail.pointer(&spec.path) else {
            return Err(CatalogueError::new(format!(
                "Missing event payload {}.",
                spec.path
            )));
        };
        let valid = match spec.value_type.as_str() {
            "string" => value.as_str().is_some_and(|s| s.len() <= MAX_STRING_BYTES),
            "boolean" => value.is_boolean(),
            "integer" => crate::property::exact_integer(value).is_some(),
            "number" => value.as_f64().is_some_and(f64::is_finite),
            "object" => value.is_object(),
            "array" => value.is_array(),
            _ => false,
        };
        if !valid {
            return Err(CatalogueError::new(format!(
                "Invalid event payload type for {name}."
            )));
        }
        let value = if spec.value_type == "integer" {
            json!(crate::property::exact_integer(value).unwrap())
        } else {
            value.clone()
        };
        payload.insert(name.clone(), value);
    }
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(value: Value) -> ScreenNode {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn disabled_groups_exclude_nested_children_and_slots_from_form_submission() {
        let mut root = node(json!({"id":"form","type":"form","children":[
            {"id":"enabled","type":"input","props":{"name":"keep","value":"ok"}},
            {"id":"group","type":"fieldset","props":{"disabled":true},"children":[
                {"id":"missing","type":"input","props":{"name":"missing","required":true}},
                {"id":"draft","type":"input","props":{"name":"draft"}}
            ],"slots":{"extra":[
                {"id":"radio","type":"input","props":{"type":"radio","name":"choice","required":true}},
                {"id":"nested","type":"input","props":{"name":"nested","value":"slot"}}
            ]}}
        ]}));
        let mut values = BTreeMap::from([("draft".into(), json!("edited"))]);
        assert!(validate_form(&root, &values).is_ok());
        assert_eq!(successful_controls(&root, &values), BTreeMap::from([
            ("keep".into(), vec![json!("ok")]),
        ]));
        root.children[1].props.insert("disabled".into(), json!(false));
        assert!(validate_form(&root, &values).is_err());
        values.insert("radio".into(), json!(true));
        assert!(validate_form(&root, &values).is_err());
        values.insert("missing".into(), json!("filled"));
        assert!(validate_form(&root, &values).is_ok());
        let fields = successful_controls(&root, &values);
        assert_eq!(fields["draft"], vec![json!("edited")]);
        assert_eq!(fields["nested"], vec![json!("slot")]);
    }

    #[test]
    fn document_fields_submit_text_instead_of_mode_metadata_and_keep_readonly() {
        let root = node(json!({"id":"form","type":"form","children":[
            {"id":"rich","type":"documents/RichTextEditor","props":{"name":"body","content":"Initial rich","readonly":true}},
            {"id":"markdown","type":"documents/MarkdownEditor","props":{"value":"# Initial markdown"}},
            {"id":"alias","type":"documents/FixedFormatToolbar","props":{"name":"aliasBody","content":"Alias content","readonly":true}},
            {"id":"disabled","type":"documents/RichTextEditor","props":{"content":"Omitted","disabled":true}}
        ]}));
        let values = BTreeMap::from([
            ("rich".into(), json!({"name":"content","value":"Event metadata"})),
            ("rich:body".into(), json!("Current rich")),
            ("markdown".into(), json!({"name":"markdownMode","value":"visual"})),
        ]);
        assert_eq!(successful_controls(&root, &values), BTreeMap::from([
            ("body".into(), vec![json!("Current rich")]),
            ("aliasBody".into(), vec![json!("Alias content")]),
            ("markdown".into(), vec![json!("# Initial markdown")]),
        ]));
    }

    #[test]
    fn repeated_controls_preserve_values_and_omit_disabled_unchecked() {
        let root = node(json!({"id":"form","type":"form","children":[
            {"id":"first","type":"input","props":{"name":"tag","value":"a"}},
            {"id":"second","type":"input","props":{"name":"tag","value":"b"}},
            {"id":"off","type":"checkbox","props":{"name":"off","checked":false}},
            {"id":"on","type":"checkbox","props":{"name":"on","checked":true,"value":"yes"}},
            {"id":"disabled","type":"input","props":{"name":"ignored","disabled":true}}
        ]}));
        let result = successful_controls(
            &root,
            &BTreeMap::from([("second".into(), json!("changed"))]),
        );
        assert_eq!(
            result,
            BTreeMap::from([
                ("tag".into(), vec![json!("a"), json!("changed")]),
                ("on".into(), vec![json!("yes")])
            ])
        );
    }

    #[test]
    fn successful_controls_include_input_checkboxes_and_dirname_but_keep_readonly() {
        let root = node(json!({"id":"form","type":"form","children":[
            {"id":"checked","type":"input","props":{"type":"checkbox","name":"flag","value":"yes","checked":true}},
            {"id":"unchecked","type":"input","props":{"type":"checkbox","name":"skip","checked":false}},
            {"id":"text","type":"input","props":{"name":"title","value":"draft","dirname":"title.dir","dir":"rtl","readonly":true}}
        ]}));
        assert_eq!(
            successful_controls(&root, &BTreeMap::new()),
            BTreeMap::from([
                ("flag".into(), vec![json!("yes")]),
                ("title".into(), vec![json!("draft")]),
                ("title.dir".into(), vec![json!("rtl")]),
            ])
        );
    }

    #[test]
    fn successful_controls_submit_checked_basic_choices_with_declared_values() {
        let root = node(json!({"id":"form","type":"form","children":[
            {"id":"enabled","type":"basic/checkbox","props":{"name":"enabled","value":"yes"}},
            {"id":"disabled","type":"basic/checkbox","props":{"name":"disabled","value":"no","checked":true}},
            {"id":"notifications","type":"basic/switch","props":{"name":"notifications","value":"enabled"}},
            {"id":"muted","type":"basic/switch","props":{"name":"muted","value":"muted","checked":true}}
        ]}));
        let values = BTreeMap::from([
            ("enabled".into(), json!(true)),
            ("disabled".into(), json!(false)),
            ("notifications".into(), json!(true)),
            ("muted".into(), json!(false)),
        ]);

        assert_eq!(
            successful_controls(&root, &values),
            BTreeMap::from([
                ("enabled".into(), vec![json!("yes")]),
                ("notifications".into(), vec![json!("enabled")]),
            ])
        );
    }

    #[test]
    fn generative_panels_submit_all_rendered_fields_without_invented_defaults() {
        let root = node(json!({"id":"generation","type":"generative/SeedInput","props":{
            "name":"description", "value":"A courtyard", "negativePrompt":"blur, watermark", "seed":"00042",
            "options":[{"value":"photo","selected":true}], "aspectRatio":"7:3"
        }}));
        let values = BTreeMap::from([
            ("generation".into(), json!("Edited courtyard")),
            ("generation:negativePrompt".into(), json!(["blur", "people"])),
            ("generation:seed".into(), json!("00007")),
            ("generation:style".into(), json!("ink")),
            ("generation:aspectRatio".into(), json!("1:1")),
        ]);
        assert_eq!(successful_controls(&root, &values), BTreeMap::from([
            ("description".into(), vec![json!("Edited courtyard")]),
            ("negativePrompt".into(), vec![json!("blur,people")]),
            ("seed".into(), vec![json!("00007")]),
            ("style".into(), vec![json!("ink")]),
            ("aspectRatio".into(), vec![json!("1:1")]),
        ]));
        let mut initial = root.clone();
        initial.props.insert("style".into(), json!(""));
        assert_eq!(
            successful_controls(&initial, &BTreeMap::new())["style"],
            vec![json!("photo")],
            "an empty style uses the caller-selected option"
        );
        let empty = node(json!({"id":"empty","type":"generative/ImageGenerationPanel"}));
        assert_eq!(successful_controls(&empty, &BTreeMap::new()),
            ["prompt", "negativePrompt", "seed", "style", "aspectRatio"].into_iter()
                .map(|key| (key.to_owned(), vec![json!("")])).collect::<BTreeMap<_, _>>());
        let queue = node(json!({"id":"queue","type":"generative/GenerationQueue"}));
        assert!(successful_controls(&queue, &BTreeMap::new()).is_empty(),
            "unrelated generative components do not gain form fields");
    }

    #[test]
    fn successful_controls_submit_quarter_year_only_when_the_template_renders_it() {
        let root = node(json!({"id":"form","type":"form","children":[
            {"id":"period","type":"forms/QuarterPicker","props":{"name":"period","value":"Q1","year":"2026"}},
            {"id":"fiscal","type":"forms/QuarterPicker","props":{"name":"fiscal","value":"Q2","yearLabel":"Fiscal year"}},
            {"id":"plain","type":"forms/QuarterPicker","props":{"name":"plain","value":"Q3"}},
            {"id":"disabled","type":"forms/QuarterPicker","props":{"name":"disabled","value":"Q4","year":"2026","disabled":true}}
        ]}));
        let result = successful_controls(
            &root,
            &BTreeMap::from([
                ("period".into(), json!("Q4")),
                ("period:year".into(), json!("2030")),
                ("fiscal:year".into(), json!("2040")),
            ]),
        );
        assert_eq!(
            result,
            BTreeMap::from([
                ("fiscal".into(), vec![json!("Q2")]),
                ("fiscal_year".into(), vec![json!("2040")]),
                ("period".into(), vec![json!("Q4")]),
                ("period_year".into(), vec![json!("2030")]),
                ("plain".into(), vec![json!("Q3")]),
            ])
        );
    }

    #[test]
    fn input_constraints_enforce_lengths_pattern_and_numeric_step() {
        let root = node(json!({"id":"form","type":"form","children":[
            {"id":"code","type":"input","props":{"label":"Code","minLength":"4","maxLength":"4","pattern":"[A-Z]{2}[0-9]{2}"}},
            {"id":"count","type":"input","props":{"label":"Count","type":"number","min":"2","max":8,"step":"2"}}
        ]}));
        let valid = BTreeMap::from([("code".into(), json!("AB12")), ("count".into(), json!("6"))]);
        assert!(validate_form(&root, &valid).is_ok());
        let short = BTreeMap::from([("code".into(), json!("A1")), ("count".into(), json!("6"))]);
        assert!(
            validate_form(&root, &short)
                .unwrap_err()
                .message
                .contains("minLength")
        );
        let mismatch =
            BTreeMap::from([("code".into(), json!("AB12")), ("count".into(), json!("5"))]);
        assert!(
            validate_form(&root, &mismatch)
                .unwrap_err()
                .message
                .contains("step")
        );
    }

    #[test]
    fn input_constraints_enforce_email_url_and_date_ranges() {
        let root = node(json!({"id":"form","type":"form","children":[
            {"id":"email","type":"input","props":{"type":"email","multiple":true}},
            {"id":"url","type":"input","props":{"type":"url"}},
            {"id":"day","type":"input","props":{"type":"date","min":"2024-01-01","max":"2024-01-10","step":"2"}}
        ]}));
        let valid = BTreeMap::from([
            ("email".into(), json!("a@example.com, b@example.net")),
            ("url".into(), json!("https://example.com/a")),
            ("day".into(), json!("2024-01-09")),
        ]);
        assert!(validate_form(&root, &valid).is_ok());
        let invalid_email = BTreeMap::from([("email".into(), json!("invalid"))]);
        assert!(
            validate_form(&root, &invalid_email)
                .unwrap_err()
                .message
                .contains("email")
        );
        let invalid_date = BTreeMap::from([
            ("email".into(), json!("a@example.com")),
            ("url".into(), json!("https://example.com")),
            ("day".into(), json!("2024-01-10")),
        ]);
        assert!(
            validate_form(&root, &invalid_date)
                .unwrap_err()
                .message
                .contains("step")
        );
    }

    #[test]
    fn period_picker_constraints_validate_month_week_and_year_values() {
        let root = node(json!({"id":"form","type":"form","children":[
            {"id":"month","type":"forms/MonthPicker","props":{"min":"2026-02","max":2026}},
            {"id":"week","type":"forms/WeekPicker","props":{"min":"2026-W10","max":2026}},
            {"id":"year","type":"forms/YearPicker","props":{"min":"2026","max":2027}}
        ]}));
        assert!(
            validate_form(
                &root,
                &BTreeMap::from([
                    ("month".into(), json!("2026-06")),
                    ("week".into(), json!("2026-W11")),
                    ("year".into(), json!("2027")),
                ])
            )
            .is_ok()
        );
        for values in [
            BTreeMap::from([("month".into(), json!("2026-01"))]),
            BTreeMap::from([("week".into(), json!("2026-W09"))]),
            BTreeMap::from([("year".into(), json!("2028"))]),
        ] {
            assert!(validate_form(&root, &values).is_err());
        }
    }

    #[test]
    fn readonly_and_hidden_inputs_are_barred_from_constraint_validation() {
        let root = node(json!({"id":"form","type":"form","children":[
            {"id":"readonly","type":"input","props":{"readonly":true,"required":true,"pattern":"[A-Z]+"}},
            {"id":"hidden","type":"input","props":{"type":"hidden","required":true}}
        ]}));
        assert!(validate_form(&root, &BTreeMap::new()).is_ok());
    }

    #[test]
    fn html_v_only_pattern_syntax_is_rejected_explicitly() {
        let root = node(json!({"id":"form","type":"form","children":[
            {"id":"code","type":"input","props":{"pattern":"[a&&b]"}}
        ]}));
        let error =
            validate_form(&root, &BTreeMap::from([("code".into(), json!("a"))])).unwrap_err();
        assert!(error.message.contains("unsupported pattern syntax"));
    }

    #[test]
    fn html_ascii_email_url_and_common_pattern_shorthands_are_supported() {
        assert!(valid_email(
            "a.b+tag!$%&'*-/=?^_`{|}~@example-domain.test",
            false
        ));
        assert!(!valid_email("local@example!.test", false));
        assert!(valid_url("mailto:user@example.com"));
        assert!(valid_url("urn:isbn:9780140328721"));
        assert_eq!(pattern_matches(r"\d\w\s", "7A "), Ok(true));
        assert_eq!(pattern_matches(r"\D\W\S", "a!x"), Ok(true));
    }

    #[test]
    fn payload_requires_declared_types_and_escaped_pointers() {
        let binding: EventBinding = serde_json::from_value(json!({"on":"ely:action","action":"save","target":"region","payload":{"count":{"path":"/value/a~1b","type":"integer"}}})).unwrap();
        assert_eq!(
            extract_payload(&binding, &json!({"value":{"a/b":3}})).unwrap()["count"],
            json!(3)
        );
        assert!(extract_payload(&binding, &json!({"value":{"a/b":"3"}})).is_err());
        assert!(extract_payload(&binding, &json!({})).is_err());
    }
}

pub(crate) fn validate_events(
    screen: &crate::dashboard::Screen,
    registry: &crate::catalogue::CatalogueRegistry,
) -> Result<(), CatalogueError> {
    fn key(value: &str) -> bool {
        let mut chars = value.chars();
        value.len() <= 128
            && chars.next().is_some_and(|c| c.is_ascii_alphabetic())
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    }
    fn visit(
        node: &ScreenNode,
        root: &ScreenNode,
        registry: &crate::catalogue::CatalogueRegistry,
    ) -> Result<(), CatalogueError> {
        let contract = registry
            .get(&node.node_type)
            .ok_or_else(|| CatalogueError::new("Missing event contract."))?;
        for binding in bindings(node)? {
            if !contract.events.contains(&binding.on)
                || !key(&binding.action)
                || !find_node(root, &binding.target).is_some_and(|target| {
                    registry
                        .get(&target.node_type)
                        .is_some_and(|contract| contract.container.as_deref() == Some("region"))
                })
            {
                return Err(CatalogueError::new(format!(
                    "Unsupported event, action or target on {}.",
                    node.id
                )));
            }
            if !binding.source_action.is_empty()
                && (binding.on != "ely:action"
                    || binding.source_action.len() > 128
                    || binding.source_action.contains(['\0', '\r', '\n']))
            {
                return Err(CatalogueError::new("Invalid sourceAction."));
            }
            if binding.payload.len() > 32 {
                return Err(CatalogueError::new("Too many event payload fields."));
            }
            for (name, spec) in &binding.payload {
                if !crate::profile::is_valid_field_name(name)
                    || !spec.path.starts_with('/')
                    || spec.path.len() > 512
                    || spec.path.split('/').count() > 33
                    || !matches!(
                        spec.value_type.as_str(),
                        "string" | "boolean" | "integer" | "number" | "object" | "array"
                    )
                {
                    return Err(CatalogueError::new("Invalid typed event payload binding."));
                }
                for token in spec.path.split('/').skip(1) {
                    let mut chars = token.chars();
                    while let Some(c) = chars.next() {
                        if c == '~' && !matches!(chars.next(), Some('0' | '1')) {
                            return Err(CatalogueError::new("Invalid event JSON Pointer escape."));
                        }
                    }
                    if matches!(token, "__proto__" | "constructor" | "prototype") {
                        return Err(CatalogueError::new("Reserved event payload path."));
                    }
                }
            }
        }
        for child in node.children.iter().chain(node.slots.values().flatten()) {
            visit(child, root, registry)?;
        }
        Ok(())
    }
    visit(&screen.root, &screen.root, registry)
}

pub(crate) fn validate_resolved_node(node: &ScreenNode) -> Result<(), CatalogueError> {
    if !node.bindings.is_empty()
        || node.when.is_some()
        || node.repeat.is_some()
        || node.use_template.is_some()
        || !node.params.is_empty()
        || !node.param_bindings.is_empty()
    {
        return Err(CatalogueError::new(
            "Action responses must contain resolved nodes.",
        ));
    }
    for child in node.children.iter().chain(node.slots.values().flatten()) {
        validate_resolved_node(child)?;
    }
    Ok(())
}

pub(crate) fn validate_form(
    node: &ScreenNode,
    values: &BTreeMap<String, Value>,
) -> Result<(), CatalogueError> {
    let mut required_radio_groups = BTreeMap::new();
    collect_required_radio_groups(node, values, &mut required_radio_groups);
    if let Some((name, _)) = required_radio_groups.iter().find(|(_, checked)| !**checked) {
        return Err(CatalogueError::new(format!("{name} is required.")));
    }
    validate_form_node(node, values)
}

fn validate_form_node(
    node: &ScreenNode,
    values: &BTreeMap<String, Value>,
) -> Result<(), CatalogueError> {
    if node.props.get("disabled").and_then(Value::as_bool) == Some(true) {
        return Ok(());
    }
    let type_name = input_type(node);
    let readonly = node.props.get("readonly").and_then(Value::as_bool) == Some(true);
    if node.node_type == "forms/DateRangePicker" && !readonly {
        let start = values.get(&node.id).or_else(|| node.props.get("value"));
        validate_input_constraints(node, "date", start, true)?;
        let end = values
            .get(&format!("{}:end", node.id))
            .or_else(|| node.props.get("end"));
        let mut end_node = node.clone();
        end_node.props.insert("label".into(), json!("End"));
        validate_input_constraints(&end_node, "date", end, true)?;
        if let (Some(start), Some(end)) = (
            start
                .and_then(Value::as_str)
                .and_then(|value| value.parse::<Date>().ok()),
            end.and_then(Value::as_str)
                .and_then(|value| value.parse::<Date>().ok()),
        ) && end < start
        {
            return Err(CatalogueError::new("End must not be before start."));
        }
    } else if let Some(length) = pin_slot_count(node) {
        if !readonly
            && node.props.get("required").and_then(Value::as_bool) == Some(true)
            && length > 0
            && value_text(values.get(&node.id).or_else(|| node.props.get("value"))).chars().count()
                != length
        {
            return Err(CatalogueError::new("Enter every PIN digit."));
        }
    } else if type_name != "hidden" && !readonly {
        let value = values.get(&node.id).or_else(|| node.props.get("value"));
        let grouped_radio = type_name == "radio"
            && node.props.get("required").and_then(Value::as_bool) == Some(true)
            && node.props.get("name").and_then(Value::as_str).is_some();
        validate_input_constraints(node, type_name, value, !grouped_radio)?;
    }
    if let Some(fields) = node.props.get("fields").and_then(Value::as_array) {
        for (index, field) in fields.iter().enumerate() {
            let field_props = field.as_object().ok_or_else(|| {
                CatalogueError::new(format!("{} has an invalid field definition.", node.id))
            })?;
            if field_props.get("disabled").and_then(Value::as_bool) == Some(true)
                || field_props.get("readonly").and_then(Value::as_bool) == Some(true)
            {
                continue;
            }
            let field_node = ScreenNode {
                props: field_props
                    .iter()
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect(),
                ..node.clone()
            };
            let field_type = input_type(&field_node);
            if field_type == "hidden" {
                continue;
            }
            let name = field_props.get("name").and_then(Value::as_str);
            let value = values
                .get(&format!("{}:field-{index}", node.id))
                .or_else(|| name.and_then(|name| values.get(&format!("{}:{name}", node.id))))
                .or_else(|| field_props.get("value"));
            let grouped_radio = field_type == "radio"
                && field_props.get("required").and_then(Value::as_bool) == Some(true)
                && name.is_some();
            validate_input_constraints(&field_node, field_type, value, !grouped_radio)?;
        }
    }
    for child in node.children.iter().chain(node.slots.values().flatten()) {
        validate_form_node(child, values)?;
    }
    Ok(())
}

fn collect_required_radio_groups(
    node: &ScreenNode,
    values: &BTreeMap<String, Value>,
    groups: &mut BTreeMap<String, bool>,
) {
    if node.props.get("disabled").and_then(Value::as_bool) == Some(true) {
        return;
    }
    if input_type(node) == "radio"
        && node.props.get("required").and_then(Value::as_bool) == Some(true)
        && let Some(name) = node.props.get("name").and_then(Value::as_str)
    {
        let checked = values
            .get(&node.id)
            .or_else(|| node.props.get("checked"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        *groups.entry(name.to_owned()).or_default() |= checked;
    }
    for child in node.children.iter().chain(node.slots.values().flatten()) {
        collect_required_radio_groups(child, values, groups);
    }
}

fn input_type(node: &ScreenNode) -> &str {
    node.props
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_else(|| match node.node_type.as_str() {
            "forms/EmailInput" => "email",
            "forms/UrlInput" => "url",
            "forms/PhoneInput" => "tel",
            "forms/NumberInput" => "number",
            "forms/YearPicker" => "number",
            "forms/MonthPicker" => "month",
            "forms/WeekPicker" => "week",
            "forms/SearchInput" => "search",
            "forms/PasswordInput" => "password",
            _ => "text",
        })
}

fn pin_slot_count(node: &ScreenNode) -> Option<usize> {
    let count = node
        .props
        .get("items")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    match node.node_type.as_str() {
        "forms/PinInput" | "forms/OTPInput" => Some(if count == 0 { 4 } else { count }),
        "basic/pin-input" => Some(count),
        _ => None,
    }
}

fn value_text(value: Option<&Value>) -> &str {
    value.and_then(Value::as_str).unwrap_or_default()
}

fn validate_input_constraints(
    node: &ScreenNode,
    input_type: &str,
    value: Option<&Value>,
    enforce_required: bool,
) -> Result<(), CatalogueError> {
    let label = node
        .props
        .get("label")
        .and_then(Value::as_str)
        .unwrap_or(&node.id);
    let empty = is_empty(value);
    if enforce_required
        && node.props.get("required").and_then(Value::as_bool) == Some(true)
        && empty
    {
        return Err(CatalogueError::new(format!("{label} is required.")));
    }
    if empty {
        return Ok(());
    }
    let Some(text) = value.and_then(Value::as_str) else {
        return Ok(());
    };
    let length = text.encode_utf16().count();
    if let Some(minimum) = prop_usize(node, "minLength")
        && length < minimum
    {
        return Err(CatalogueError::new(format!(
            "{label} is shorter than minLength."
        )));
    }
    if let Some(maximum) = prop_usize(node, "maxLength")
        && length > maximum
    {
        return Err(CatalogueError::new(format!("{label} exceeds maxLength.")));
    }
    if let Some(pattern) = node.props.get("pattern").and_then(Value::as_str) {
        match pattern_matches(pattern, text) {
            Ok(true) => {}
            Ok(false) => {
                return Err(CatalogueError::new(format!(
                    "{label} does not match pattern."
                )));
            }
            Err(()) => {
                return Err(CatalogueError::new(format!(
                    "{label} uses unsupported pattern syntax."
                )));
            }
        }
    }
    match input_type {
        "email"
            if !valid_email(
                text,
                node.props.get("multiple").and_then(Value::as_bool) == Some(true),
            ) =>
        {
            return Err(CatalogueError::new(format!(
                "{label} is not a valid email address."
            )));
        }
        "url" if !valid_url(text) => {
            return Err(CatalogueError::new(format!("{label} is not a valid URL.")));
        }
        "date" => validate_date_constraints(node, text, label)?,
        "month" => validate_month_constraints(node, text, label)?,
        "week" => validate_week_constraints(node, text, label)?,
        "number" | "range" => validate_number_constraints(node, text, label)?,
        _ => {}
    }
    Ok(())
}

fn is_empty(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::String(value)) => value.is_empty(),
        Some(Value::Array(values)) => values.is_empty(),
        Some(Value::Bool(checked)) => !checked,
        _ => false,
    }
}

fn prop_usize(node: &ScreenNode, key: &str) -> Option<usize> {
    node.props.get(key).and_then(|value| match value {
        Value::Number(number) => number.as_u64().and_then(|value| value.try_into().ok()),
        Value::String(text) => text.parse().ok(),
        _ => None,
    })
}

fn prop_f64(node: &ScreenNode, key: &str) -> Option<f64> {
    node.props
        .get(key)
        .and_then(|value| match value {
            Value::Number(number) => number.as_f64(),
            Value::String(text) => text.parse().ok(),
            _ => None,
        })
        .filter(|value: &f64| value.is_finite())
}

fn validate_number_constraints(
    node: &ScreenNode,
    text: &str,
    label: &str,
) -> Result<(), CatalogueError> {
    let value: f64 = text
        .parse()
        .map_err(|_| CatalogueError::new(format!("{label} is not a number.")))?;
    if !value.is_finite() {
        return Err(CatalogueError::new(format!("{label} is not a number.")));
    }
    if prop_f64(node, "min").is_some_and(|min| value < min) {
        return Err(CatalogueError::new(format!("{label} is below min.")));
    }
    if prop_f64(node, "max").is_some_and(|max| value > max) {
        return Err(CatalogueError::new(format!("{label} exceeds max.")));
    }
    if let Some(step) = prop_f64(node, "step").filter(|step| *step > 0.0) {
        let base = prop_f64(node, "min").unwrap_or(0.0);
        let quotient = (value - base) / step;
        if (quotient - quotient.round()).abs() > 1e-9 * quotient.abs().max(1.0) {
            return Err(CatalogueError::new(format!("{label} does not match step.")));
        }
    }
    Ok(())
}

fn parse_month(text: &str) -> Option<(i16, i8)> {
    let (year, month) = text.split_once('-')?;
    Some((
        year.parse().ok()?,
        month
            .parse::<i8>()
            .ok()
            .filter(|month| (1..=12).contains(month))?,
    ))
}

fn validate_month_constraints(
    node: &ScreenNode,
    text: &str,
    label: &str,
) -> Result<(), CatalogueError> {
    let value = parse_month(text)
        .ok_or_else(|| CatalogueError::new(format!("{label} is not a valid month.")))?;
    let min = node
        .props
        .get("min")
        .and_then(Value::as_str)
        .and_then(parse_month);
    let max = node
        .props
        .get("max")
        .and_then(Value::as_str)
        .and_then(parse_month);
    if min.is_some_and(|min| value < min) {
        return Err(CatalogueError::new(format!("{label} is before min.")));
    }
    if max.is_some_and(|max| value > max) {
        return Err(CatalogueError::new(format!("{label} is after max.")));
    }
    Ok(())
}

fn parse_week(text: &str) -> Option<Date> {
    let (year, week) = text.split_once("-W")?;
    ISOWeekDate::new(year.parse().ok()?, week.parse().ok()?, Weekday::Monday)
        .ok()
        .map(|week| week.date())
}

fn validate_week_constraints(
    node: &ScreenNode,
    text: &str,
    label: &str,
) -> Result<(), CatalogueError> {
    let value = parse_week(text)
        .ok_or_else(|| CatalogueError::new(format!("{label} is not a valid ISO week.")))?;
    let min = node
        .props
        .get("min")
        .and_then(Value::as_str)
        .and_then(parse_week);
    let max = node
        .props
        .get("max")
        .and_then(Value::as_str)
        .and_then(parse_week);
    if min.is_some_and(|min| value < min) {
        return Err(CatalogueError::new(format!("{label} is before min.")));
    }
    if max.is_some_and(|max| value > max) {
        return Err(CatalogueError::new(format!("{label} is after max.")));
    }
    Ok(())
}

fn validate_date_constraints(
    node: &ScreenNode,
    text: &str,
    label: &str,
) -> Result<(), CatalogueError> {
    let value: Date = text
        .parse()
        .map_err(|_| CatalogueError::new(format!("{label} is not a valid date.")))?;
    let min = node
        .props
        .get("min")
        .and_then(Value::as_str)
        .map(str::parse::<Date>)
        .transpose()
        .map_err(|_| CatalogueError::new(format!("{label} has an invalid min date.")))?;
    let max = node
        .props
        .get("max")
        .and_then(Value::as_str)
        .map(str::parse::<Date>)
        .transpose()
        .map_err(|_| CatalogueError::new(format!("{label} has an invalid max date.")))?;
    if min.is_some_and(|min| value < min) {
        return Err(CatalogueError::new(format!("{label} is before min.")));
    }
    if max.is_some_and(|max| value > max) {
        return Err(CatalogueError::new(format!("{label} is after max.")));
    }
    if let Some(step) = prop_f64(node, "step").filter(|step| *step > 0.0) {
        let base = min.unwrap_or_else(|| "1970-01-01".parse().expect("constant date"));
        let days = (value - base).get_days() as f64;
        let quotient = days / step;
        if (quotient - quotient.round()).abs() > 1e-9 * quotient.abs().max(1.0) {
            return Err(CatalogueError::new(format!("{label} does not match step.")));
        }
    }
    Ok(())
}

fn valid_email(text: &str, multiple: bool) -> bool {
    let entries: Vec<_> = if multiple {
        text.split(',').map(str::trim).collect()
    } else {
        vec![text]
    };
    !entries.is_empty()
        && entries.into_iter().all(|entry| {
            let Some((local, domain)) = entry.rsplit_once('@') else {
                return false;
            };
            !local.is_empty()
                && !domain.is_empty()
                && local.chars().all(|character| {
                    character.is_ascii_alphanumeric()
                        || matches!(
                            character,
                            '.' | '!'
                                | '#'
                                | '$'
                                | '%'
                                | '&'
                                | '\''
                                | '*'
                                | '+'
                                | '/'
                                | '='
                                | '?'
                                | '^'
                                | '_'
                                | '`'
                                | '{'
                                | '|'
                                | '}'
                                | '~'
                                | '-'
                        )
                })
                && domain.split('.').all(|label| {
                    !label.is_empty()
                        && label.len() <= 63
                        && !label.starts_with('-')
                        && !label.ends_with('-')
                        && label
                            .chars()
                            .all(|character| character.is_ascii_alphanumeric() || character == '-')
                })
        })
}

fn valid_url(text: &str) -> bool {
    Url::parse(text).is_ok()
}

fn pattern_matches(pattern: &str, text: &str) -> Result<bool, ()> {
    // HTML patterns use JavaScript's v-mode regex grammar. We translate common
    // ASCII shorthands below. Unicode properties, Unicode set operations, string
    // properties, and negated shorthands inside a character class have no equivalent
    // Rust-regex meaning here, so reject them rather than applying a different rule.
    if ["&&", "--", "\\q{", "\\p", "\\P"]
        .iter()
        .any(|syntax| pattern.contains(syntax))
    {
        return Err(());
    }
    let expression = format!(r"\A(?:{})\z", html_v_to_rust(pattern)?);
    Regex::new(&expression)
        .map(|regex| regex.is_match(text))
        .map_err(|_| ())
}

fn html_v_to_rust(pattern: &str) -> Result<String, ()> {
    const SPACE: &str = "\\u{0009}-\\u{000D}\\u{0020}\\u{00A0}\\u{1680}\\u{2000}-\\u{200A}\\u{2028}\\u{2029}\\u{202F}\\u{205F}\\u{3000}\\u{FEFF}";
    let mut output = String::with_capacity(pattern.len());
    let mut chars = pattern.chars();
    let mut in_class = false;
    while let Some(character) = chars.next() {
        match character {
            '[' => {
                in_class = true;
                output.push(character);
            }
            ']' => {
                in_class = false;
                output.push(character);
            }
            '\\' => {
                let escaped = chars.next().ok_or(())?;
                let replacement = match escaped {
                    'd' if in_class => "0-9",
                    'd' => "[0-9]",
                    'w' if in_class => "A-Za-z0-9_",
                    'w' => "[A-Za-z0-9_]",
                    's' if in_class => SPACE,
                    's' => {
                        output.push('[');
                        output.push_str(SPACE);
                        output.push(']');
                        continue;
                    }
                    'D' | 'W' | 'S' if in_class => return Err(()),
                    'D' => "[^0-9]",
                    'W' => "[^A-Za-z0-9_]",
                    'S' => {
                        output.push_str("[^");
                        output.push_str(SPACE);
                        output.push(']');
                        continue;
                    }
                    '^' | '$' | '\\' | '.' | '*' | '+' | '?' | '(' | ')' | '[' | ']' | '{'
                    | '}' | '|' | '/' | '-' => {
                        output.push('\\');
                        output.push(escaped);
                        continue;
                    }
                    _ => return Err(()),
                };
                output.push_str(replacement);
            }
            _ => output.push(character),
        }
    }
    Ok(output)
}
