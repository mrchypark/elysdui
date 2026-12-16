//! Raw SDUI directive resolution for the GPUI screen model.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::{
    catalogue::{CatalogueContract, CatalogueProperty, CatalogueRegistry},
    dashboard::{Screen, ScreenError, ScreenNode, validate_screen},
    profile::{MAX_DEPTH, MAX_NODES, MAX_STRING_BYTES},
    property::{exact_integer, normalize, numbers_equal},
};

const MAX_TEMPLATES: usize = 128;
const MAX_PARAMS: usize = 64;
const MAX_EVENTS: usize = 16;
const MAX_CONDITION_NODES: usize = 128;
const MAX_CONDITION_DEPTH: usize = 16;

#[derive(Clone)]
struct Template {
    params: BTreeMap<String, Param>,
    root: ScreenNode,
}
#[derive(Clone)]
struct Param {
    property: CatalogueProperty,
}
#[derive(Clone)]
struct Scope {
    params: BTreeMap<String, Value>,
    vars: BTreeMap<String, Value>,
    identity: String,
    rewrite: BTreeMap<String, String>,
    unstable: bool,
    in_form: bool,
}
struct Resolver<'a> {
    registry: &'a CatalogueRegistry,
    templates: BTreeMap<String, Template>,
    nodes: usize,
    ids: BTreeSet<String>,
    regions: BTreeSet<String>,
    events: Vec<Value>,
}

/// Resolve one raw screen against immutable JSON data with the embedded catalogue.
pub fn resolve_screen(screen: &Screen, data: &Value) -> Result<Screen, ScreenError> {
    resolve_screen_with_registry(screen, data, CatalogueRegistry::global())
}

/// Resolve one raw screen against immutable JSON data and a trusted catalogue registry.
pub fn resolve_screen_with_registry(
    screen: &Screen,
    data: &Value,
    registry: &CatalogueRegistry,
) -> Result<Screen, ScreenError> {
    validate_screen(screen)?;
    let templates = parse_templates(&screen.templates)?;
    let mut resolver = Resolver {
        registry,
        templates,
        nodes: 0,
        ids: BTreeSet::from([screen.id.clone()]),
        regions: BTreeSet::new(),
        events: Vec::new(),
    };
    resolver.check_template_graph()?;
    resolver.validate_template_declarations(&screen.root)?;
    resolver.validate_declared_regions_and_events(&screen.root)?;
    let roots = resolver.node(
        &screen.root,
        data,
        Scope {
            params: BTreeMap::new(),
            vars: BTreeMap::new(),
            identity: String::new(),
            rewrite: BTreeMap::new(),
            unstable: false,
            in_form: false,
        },
        1,
    )?;
    for event in &resolver.events {
        let target = event
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !resolver.regions.contains(target) {
            return Err(err(format!(
                "Event target '{target}' is not a screen region."
            )));
        }
    }
    let synthetic_root = roots.len() != 1;
    let root = match roots.len() {
        1 => roots.into_iter().next().unwrap(),
        _ => ScreenNode {
            id: synthetic_id(&screen.id),
            node_type: "basic/stack".into(),
            props: BTreeMap::new(),
            bindings: BTreeMap::new(),
            children: roots,
            event: None,
            events: Vec::new(),
            use_template: None,
            params: BTreeMap::new(),
            param_bindings: BTreeMap::new(),
            slots: BTreeMap::new(),
            when: None,
            repeat: None,
        },
    };
    let resolved = Screen {
        version: screen.version.clone(),
        id: screen.id.clone(),
        loader: screen.loader.clone(),
        templates: BTreeMap::new(),
        root,
    };
    // A synthetic root is transport-only. It can wrap exactly MAX_NODES resolved
    // siblings, while the raw-screen validator counts the wrapper as another node.
    if !synthetic_root {
        validate_screen(&resolved)?;
    }
    Ok(resolved)
}

impl<'a> Resolver<'a> {
    fn validate_declared_regions_and_events(&self, root: &ScreenNode) -> Result<(), ScreenError> {
        fn walk(
            resolver: &Resolver<'_>,
            node: &ScreenNode,
            rewrite: &BTreeMap<String, String>,
            unstable: bool,
            regions: &mut BTreeSet<String>,
            targets: &mut Vec<String>,
            depth: usize,
            visits: &mut usize,
        ) -> Result<(), ScreenError> {
            if depth > MAX_DEPTH {
                return Err(err("Tree depth exceeds limit."));
            }
            *visits += 1;
            if *visits > MAX_NODES {
                return Err(err("Template expansion exceeds node limit."));
            }
            let unstable = unstable || node.when.is_some() || node.repeat.is_some();
            if let Some(name) = &node.use_template {
                let template = resolver
                    .templates
                    .get(name)
                    .ok_or_else(|| err(format!("Missing reusable template '{name}'.")))?;
                let namespace = rewrite
                    .get(&node.id)
                    .cloned()
                    .unwrap_or_else(|| node.id.clone());
                return walk(
                    resolver,
                    &template.root,
                    &template_rewrite(&template.root, &namespace)?,
                    unstable,
                    regions,
                    targets,
                    depth + 1,
                    visits,
                );
            }
            let contract = resolver
                .registry
                .get(&node.node_type)
                .ok_or_else(|| err(format!("Unsupported component '{}'.", node.node_type)))?;
            let id = rewrite
                .get(&node.id)
                .cloned()
                .unwrap_or_else(|| node.id.clone());
            if contract.container.as_deref() == Some("region") {
                if unstable {
                    return Err(err(format!(
                        "Region '{id}' cannot be conditional or repeated."
                    )));
                }
                regions.insert(id);
            }
            for event in node.events.iter().chain(node.event.iter()) {
                let event = validate_event(event.clone(), contract, rewrite)?;
                targets.push(event["target"].as_str().unwrap_or_default().to_owned());
            }
            for child in &node.children {
                walk(resolver, child, rewrite, unstable, regions, targets, depth + 1, visits)?;
            }
            for children in node.slots.values() {
                for child in children {
                    walk(resolver, child, rewrite, unstable, regions, targets, depth + 1, visits)?;
                }
            }
            Ok(())
        }
        let mut regions = BTreeSet::new();
        let mut targets = Vec::new();
        let mut visits = 0;
        walk(
            self,
            root,
            &BTreeMap::new(),
            false,
            &mut regions,
            &mut targets,
            1,
            &mut visits,
        )?;
        for target in targets {
            if !regions.contains(&target) {
                return Err(err(format!(
                    "Event target '{target}' is not a screen region."
                )));
            }
        }
        Ok(())
    }

    fn check_template_graph(&self) -> Result<(), ScreenError> {
        fn visit(
            name: &str,
            templates: &BTreeMap<String, Template>,
            visiting: &mut BTreeSet<String>,
            done: &mut BTreeSet<String>,
        ) -> Result<(), ScreenError> {
            if done.contains(name) {
                return Ok(());
            }
            if !visiting.insert(name.into()) {
                return Err(err(format!("Reusable template cycle at '{name}'.")));
            }
            let template = templates
                .get(name)
                .ok_or_else(|| err(format!("Missing reusable template '{name}'.")))?;
            walk_uses(&template.root, &mut |used| {
                visit(used, templates, visiting, done)
            })?;
            visiting.remove(name);
            done.insert(name.into());
            Ok(())
        }
        let mut visiting = BTreeSet::new();
        let mut done = BTreeSet::new();
        for name in self.templates.keys() {
            visit(name, &self.templates, &mut visiting, &mut done)?;
        }
        for template in self.templates.values() {
            self.validate_template_declarations(&template.root)?;
        }
        Ok(())
    }

    fn validate_template_declarations(&self, node: &ScreenNode) -> Result<(), ScreenError> {
        check_node_shape(node)?;
        validate_condition_opt(node.when.as_ref())?;
        if let Some(name) = &node.use_template {
            if !self.templates.contains_key(name) {
                return Err(err(format!("Missing reusable template '{name}'.")));
            }
            if !node.node_type.is_empty()
                || !node.props.is_empty()
                || !node.bindings.is_empty()
                || !node.children.is_empty()
                || !node.slots.is_empty()
                || node.event.is_some()
                || !node.events.is_empty()
            {
                return Err(err(format!(
                    "Use node '{}' cannot also define a component.",
                    node.id
                )));
            }
            let template = self.templates.get(name).expect("checked above");
            if node.params.len() > MAX_PARAMS || node.param_bindings.len() > MAX_PARAMS {
                return Err(err(format!("Too many parameters on '{}'.", node.id)));
            }
            for key in node.params.keys().chain(node.param_bindings.keys()) {
                if !template.params.contains_key(key) {
                    return Err(err(format!(
                        "Use '{}' has unknown parameter '{key}'.",
                        node.id
                    )));
                }
            }
        } else {
            let contract = self
                .registry
                .get(&node.node_type)
                .ok_or_else(|| err(format!("Unsupported component '{}'.", node.node_type)))?;
            if contract.container.is_none() && !node.children.is_empty() {
                return Err(err(format!("Leaf '{}' cannot contain children.", node.id)));
            }
            for name in node.slots.keys() {
                if !contract.slots.contains_key(name) {
                    return Err(err(format!(
                        "Node '{}' has unknown slot '{name}'.",
                        node.id
                    )));
                }
            }
            if node.props.len() > MAX_PARAMS || node.bindings.len() > MAX_PARAMS {
                return Err(err(format!("Too many properties on '{}'.", node.id)));
            }
            for key in node.props.keys().chain(node.bindings.keys()) {
                if !contract.properties.contains_key(key) {
                    return Err(err(format!(
                        "Node '{}' has unknown property '{key}'.",
                        node.id
                    )));
                }
            }
            if node.event.is_some() && !node.events.is_empty() {
                return Err(err(format!(
                    "Event and events are mutually exclusive on '{}'.",
                    node.id
                )));
            }
            let mut events = node.events.clone();
            if let Some(event) = &node.event {
                events.push(event.clone());
            }
            if events.len() > MAX_EVENTS {
                return Err(err(format!("Too many event bindings on '{}'.", node.id)));
            }
            for event in events {
                validate_event(event, contract, &BTreeMap::new())?;
            }
        }
        for child in &node.children {
            self.validate_template_declarations(child)?;
        }
        for children in node.slots.values() {
            for child in children {
                self.validate_template_declarations(child)?;
            }
        }
        Ok(())
    }

    fn node(
        &mut self,
        node: &ScreenNode,
        data: &Value,
        scope: Scope,
        depth: usize,
    ) -> Result<Vec<ScreenNode>, ScreenError> {
        if depth > MAX_DEPTH {
            return Err(err("Tree depth exceeds limit."));
        }
        check_node_shape(node)?;
        let instances = self.repeat(node, data, &scope)?;
        let mut out = Vec::new();
        for mut instance in instances {
            instance.unstable |= node.repeat.is_some() || node.when.is_some();
            self.nodes += 1;
            if self.nodes > MAX_NODES {
                return Err(err("Expanded node count exceeds 1000."));
            }
            if let Some(condition) = &node.when {
                if !condition_value(condition, data, &instance, 1, &mut 0)? {
                    continue;
                }
            }
            if let Some(name) = &node.use_template {
                if !node.node_type.is_empty()
                    || !node.props.is_empty()
                    || !node.bindings.is_empty()
                    || !node.children.is_empty()
                    || !node.slots.is_empty()
                    || node.event.is_some()
                    || !node.events.is_empty()
                {
                    return Err(err(format!(
                        "Use node '{}' cannot also define a component.",
                        node.id
                    )));
                }
                let template = self
                    .templates
                    .get(name)
                    .cloned()
                    .ok_or_else(|| err(format!("Missing reusable template '{name}'.")))?;
                let params = self.parameters(node, &template, data, &instance)?;
                let namespace = instance
                    .rewrite
                    .get(&node.id)
                    .cloned()
                    .unwrap_or_else(|| node.id.clone());
                let rewrite = template_rewrite(&template.root, &namespace)?;
                let mut inner = instance.clone();
                inner.params = params;
                inner.vars.clear();
                inner.rewrite = rewrite;
                inner.unstable = instance.unstable;
                out.extend(self.node(&template.root, data, inner, depth + 1)?);
                continue;
            }
            if !node.params.is_empty() || !node.param_bindings.is_empty() {
                return Err(err(format!(
                    "Parameters require use on node '{}'.",
                    node.id
                )));
            }
            let contract = self
                .registry
                .get(&node.node_type)
                .ok_or_else(|| err(format!("Unsupported component '{}'.", node.node_type)))?;
            if contract.container.as_deref().is_none() && !node.children.is_empty() {
                return Err(err(format!("Leaf '{}' cannot contain children.", node.id)));
            }
            if contract.container.as_deref() == Some("region") && instance.unstable {
                return Err(err(format!(
                    "Region '{}' cannot be conditional or repeated.",
                    node.id
                )));
            }
            if (contract.container.as_deref() == Some("form")
                || contract.contains_form == Some(true))
                && instance.in_form
            {
                return Err(err(format!("Nested form '{}'.", node.id)));
            }
            let id = instance
                .rewrite
                .get(&node.id)
                .cloned()
                .unwrap_or_else(|| node.id.clone());
            let id = dynamic_id(&id, &instance.identity);
            if !self.ids.insert(id.clone()) {
                return Err(err(format!("Duplicate rendered ID '{id}'.")));
            }
            let props = self.properties(node, contract, data, &instance)?;
            let mut events = node.events.clone();
            if let Some(event) = &node.event {
                events.push(event.clone());
            }
            if events.len() > MAX_EVENTS {
                return Err(err(format!("Too many event bindings on '{id}'.")));
            }
            let mut resolved_events = Vec::new();
            for event in events {
                let event = validate_event(event, contract, &instance.rewrite)?;
                self.events.push(event.clone());
                resolved_events.push(event);
            }
            let mut inner = instance.clone();
            inner.in_form |= contract.container.as_deref() == Some("form")
                || contract.contains_form == Some(true);
            let mut children = Vec::new();
            for child in &node.children {
                children.extend(self.node(child, data, inner.clone(), depth + 1)?);
            }
            let mut slots = BTreeMap::new();
            for (name, slot_children) in &node.slots {
                if !contract.slots.contains_key(name) {
                    return Err(err(format!(
                        "Node '{}' has unknown slot '{name}'.",
                        node.id
                    )));
                }
                let before = self.nodes;
                let mut resolved = Vec::new();
                for child in slot_children {
                    resolved.extend(self.node(child, data, inner.clone(), depth + 1)?);
                }
                if let Some(allowed) = contract.slots[name]
                    .get("allowedTypes")
                    .and_then(Value::as_array)
                {
                    for child in &resolved {
                        if !allowed
                            .iter()
                            .any(|value| value.as_str() == Some(&child.node_type))
                        {
                            return Err(err(format!(
                                "Node '{}' slot '{name}' does not allow type '{}'.",
                                node.id, child.node_type
                            )));
                        }
                    }
                }
                if let Some(max) = contract.slots[name].get("maxNodes").and_then(Value::as_u64)
                    && self.nodes - before > max as usize
                {
                    return Err(err(format!(
                        "Node '{}' slot '{name}' exceeds node limit.",
                        node.id
                    )));
                }
                slots.insert(name.clone(), resolved);
            }
            for (name, slot) in &contract.slots {
                if slot.get("required").and_then(Value::as_bool) == Some(true)
                    && !slots.contains_key(name)
                {
                    return Err(err(format!("Node '{}' requires slot '{name}'.", node.id)));
                }
            }
            if contract.container.as_deref() == Some("region") {
                self.regions.insert(id.clone());
            }
            out.push(ScreenNode {
                id,
                node_type: node.node_type.clone(),
                props,
                bindings: BTreeMap::new(),
                children,
                event: None,
                events: resolved_events,
                use_template: None,
                params: BTreeMap::new(),
                param_bindings: BTreeMap::new(),
                slots,
                when: None,
                repeat: None,
            });
        }
        Ok(out)
    }

    fn properties(
        &self,
        node: &ScreenNode,
        contract: &CatalogueContract,
        data: &Value,
        scope: &Scope,
    ) -> Result<BTreeMap<String, Value>, ScreenError> {
        if node.props.len() > MAX_PARAMS || node.bindings.len() > MAX_PARAMS {
            return Err(err(format!("Too many properties on '{}'.", node.id)));
        }
        let mut props = node.props.clone();
        for (key, path) in &node.bindings {
            if props.contains_key(key) {
                return Err(err(format!(
                    "Property '{key}' has both a literal and binding."
                )));
            }
            let value = lookup(path, data, scope)?
                .ok_or_else(|| err(format!("Binding '{path}' is missing.")))?;
            props.insert(key.clone(), value);
        }
        for (key, property) in &contract.properties {
            if !props.contains_key(key) {
                if let Some(value) = &property.default_value {
                    props.insert(key.clone(), value.clone());
                }
            }
        }
        for (key, value) in &mut props {
            let property = contract
                .properties
                .get(key)
                .ok_or_else(|| err(format!("Node '{}' has unknown property '{key}'.", node.id)))?;
            *value = normalize(&format!("{}.{}", node.id, key), value, property)
                .map_err(|e| err(e.message))?;
        }
        for (key, property) in &contract.properties {
            if property.required && !props.contains_key(key) {
                return Err(err(format!(
                    "Node '{}' requires property '{key}'.",
                    node.id
                )));
            }
        }
        crate::catalogue::native::validate(&node.node_type, &props).map_err(|e| err(e.message))?;
        Ok(props)
    }

    fn parameters(
        &self,
        node: &ScreenNode,
        template: &Template,
        data: &Value,
        scope: &Scope,
    ) -> Result<BTreeMap<String, Value>, ScreenError> {
        if node.params.len() > MAX_PARAMS || node.param_bindings.len() > MAX_PARAMS {
            return Err(err(format!("Too many parameters on '{}'.", node.id)));
        }
        let mut params = node.params.clone();
        for (key, path) in &node.param_bindings {
            if !template.params.contains_key(key) {
                return Err(err(format!(
                    "Use '{}' has unknown parameter '{key}'.",
                    node.id
                )));
            }
            if params.contains_key(key) {
                return Err(err(format!(
                    "Parameter '{key}' has both a literal and binding."
                )));
            }
            params.insert(
                key.clone(),
                lookup(path, data, scope)?
                    .ok_or_else(|| err(format!("Parameter binding '{path}' is missing.")))?,
            );
        }
        for (key, value) in &params {
            if !template.params.contains_key(key) {
                return Err(err(format!(
                    "Use '{}' has unknown parameter '{key}'.",
                    node.id
                )));
            }
            if !json_limits(value, 1) {
                return Err(err("Parameter value exceeds structural limit."));
            }
        }
        for (key, parameter) in &template.params {
            if !params.contains_key(key) {
                if let Some(value) = &parameter.property.default_value {
                    params.insert(key.clone(), value.clone());
                } else if parameter.property.required {
                    return Err(err(format!(
                        "Use '{}' requires parameter '{key}'.",
                        node.id
                    )));
                }
            }
        }
        for (key, value) in &mut params {
            let parameter = &template.params[key];
            *value = normalize(
                &format!("use {} parameter {key}", node.id),
                value,
                &parameter.property,
            )
            .map_err(|e| err(e.message))?;
        }
        Ok(params)
    }

    fn repeat(
        &self,
        node: &ScreenNode,
        data: &Value,
        scope: &Scope,
    ) -> Result<Vec<Scope>, ScreenError> {
        let Some(repeat) = &node.repeat else {
            return Ok(vec![scope.clone()]);
        };
        let object = repeat
            .as_object()
            .ok_or_else(|| err("Repeat must be an object."))?;
        if object.len() != 3
            || !object.contains_key("items")
            || !object.contains_key("as")
            || !object.contains_key("key")
        {
            return Err(err("Repeat requires only items, as, and key."));
        }
        let path = object["items"]
            .as_str()
            .ok_or_else(|| err("Repeat items must be a binding."))?;
        let variable = object["as"]
            .as_str()
            .ok_or_else(|| err("Repeat as must be a name."))?;
        let key_path = object["key"]
            .as_str()
            .ok_or_else(|| err("Repeat key must be a pointer."))?;
        if !valid_name(variable) || scope.vars.contains_key(variable) {
            return Err(err(format!(
                "Invalid or shadowed repeat variable '{variable}'."
            )));
        }
        let values = lookup(path, data, scope)?
            .ok_or_else(|| err(format!("Repeat binding '{path}' is missing.")))?;
        let items = values
            .as_array()
            .ok_or_else(|| err("Repeat requires an array."))?;
        if items.len() > MAX_NODES || self.nodes + items.len() > MAX_NODES {
            return Err(err("Expanded node count exceeds 1000."));
        }
        let mut seen = BTreeSet::new();
        let mut scopes = Vec::with_capacity(items.len());
        for item in items {
            let value = pointer(item, key_path)?
                .ok_or_else(|| err(format!("Repeat key '{key_path}' is missing.")))?;
            let key = repeat_key(value)?;
            if !seen.insert(key.clone()) {
                return Err(err(format!("Node '{}' has duplicate repeat key.", node.id)));
            }
            let mut next = scope.clone();
            next.vars.insert(variable.into(), item.clone());
            let id = scope.rewrite.get(&node.id).unwrap_or(&node.id);
            next.identity = hex(&sha256(
                format!("{}\0{}\0{}", scope.identity, id, key).as_bytes(),
            ));
            scopes.push(next);
        }
        Ok(scopes)
    }
}

fn parse_templates(
    raw: &BTreeMap<String, Value>,
) -> Result<BTreeMap<String, Template>, ScreenError> {
    if raw.len() > MAX_TEMPLATES {
        return Err(err("Too many reusable templates."));
    }
    let mut result = BTreeMap::new();
    for (name, value) in raw {
        if !valid_registry_key(name) {
            return Err(err(format!("Invalid reusable template name '{name}'.")));
        }
        let object = value
            .as_object()
            .ok_or_else(|| err(format!("Template '{name}' must be an object.")))?;
        if object.keys().any(|k| k != "params" && k != "root") {
            return Err(err(format!("Template '{name}' has unknown fields.")));
        }
        let root: ScreenNode = serde_json::from_value(
            object
                .get("root")
                .cloned()
                .ok_or_else(|| err(format!("Template '{name}' has no root.")))?,
        )
        .map_err(|e| err(format!("Invalid template '{name}': {e}")))?;
        let mut params = BTreeMap::new();
        let values = match object.get("params") {
            None => None,
            Some(value) => Some(
                value
                    .as_object()
                    .ok_or_else(|| err("Template params must be an object."))?,
            ),
        };
        if let Some(values) = values {
            if values.len() > MAX_PARAMS {
                return Err(err("Too many template parameters."));
            }
            for (key, value) in values {
                if !valid_name(key) {
                    return Err(err(format!("Invalid parameter name '{key}'.")));
                }
                let property = parse_parameter_schema(key, value)?;
                params.insert(key.to_owned(), Param { property });
            }
        }
        check_template_tree(&root, 1, &mut BTreeSet::new(), &mut 0)?;
        result.insert(name.clone(), Template { params, root });
    }
    Ok(result)
}

fn parse_parameter_schema(name: &str, value: &Value) -> Result<CatalogueProperty, ScreenError> {
    const KEYS: &[&str] = &[
        "type",
        "required",
        "default",
        "min",
        "max",
        "enum",
        "items",
        "properties",
        "additionalProperties",
        "oneOf",
        "nullable",
        "format",
        "maxLength",
        "maxItems",
        "maxProperties",
    ];
    fn validate(value: &Value, depth: usize, count: &mut usize) -> Result<(), ScreenError> {
        *count += 1;
        if depth > 16 || *count > 32768 {
            return Err(err("Parameter schema exceeds complexity limit."));
        }
        let object = value
            .as_object()
            .ok_or_else(|| err("Parameter schema must be an object."))?;
        if object.keys().any(|key| !KEYS.contains(&key.as_str())) {
            return Err(err("Parameter schema has unknown or renderer fields."));
        }
        let has_type = object.contains_key("type");
        let has_union = object.contains_key("oneOf");
        if has_type == has_union {
            return Err(err(
                "Parameter schema requires exactly one of type or oneOf.",
            ));
        }
        if let Some(kind) = object.get("type").and_then(Value::as_str) {
            if !matches!(
                kind,
                "string" | "boolean" | "integer" | "number" | "object" | "array"
            ) {
                return Err(err("Parameter schema has an unsupported type."));
            }
        } else if has_type {
            return Err(err("Parameter schema type must be a string."));
        }
        for key in ["min", "max"] {
            if let Some(number) = object.get(key).and_then(Value::as_f64) {
                if !number.is_finite() {
                    return Err(err("Parameter schema bound must be finite."));
                }
            } else if object.contains_key(key) {
                return Err(err("Parameter schema bound must be a number."));
            }
        }
        if object
            .get("min")
            .and_then(Value::as_f64)
            .zip(object.get("max").and_then(Value::as_f64))
            .is_some_and(|(min, max)| min > max)
        {
            return Err(err("Parameter schema minimum exceeds maximum."));
        }
        for key in ["maxLength", "maxItems", "maxProperties"] {
            if let Some(limit) = object.get(key).and_then(Value::as_u64) {
                let max = match key {
                    "maxLength" => 262_144,
                    "maxItems" => 4096,
                    _ => 1024,
                };
                if limit as usize > max {
                    return Err(err("Parameter schema limit exceeds hard maximum."));
                }
            } else if object.contains_key(key) {
                return Err(err(
                    "Parameter schema limit must be a non-negative integer.",
                ));
            }
        }
        if let Some(format) = object.get("format") {
            if !format.as_str().is_some_and(str::is_empty) {
                return Err(err("Parameter schema format is not supported."));
            }
        }
        if let Some(items) = object.get("items") {
            validate(items, depth + 1, count)?;
        }
        if let Some(additional) = object.get("additionalProperties") {
            validate(additional, depth + 1, count)?;
        }
        if let Some(properties) = object.get("properties") {
            let properties = properties
                .as_object()
                .ok_or_else(|| err("Parameter properties must be an object."))?;
            if properties.len() > 1024 {
                return Err(err("Parameter properties exceed hard maximum."));
            }
            for (key, child) in properties {
                if !valid_name(key) {
                    return Err(err("Invalid parameter property name."));
                }
                validate(child, depth + 1, count)?;
            }
        }
        if let Some(one_of) = object.get("oneOf") {
            let one_of = one_of
                .as_array()
                .ok_or_else(|| err("Parameter oneOf must be an array."))?;
            if !(2..=8).contains(&one_of.len()) {
                return Err(err("Parameter oneOf must contain 2 to 8 alternatives."));
            }
            for child in one_of {
                validate(child, depth + 1, count)?;
            }
        }
        Ok(())
    }
    validate(value, 1, &mut 0)?;
    let property: CatalogueProperty = serde_json::from_value(value.clone())
        .map_err(|e| err(format!("Invalid parameter '{name}': {e}")))?;
    if let Some(default) = &property.default_value {
        normalize(&format!("parameter {name} default"), default, &property)
            .map_err(|e| err(e.message))?;
    }
    Ok(property)
}

fn check_template_tree(
    node: &ScreenNode,
    depth: usize,
    ids: &mut BTreeSet<String>,
    count: &mut usize,
) -> Result<(), ScreenError> {
    *count += 1;
    if *count > MAX_NODES || depth > MAX_DEPTH {
        return Err(err("Template exceeds complexity limit."));
    }
    check_node_shape(node)?;
    if !ids.insert(node.id.clone()) {
        return Err(err(format!("Duplicate template node ID '{}'.", node.id)));
    }
    for child in &node.children {
        check_template_tree(child, depth + 1, ids, count)?;
    }
    for children in node.slots.values() {
        for child in children {
            check_template_tree(child, depth + 1, ids, count)?;
        }
    }
    Ok(())
}
fn walk_uses(
    node: &ScreenNode,
    f: &mut impl FnMut(&str) -> Result<(), ScreenError>,
) -> Result<(), ScreenError> {
    if let Some(name) = &node.use_template {
        f(name)?;
    }
    for child in &node.children {
        walk_uses(child, f)?;
    }
    for children in node.slots.values() {
        for child in children {
            walk_uses(child, f)?;
        }
    }
    Ok(())
}
fn template_rewrite(
    root: &ScreenNode,
    namespace: &str,
) -> Result<BTreeMap<String, String>, ScreenError> {
    let mut ids = BTreeMap::new();
    fn walk(node: &ScreenNode, namespace: &str, ids: &mut BTreeMap<String, String>) {
        ids.insert(node.id.clone(), namespace_id(namespace, &node.id));
        for child in &node.children {
            walk(child, namespace, ids);
        }
        for children in node.slots.values() {
            for child in children {
                walk(child, namespace, ids);
            }
        }
    }
    walk(root, namespace, &mut ids);
    ids.insert(root.id.clone(), namespace.into());
    Ok(ids)
}
fn check_node_shape(node: &ScreenNode) -> Result<(), ScreenError> {
    if !valid_id(&node.id) || node.id.starts_with("sdui-internal-") {
        return Err(err(format!("Invalid node ID '{}'.", node.id)));
    }
    if node.use_template.is_none() && node.node_type.is_empty() {
        return Err(err(format!("Node '{}' must declare type or use.", node.id)));
    }
    Ok(())
}

fn validate_condition_opt(value: Option<&Value>) -> Result<(), ScreenError> {
    fn validate(value: &Value, depth: usize, count: &mut usize) -> Result<(), ScreenError> {
        *count += 1;
        if *count > MAX_CONDITION_NODES || depth > MAX_CONDITION_DEPTH {
            return Err(err("Condition exceeds complexity limit."));
        }
        let object = value
            .as_object()
            .ok_or_else(|| err("Condition must be an object."))?;
        let op = object
            .get("op")
            .and_then(Value::as_str)
            .ok_or_else(|| err("Condition has no operator."))?;
        match op {
            "eq" | "ne" | "exists" => {
                if object
                    .keys()
                    .any(|key| key != "op" && key != "path" && key != "value")
                    || !object.contains_key("path")
                    || (op == "exists" && object.contains_key("value"))
                    || (op != "exists" && !object.contains_key("value"))
                {
                    return Err(err("Condition has invalid fields."));
                }
                binding_parts(
                    object["path"]
                        .as_str()
                        .ok_or_else(|| err("Condition path is invalid."))?,
                )?;
                if op != "exists" && !scalar(&object["value"]) {
                    return Err(err("Condition values must be scalar JSON data."));
                }
            }
            "all" | "any" | "not" => {
                if object.len() != 2 || !object.contains_key("conditions") {
                    return Err(err("Compound condition has invalid fields."));
                }
                let children = object["conditions"]
                    .as_array()
                    .ok_or_else(|| err("Condition children must be an array."))?;
                if children.is_empty()
                    || children.len() > 32
                    || (op == "not" && children.len() != 1)
                {
                    return Err(err("Condition has invalid child count."));
                }
                for child in children {
                    validate(child, depth + 1, count)?;
                }
            }
            _ => return Err(err(format!("Unknown condition operator '{op}'."))),
        }
        Ok(())
    }
    if let Some(value) = value {
        validate(value, 1, &mut 0)?;
    }
    Ok(())
}

fn condition_value(
    value: &Value,
    data: &Value,
    scope: &Scope,
    depth: usize,
    count: &mut usize,
) -> Result<bool, ScreenError> {
    *count += 1;
    if *count > MAX_CONDITION_NODES || depth > MAX_CONDITION_DEPTH {
        return Err(err("Condition exceeds complexity limit."));
    }
    let o = value
        .as_object()
        .ok_or_else(|| err("Condition must be an object."))?;
    let op = o
        .get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| err("Condition has no operator."))?;
    match op {
        "all" | "any" | "not" => {
            if o.len() != 2 || !o.contains_key("conditions") {
                return Err(err("Compound condition has invalid fields."));
            }
            let children = o["conditions"]
                .as_array()
                .ok_or_else(|| err("Condition children must be an array."))?;
            if children.is_empty() || children.len() > 32 || (op == "not" && children.len() != 1) {
                return Err(err("Condition has invalid child count."));
            }
            if op == "all" {
                for c in children {
                    if !condition_value(c, data, scope, depth + 1, count)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            } else if op == "any" {
                for c in children {
                    if condition_value(c, data, scope, depth + 1, count)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            } else {
                Ok(!condition_value(
                    &children[0],
                    data,
                    scope,
                    depth + 1,
                    count,
                )?)
            }
        }
        "eq" | "ne" | "exists" => {
            let path = o
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| err("Condition path is invalid."))?;
            if (op == "exists" && o.len() != 2)
                || (op != "exists" && (o.len() != 3 || !o.contains_key("value")))
            {
                return Err(err("Condition has invalid fields."));
            }
            let actual = lookup(path, data, scope)?;
            if op == "exists" {
                return Ok(actual.is_some());
            }
            let Some(actual) = actual else {
                return Ok(false);
            };
            let expected = &o["value"];
            if !scalar(&actual) || !scalar(expected) {
                return Err(err("Condition values must be scalar JSON data."));
            }
            let equal = actual == *expected
                || (actual.is_number() && expected.is_number() && numbers_equal(&actual, expected));
            Ok(if op == "eq" { equal } else { !equal })
        }
        _ => Err(err(format!("Unknown condition operator '{op}'."))),
    }
}

fn lookup(path: &str, data: &Value, scope: &Scope) -> Result<Option<Value>, ScreenError> {
    let (domain, parts) = binding_parts(path)?;
    let (mut current, start) = match domain.as_str() {
        "data" => (data, 0),
        "params" => {
            if parts.is_empty() {
                return Ok(Some(Value::Object(
                    scope.params.clone().into_iter().collect(),
                )));
            }
            let Some(value) = scope.params.get(&parts[0]) else {
                return Ok(None);
            };
            (value, 1)
        }
        "vars" => {
            if parts.is_empty() {
                return Ok(Some(Value::Object(
                    scope.vars.clone().into_iter().collect(),
                )));
            }
            let Some(value) = scope.vars.get(&parts[0]) else {
                return Ok(None);
            };
            (value, 1)
        }
        _ => unreachable!(),
    };
    for part in &parts[start..] {
        current = match current {
            Value::Object(object) => match object.get(part) {
                Some(value) => value,
                None => return Ok(None),
            },
            Value::Array(array) => match array.get(array_index(part)?) {
                Some(value) => value,
                None => return Ok(None),
            },
            Value::Null => return Ok(None),
            _ => {
                return Err(err(format!(
                    "Binding '{path}' does not traverse an object or array."
                )));
            }
        };
    }
    Ok(Some(current.clone()))
}
fn binding_parts(path: &str) -> Result<(String, Vec<String>), ScreenError> {
    if path.is_empty() || path.len() > 512 {
        return Err(err("Invalid binding path."));
    }
    if let Some(rest) = path.strip_prefix('/') {
        let mut parts = if rest.is_empty() {
            Vec::new()
        } else {
            rest.split('/')
                .map(unescape)
                .collect::<Result<Vec<_>, _>>()?
        };
        let domain = match parts.first().map(String::as_str) {
            Some("@data") => {
                parts.remove(0);
                "data"
            }
            Some("@params") => {
                parts.remove(0);
                "params"
            }
            Some("@vars") => {
                parts.remove(0);
                "vars"
            }
            Some(v) if v.starts_with('@') => return Err(err("Unknown binding scope.")),
            _ => "data",
        };
        if parts.len() > 32 || parts.iter().any(|p| reserved(p)) {
            return Err(err("Invalid binding path."));
        }
        Ok((domain.into(), parts))
    } else {
        if !path.split('.').all(valid_name) || path.split('.').count() > 16 {
            return Err(err("Invalid binding path."));
        }
        Ok(("data".into(), path.split('.').map(str::to_owned).collect()))
    }
}
fn pointer(value: &Value, path: &str) -> Result<Option<Value>, ScreenError> {
    if path.is_empty() {
        return Ok(Some(value.clone()));
    }
    if !path.starts_with('/') {
        return Err(err("Invalid JSON Pointer."));
    }
    let (_, parts) = binding_parts(path)?;
    let mut current = value.clone();
    for part in parts {
        match current {
            Value::Object(ref o) => match o.get(&part) {
                Some(v) => current = v.clone(),
                None => return Ok(None),
            },
            Value::Array(ref a) => match a.get(array_index(&part)?) {
                Some(v) => current = v.clone(),
                None => return Ok(None),
            },
            _ => return Err(err("Repeat key does not traverse an object or array.")),
        }
    }
    Ok(Some(current))
}
fn validate_event(
    value: Value,
    contract: &CatalogueContract,
    rewrite: &BTreeMap<String, String>,
) -> Result<Value, ScreenError> {
    let mut event = value
        .as_object()
        .cloned()
        .ok_or_else(|| err("Event must be an object."))?;
    let allowed = ["on", "action", "target", "sourceAction", "payload"];
    if event.keys().any(|key| !allowed.contains(&key.as_str())) {
        return Err(err("Event has unknown fields."));
    }
    let on = event
        .get("on")
        .and_then(Value::as_str)
        .ok_or_else(|| err("Event on is invalid."))?;
    if !["click", "change", "submit", "ely:action", "ely:change"].contains(&on)
        || !contract.events.iter().any(|e| e == on)
    {
        return Err(err(format!("Unsupported event '{on}'.")));
    }
    let action = event
        .get("action")
        .and_then(Value::as_str)
        .ok_or_else(|| err("Event action is invalid."))?;
    let target = event
        .get("target")
        .and_then(Value::as_str)
        .ok_or_else(|| err("Event target is invalid."))?;
    if !valid_registry_key(action) || !valid_id(target) {
        return Err(err("Invalid event action or target."));
    }
    if let Some(source) = event.get("sourceAction") {
        if on != "ely:action"
            || source
                .as_str()
                .is_none_or(|s| s.len() > 128 || s.contains(['\0', '\r', '\n']))
        {
            return Err(err("Invalid sourceAction."));
        }
    }
    if let Some(payload) = event.get("payload").and_then(Value::as_object) {
        if payload.len() > 32 {
            return Err(err("Too many payload fields."));
        }
        for (name, binding) in payload {
            if !valid_name(name) || reserved(name) {
                return Err(err("Invalid payload name."));
            }
            let o = binding
                .as_object()
                .ok_or_else(|| err("Invalid payload binding."))?;
            if o.len() != 2
                || !matches!(
                    o.get("type").and_then(Value::as_str),
                    Some("string" | "boolean" | "integer" | "number" | "object" | "array")
                )
                || o.get("path")
                    .and_then(Value::as_str)
                    .is_none_or(|p| p.is_empty() || binding_parts(p).is_err())
            {
                return Err(err("Invalid payload binding."));
            }
        }
    }
    if let Some(mapped) = rewrite.get(target) {
        event.insert("target".into(), Value::String(mapped.clone()));
    }
    Ok(Value::Object(event))
}
fn repeat_key(value: Value) -> Result<String, ScreenError> {
    match value {
        Value::String(s) if s.len() <= MAX_STRING_BYTES => Ok(format!("s:{s}")),
        Value::Number(n) => {
            let value = Value::Number(n);
            exact_integer(&value)
                .map(|integer| format!("n:{integer}"))
                .ok_or_else(|| err("Repeat key must be a string or integer."))
        }
        _ => Err(err("Repeat key must be a string or integer.")),
    }
}
fn json_limits(value: &Value, depth: usize) -> bool {
    if depth > 16 {
        return false;
    }
    match value {
        Value::String(s) => s.len() <= 262_144,
        Value::Array(a) => a.len() <= 4096 && a.iter().all(|v| json_limits(v, depth + 1)),
        Value::Object(o) => {
            o.len() <= 1024
                && o.iter()
                    .all(|(k, v)| k.len() <= MAX_STRING_BYTES && json_limits(v, depth + 1))
        }
        _ => true,
    }
}
fn scalar(value: &Value) -> bool {
    value.is_null() || value.is_string() || value.is_boolean() || value.is_number()
}
fn array_index(value: &str) -> Result<usize, ScreenError> {
    if value.is_empty()
        || (value.len() > 1 && value.starts_with('0'))
        || !value.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(err("Invalid array index."));
    }
    value.parse().map_err(|_| err("Invalid array index."))
}
fn unescape(part: &str) -> Result<String, ScreenError> {
    let mut out = String::new();
    let mut chars = part.chars();
    while let Some(c) = chars.next() {
        if c != '~' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('0') => out.push('~'),
            Some('1') => out.push('/'),
            _ => return Err(err("Invalid JSON Pointer escape.")),
        }
    }
    Ok(out)
}
fn valid_id(value: &str) -> bool {
    valid_registry_key(value) && value.len() <= 128
}
fn valid_registry_key(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic())
        && value.len() <= 128
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}
fn valid_name(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic())
        && value.len() <= 64
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !reserved(value)
}
fn reserved(value: &str) -> bool {
    matches!(value, "constructor" | "prototype" | "__proto__")
}
fn namespace_id(namespace: &str, local: &str) -> String {
    let joined = format!("{namespace}--{local}");
    if joined.len() <= 128 {
        joined
    } else {
        format!(
            "sdui-node-{}",
            hex(&sha256(format!("{namespace}\0{local}").as_bytes()))
        )
    }
}
fn dynamic_id(id: &str, identity: &str) -> String {
    if identity.is_empty() {
        id.into()
    } else {
        format!(
            "sdui-repeat-{}",
            hex(&sha256(format!("{id}\0{identity}").as_bytes()))
        )
    }
}
fn synthetic_id(screen: &str) -> String {
    format!("sdui-root-{}", &hex(&sha256(screen.as_bytes()))[..16])
}
fn sha256(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().into()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn err(message: impl Into<String>) -> ScreenError {
    ScreenError::new(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn node(id: &str, node_type: &str) -> ScreenNode {
        ScreenNode {
            id: id.into(),
            node_type: node_type.into(),
            props: BTreeMap::new(),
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
    fn screen(root: ScreenNode) -> Screen {
        Screen {
            version: "1".into(),
            id: "screen".into(),
            loader: None,
            templates: BTreeMap::new(),
            root,
        }
    }

    #[test]
    fn resolves_bindings_defaults_conditions_and_events() {
        let mut root = node("region", "region");
        let mut button = node("save", "button");
        button.props.insert("label".into(), json!("Save"));
        button.bindings.insert("value".into(), "/value".into());
        button.when = Some(json!({"op":"eq","path":"/enabled","value":true}));
        button.event = Some(json!({"on":"click","action":"save","target":"region"}));
        root.children.push(button);
        let result = resolve_screen(&screen(root), &json!({"value":"v","enabled":true})).unwrap();
        let button = &result.root.children[0];
        assert_eq!(button.props["value"], "v");
        assert_eq!(button.props["type"], "button");
        assert!(button.bindings.is_empty() && button.when.is_none() && button.repeat.is_none());
        assert_eq!(button.events.len(), 1);
    }

    #[test]
    fn repeat_is_keyed_and_detects_duplicates() {
        let mut root = node("region", "region");
        let mut text = node("row", "text");
        text.bindings
            .insert("text".into(), "/@vars/item/label".into());
        text.repeat = Some(json!({"items":"/items","as":"item","key":"/id"}));
        root.children.push(text);
        let one = resolve_screen(
            &screen(root.clone()),
            &json!({"items":[{"id":"a","label":"A"},{"id":"b","label":"B"}]}),
        )
        .unwrap();
        let two = resolve_screen(
            &screen(root),
            &json!({"items":[{"id":"b","label":"B"},{"id":"a","label":"A"}]}),
        )
        .unwrap();
        let ids: BTreeMap<_, _> = one
            .root
            .children
            .iter()
            .map(|n| (n.props["text"].as_str().unwrap().to_owned(), n.id.clone()))
            .collect();
        assert_eq!(ids["A"], two.root.children[1].id);
        assert!(
            resolve_screen(
                &screen(node_with_repeat()),
                &json!({"items":[{"id":"a","label":"A"},{"id":"a","label":"B"}]})
            )
            .is_err()
        );
    }

    fn node_with_repeat() -> ScreenNode {
        let mut root = node("region", "region");
        let mut text = node("row", "text");
        text.bindings
            .insert("text".into(), "/@vars/item/label".into());
        text.repeat = Some(json!({"items":"/items","as":"item","key":"/id"}));
        root.children.push(text);
        root
    }

    #[test]
    fn templates_apply_typed_parameters_and_validate_unused_cycles() {
        let mut root = node("region", "region");
        let mut use_row = node("row", "");
        use_row.use_template = Some("row".into());
        use_row
            .param_bindings
            .insert("label".into(), "/label".into());
        root.children.push(use_row);
        let mut source = screen(root);
        source.templates.insert("row".into(), json!({"params":{"label":{"type":"string","required":true}},"root":{"id":"item","type":"text","bindings":{"text":"/@params/label"}}}));
        let resolved = resolve_screen(&source, &json!({"label":"ok"})).unwrap();
        assert_eq!(resolved.root.children[0].props["text"], "ok");
        assert!(resolve_screen(&source, &json!({"label":true})).is_err());
        source
            .templates
            .insert("unused".into(), json!({"root":{"id":"x","use":"unused"}}));
        assert!(resolve_screen(&source, &json!({"label":"ok"})).is_err());
    }

    #[test]
    fn failures_are_transactional_and_empty_root_uses_stack() {
        let mut root = node("region", "region");
        let mut text = node("text", "text");
        text.bindings.insert("text".into(), "/missing".into());
        root.children.push(text);
        let original = screen(root);
        let snapshot = original.clone();
        assert!(resolve_screen(&original, &json!({})).is_err());
        assert_eq!(original, snapshot);
        let mut hidden = node("hidden", "text");
        hidden.props.insert("text".into(), json!("x"));
        hidden.when = Some(json!({"op":"exists","path":"/missing"}));
        let mut region = node("region", "region");
        region.children.push(hidden);
        let result = resolve_screen(&screen(region), &json!({})).unwrap();
        assert_eq!(result.root.node_type, "region");
        assert!(result.root.children.is_empty());
    }

    #[test]
    fn hidden_root_becomes_a_valid_synthetic_stack() {
        let mut root = node("hidden", "text");
        root.props.insert("text".into(), json!("x"));
        root.when = Some(json!({"op":"exists","path":"/missing"}));
        let result = resolve_screen(&screen(root), &json!({})).unwrap();
        assert_eq!(result.root.node_type, "basic/stack");
        assert!(result.root.children.is_empty());
    }

    #[test]
    fn nullable_parent_is_missing_for_exists_condition() {
        let mut root = node("region", "region");
        let mut text = node("hidden", "text");
        text.props.insert("text".into(), json!("x"));
        text.when = Some(json!({"op":"exists","path":"/user/name"}));
        root.children.push(text);
        let result = resolve_screen(&screen(root), &json!({"user":null})).unwrap();
        assert!(result.root.children.is_empty());
    }

    #[test]
    fn template_validation_limits_expansion() {
        let mut root = node("region", "region");
        let mut use_template = node("use-0", "");
        use_template.use_template = Some("template-0".into());
        root.children.push(use_template);
        let mut source = screen(root);
        for index in 0..10 {
            let next = index + 1;
            source.templates.insert(
                format!("template-{index}"),
                json!({"root":{"id":format!("root-{index}"),"type":"stack","children":[{"id":format!("left-{index}"),"use":format!("template-{next}")},{"id":format!("right-{index}"),"use":format!("template-{next}")}]}}),
            );
        }
        source.templates.insert(
            "template-10".into(),
            json!({"root":{"id":"leaf","type":"text","props":{"text":"x"}}}),
        );
        assert_eq!(
            resolve_screen(&source, &json!({})).unwrap_err().message,
            "Template expansion exceeds node limit."
        );
    }

    #[test]
    fn nested_template_namespace_rewrites_regions_and_event_targets() {
        let mut root = node("root", "region");
        let mut use_outer = node("outer", "");
        use_outer.use_template = Some("outer-template".into());
        root.children.push(use_outer);
        let mut source = screen(root);
        source.templates.insert("inner-template".into(), json!({"root":{"id":"inner-region","type":"region","children":[{"id":"go","type":"button","props":{"label":"Go"},"event":{"on":"click","action":"go","target":"inner-region"}}]}}));
        source.templates.insert("outer-template".into(), json!({"root":{"id":"outer-root","type":"stack","children":[{"id":"inner-use","use":"inner-template"}]}}));
        let result = resolve_screen(&source, &json!({})).unwrap();
        let region = &result.root.children[0].children[0];
        assert_eq!(region.id, "outer--inner-use");
        assert_eq!(region.children[0].events[0]["target"], "outer--inner-use");
    }

    #[test]
    fn validates_conditions_even_when_short_circuited_or_repeated_empty() {
        let mut root = node("region", "region");
        let mut text = node("bad", "text");
        text.props.insert("text".into(), json!("x"));
        text.when = Some(
            json!({"op":"all","conditions":[{"op":"exists","path":"/missing"},{"op":"unknown"}]}),
        );
        root.children.push(text.clone());
        assert!(resolve_screen(&screen(root), &json!({})).is_err());
        text.repeat = Some(json!({"items":"/items","as":"item","key":"/id"}));
        let mut root = node("region", "region");
        root.children.push(text);
        assert!(resolve_screen(&screen(root), &json!({"items":[]})).is_err());
    }

    #[test]
    fn rejects_invalid_unused_parameter_schemas() {
        let root = node("region", "region");
        let mut source = screen(root);
        source.templates.insert("unused".into(), json!({"params":{"bad":{"type":"string","target":"renderer"}},"root":{"id":"text","type":"text","props":{"text":"ok"}}}));
        assert!(resolve_screen(&source, &json!({})).is_err());
        source.templates.insert("absent-type".into(), json!({"params":{"bad":{"required":true}},"root":{"id":"other","type":"text","props":{"text":"ok"}}}));
        assert!(resolve_screen(&source, &json!({})).is_err());
    }

    #[test]
    fn synthetic_root_does_not_consume_the_resolved_node_budget() {
        let mut text = node("row", "text");
        text.bindings
            .insert("text".into(), "/@vars/item/label".into());
        text.repeat = Some(json!({"items":"/items","as":"item","key":"/id"}));
        let items: Vec<_> = (0..MAX_NODES)
            .map(|id| json!({"id":id,"label":id.to_string()}))
            .collect();
        let result = resolve_screen(&screen(text), &json!({"items":items})).unwrap();
        assert_eq!(result.root.node_type, "basic/stack");
        assert_eq!(result.root.children.len(), MAX_NODES);
        validate_screen(&result).expect("bounded synthetic root validates");
    }
}
