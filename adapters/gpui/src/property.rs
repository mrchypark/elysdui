//! Recursive semantic property normalization shared by screen resolution and validation.
use crate::catalogue::{CatalogueError, CatalogueProperty};
use serde_json::{Value, json};

pub(crate) fn normalize(
    path: &str,
    value: &Value,
    property: &CatalogueProperty,
) -> Result<Value, CatalogueError> {
    normalize_at(path, value, property, 1, &mut 0)
}

fn normalize_at(
    path: &str,
    value: &Value,
    property: &CatalogueProperty,
    depth: usize,
    work: &mut usize,
) -> Result<Value, CatalogueError> {
    *work += 1;
    let error = |message: &str| CatalogueError::new(format!("{path}: {message}"));
    if depth > 16 || *work > 32768 {
        return Err(error("Property complexity limit exceeded."));
    }
    if value.is_null() {
        return if property.nullable {
            Ok(Value::Null)
        } else {
            Err(error("Null is not allowed."))
        };
    }
    if !property.one_of.is_empty() {
        let mut result = None;
        for alternative in &property.one_of {
            if let Ok(candidate) = normalize_at(path, value, alternative, depth, work) {
                if result.is_some() {
                    return Err(error("Value matches multiple oneOf schemas."));
                }
                result = Some(candidate);
            }
        }
        return result.ok_or_else(|| error("Value does not match a oneOf schema."));
    }
    match property.value_type.as_deref() {
        Some("string") => {
            let Some(text) = value.as_str() else {
                return Err(error("Expected string."));
            };
            if text.len()
                > property
                    .max_length
                    .filter(|n| *n != 0)
                    .unwrap_or(16384)
                    .min(262144)
            {
                return Err(error("String exceeds byte limit."));
            }
            if !property.enum_values.is_empty()
                && !property.enum_values.iter().any(|item| item == text)
            {
                return Err(error("String is outside the declared enum."));
            }
            if matches!(
                property.format.as_deref(),
                Some("field-name" | "identifier" | "action")
            ) {
                let mut chars = text.chars();
                if text.len() > 128
                    || !chars.next().is_some_and(|c| c.is_ascii_alphabetic())
                    || !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
                {
                    return Err(error("Invalid identifier."));
                }
            }
            Ok(value.clone())
        }
        Some("boolean") if value.is_boolean() => Ok(value.clone()),
        Some("integer") => {
            let integer =
                exact_integer(value).ok_or_else(|| error("Expected exact platform integer."))?;
            if property
                .min
                .is_some_and(|min| integer_cmp(integer, min).is_lt())
                || property
                    .max
                    .is_some_and(|max| integer_cmp(integer, max).is_gt())
            {
                return Err(error("Integer is outside declared bounds."));
            }
            Ok(json!(integer))
        }
        Some("number") => {
            let Some(number) = value.as_f64().filter(|number| number.is_finite()) else {
                return Err(error("Expected finite number."));
            };
            if property.min.is_some_and(|min| number < min)
                || property.max.is_some_and(|max| number > max)
            {
                return Err(error("Number is outside declared bounds."));
            }
            Ok(json!(number))
        }
        Some("array") => {
            let Some(items) = value.as_array() else {
                return Err(error("Expected array."));
            };
            if items.len()
                > property
                    .max_items
                    .filter(|n| *n != 0)
                    .unwrap_or(1000)
                    .min(4096)
            {
                return Err(error("Array exceeds item limit."));
            }
            let Some(item_schema) = property.items.as_deref() else {
                return if items.is_empty() {
                    Ok(json!([]))
                } else {
                    Err(error("Array items require a schema."))
                };
            };
            let mut result = Vec::with_capacity(items.len());
            for (index, item) in items.iter().enumerate() {
                result.push(normalize_at(
                    &format!("{path}[{index}]"),
                    item,
                    item_schema,
                    depth + 1,
                    work,
                )?);
            }
            Ok(Value::Array(result))
        }
        Some("object") => {
            let Some(object) = value.as_object() else {
                return Err(error("Expected object."));
            };
            let limit = property
                .max_properties
                .filter(|n| *n != 0)
                .unwrap_or(128)
                .min(1024);
            if object.len() > limit {
                return Err(error("Object exceeds member limit."));
            }
            let mut result = serde_json::Map::new();
            for (key, child) in object {
                if matches!(
                    key.to_ascii_lowercase().as_str(),
                    "constructor" | "prototype" | "__proto__"
                ) {
                    return Err(error("Reserved object member."));
                }
                let Some(schema) = property
                    .properties
                    .get(key)
                    .or(property.additional_properties.as_deref())
                else {
                    return Err(error("Unknown object member."));
                };
                result.insert(
                    key.clone(),
                    normalize_at(&format!("{path}.{key}"), child, schema, depth + 1, work)?,
                );
            }
            for (key, schema) in &property.properties {
                if result.contains_key(key) {
                    continue;
                }
                if let Some(default) = &schema.default_value {
                    result.insert(
                        key.clone(),
                        normalize_at(&format!("{path}.{key}"), default, schema, depth + 1, work)?,
                    );
                } else if schema.required {
                    return Err(error("Missing required object member."));
                }
            }
            if result.len() > limit {
                return Err(error("Defaults exceed object member limit."));
            }
            Ok(Value::Object(result))
        }
        _ => Err(error("Value does not match its declared type.")),
    }
}

fn integer_cmp(integer: i64, bound: f64) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    if bound >= 9223372036854775808.0 {
        return Ordering::Less;
    }
    if bound < -9223372036854775808.0 {
        return Ordering::Greater;
    }
    integer.cmp(&(bound as i64)).then_with(|| {
        if bound.fract() > 0.0 {
            Ordering::Less
        } else if bound.fract() < 0.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    })
}

fn decimal(value: &Value) -> Option<(bool, String, i32)> {
    if !value.is_number() {
        return None;
    }
    let raw = value.to_string();
    let (negative, raw) = raw
        .strip_prefix('-')
        .map_or((false, raw.as_str()), |rest| (true, rest));
    let (mantissa, exponent) =
        raw.split_once(['e', 'E'])
            .map_or(Some((raw, 0)), |(mantissa, exponent)| {
                exponent
                    .parse::<i32>()
                    .ok()
                    .map(|exponent| (mantissa, exponent))
            })?;
    if !(-308..=308).contains(&exponent) {
        return None;
    }
    let fractional = mantissa
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let mut digits = digits.trim_start_matches('0').to_owned();
    if digits.is_empty() {
        return Some((false, "0".into(), 0));
    }
    let mut scale = exponent.checked_sub(i32::try_from(fractional).ok()?)?;
    while digits.ends_with('0') {
        digits.pop();
        scale += 1;
    }
    Some((negative, digits, scale))
}

pub(crate) fn exact_integer(value: &Value) -> Option<i64> {
    let (negative, mut digits, scale) = decimal(value)?;
    if scale < 0 || digits.len() + scale as usize > 19 {
        return None;
    }
    digits.extend(std::iter::repeat_n('0', scale as usize));
    if negative {
        digits.insert(0, '-');
    }
    digits.parse().ok()
}

pub(crate) fn numbers_equal(left: &Value, right: &Value) -> bool {
    decimal(left)
        .zip(decimal(right))
        .is_some_and(|(left, right)| left == right)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn schema(value: Value) -> CatalogueProperty {
        serde_json::from_value(value).unwrap()
    }
    #[test]
    fn integer_precision_and_numeric_equality_match_decimal_json() {
        let exact: Value = serde_json::from_str("1000000000000000001.0").unwrap();
        assert_eq!(exact_integer(&exact), Some(1000000000000000001));
        assert!(numbers_equal(
            &json!(3),
            &serde_json::from_str("3.0").unwrap()
        ));
        assert!(!numbers_equal(
            &json!(9007199254740992i64),
            &json!(9007199254740993i64)
        ));
        let property = schema(json!({"type":"integer","max":9007199254740992.0}));
        assert!(normalize("x", &json!(9007199254740993i64), &property).is_err());
    }

    #[test]
    fn normalizes_nested_defaults_and_integer_numbers() {
        let property = schema(
            json!({"type":"object","properties":{"count":{"type":"integer","default":3},"label":{"type":"string","required":true}}}),
        );
        assert_eq!(
            normalize("x", &json!({"label":"ok"}), &property).unwrap(),
            json!({"label":"ok","count":3})
        );
        assert_eq!(
            normalize("x", &json!(3.0), &schema(json!({"type":"integer"}))).unwrap(),
            json!(3)
        );
    }
    #[test]
    fn rejects_ambiguous_unions_null_bounds_and_unknown_members() {
        assert!(
            normalize(
                "x",
                &json!(1),
                &schema(json!({"oneOf":[{"type":"integer"},{"type":"number"}]}))
            )
            .is_err()
        );
        assert!(normalize("x", &Value::Null, &schema(json!({"type":"string"}))).is_err());
        assert!(normalize("x", &json!(4), &schema(json!({"type":"integer","max":3}))).is_err());
        assert!(
            normalize(
                "x",
                &json!({"unexpected":true}),
                &schema(json!({"type":"object"}))
            )
            .is_err()
        );
    }
}
