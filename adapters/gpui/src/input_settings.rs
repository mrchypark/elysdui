//! SDUI input-property mapping for GPUI's native text-input traits.

use gpui::{Autocapitalize, TextInputAction, TextInputConfiguration};
#[cfg(any(target_os = "ios", target_os = "android"))]
use gpui::{KeyboardType, SoftKeyboardPolicy, TextInputContentType};
#[cfg(any(target_os = "ios", target_os = "android"))]
use serde_json::Value;

use crate::dashboard::ScreenNode;

/// Maps only SDUI properties that have a `TextInputConfiguration` equivalent.
///
/// On mobile, `inputMode` takes precedence over `type` for the keyboard and
/// secure-entry fields. The mobile vendor also receives semantic keyboard and
/// autocomplete hints; desktop uses its existing configuration surface.
pub(crate) fn configuration(node: &ScreenNode) -> TextInputConfiguration {
    let props = &node.props;
    #[cfg(any(target_os = "ios", target_os = "android"))]
    let canonical = crate::catalogue::canonical_component_type(
        &node.node_type,
        crate::catalogue::CatalogueRegistry::global().get(&node.node_type),
    );
    #[cfg(any(target_os = "ios", target_os = "android"))]
    let input_mode = props.get("inputMode").and_then(serde_json::Value::as_str);
    #[cfg(any(target_os = "ios", target_os = "android"))]
    let input_type = props.get("type").and_then(serde_json::Value::as_str);
    #[cfg(any(target_os = "ios", target_os = "android"))]
    let keyboard_type = input_mode
        .and_then(input_mode_keyboard_type)
        .or_else(|| keyboard_type(input_type))
        .or_else(|| canonical_keyboard_type(&canonical));

    TextInputConfiguration {
        #[cfg(any(target_os = "ios", target_os = "android"))]
        read_only: props.get("readonly").and_then(Value::as_bool).unwrap_or(false),
        #[cfg(any(target_os = "ios", target_os = "android"))]
        soft_keyboard: (input_mode == Some("none"))
            .then_some(SoftKeyboardPolicy::Suppress)
            .unwrap_or_default(),
        #[cfg(any(target_os = "ios", target_os = "android"))]
        content_type: autocomplete_content_type(props.get("autocomplete").and_then(Value::as_str))
            .or_else(|| input_type_content_type(input_type))
            .or_else(|| canonical_content_type(&canonical))
            .unwrap_or_default(),
        autocorrect: props
            .get("autocorrect")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|value| value.eq_ignore_ascii_case("on")),
        autocapitalize: props
            .get("autocapitalize")
            .and_then(serde_json::Value::as_str)
            .and_then(autocapitalize)
            .unwrap_or_default(),
        suggestions: props
            .get("spellcheck")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        input_action: props
            .get("enterKeyHint")
            .and_then(serde_json::Value::as_str)
            .and_then(input_action)
            .unwrap_or_default(),
        #[cfg(any(target_os = "ios", target_os = "android"))]
        keyboard_type: keyboard_type.unwrap_or_default(),
        #[cfg(any(target_os = "ios", target_os = "android"))]
        secure: input_type == Some("password")
            || canonical == "forms/PasswordInput"
            || node.node_type == "basic/password-input",
        ..TextInputConfiguration::default()
    }
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn keyboard_type(value: Option<&str>) -> Option<KeyboardType> {
    match value? {
        "email" => Some(KeyboardType::EmailAddress),
        "tel" => Some(KeyboardType::Phone),
        "number" | "numeric" => Some(KeyboardType::NumberPad),
        "decimal" => Some(KeyboardType::Decimal),
        "url" => Some(KeyboardType::URL),
        _ => None,
    }
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn input_mode_keyboard_type(value: &str) -> Option<KeyboardType> {
    match value {
        "none" | "text" | "search" => Some(KeyboardType::Default),
        _ => keyboard_type(Some(value)),
    }
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn autocomplete_content_type(value: Option<&str>) -> Option<TextInputContentType> {
    let token = value?.split_ascii_whitespace().last()?;
    Some(match token {
        "off" => TextInputContentType::None,
        "name" => TextInputContentType::Name,
        "honorific-prefix" => TextInputContentType::NamePrefix,
        "given-name" => TextInputContentType::GivenName,
        "additional-name" => TextInputContentType::MiddleName,
        "family-name" => TextInputContentType::FamilyName,
        "honorific-suffix" => TextInputContentType::NameSuffix,
        "nickname" => TextInputContentType::Nickname,
        "organization-title" => TextInputContentType::JobTitle,
        "organization" => TextInputContentType::OrganizationName,
        "street-address" => TextInputContentType::StreetAddress,
        "address-line1" => TextInputContentType::AddressLine1,
        "address-line2" => TextInputContentType::AddressLine2,
        "address-level2" => TextInputContentType::AddressCity,
        "address-level1" => TextInputContentType::AddressState,
        "country-name" => TextInputContentType::CountryName,
        "postal-code" => TextInputContentType::PostalCode,
        "tel" => TextInputContentType::TelephoneNumber,
        "email" => TextInputContentType::EmailAddress,
        "url" => TextInputContentType::Url,
        "cc-number" => TextInputContentType::CreditCardNumber,
        "username" => TextInputContentType::Username,
        "current-password" => TextInputContentType::Password,
        "new-password" => TextInputContentType::NewPassword,
        "one-time-code" => TextInputContentType::OneTimeCode,
        _ => return None,
    })
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn input_type_content_type(value: Option<&str>) -> Option<TextInputContentType> {
    Some(match value? {
        "email" => TextInputContentType::EmailAddress,
        "tel" => TextInputContentType::TelephoneNumber,
        "url" => TextInputContentType::Url,
        "password" => TextInputContentType::Password,
        _ => return None,
    })
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn canonical_content_type(kind: &str) -> Option<TextInputContentType> {
    input_type_content_type(Some(match kind {
        "forms/EmailInput" => "email",
        "forms/UrlInput" => "url",
        "forms/PhoneInput" => "tel",
        "forms/PasswordInput" | "basic/password-input" => "password",
        _ => return None,
    }))
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn canonical_keyboard_type(node_type: &str) -> Option<KeyboardType> {
    match node_type {
        "forms/EmailInput" => Some(KeyboardType::EmailAddress),
        "forms/UrlInput" => Some(KeyboardType::URL),
        "forms/PhoneInput" => Some(KeyboardType::Phone),
        "forms/NumberInput" => Some(KeyboardType::NumberPad),
        "forms/SearchInput" | "forms/PasswordInput" => Some(KeyboardType::Default),
        _ => None,
    }
}

fn autocapitalize(value: &str) -> Option<Autocapitalize> {
    match value {
        "none" => Some(Autocapitalize::None),
        "words" => Some(Autocapitalize::Words),
        "sentences" => Some(Autocapitalize::Sentences),
        "characters" => Some(Autocapitalize::Characters),
        _ => None,
    }
}

fn input_action(value: &str) -> Option<TextInputAction> {
    match value {
        "enter" => Some(TextInputAction::Enter),
        "done" => Some(TextInputAction::Done),
        "go" => Some(TextInputAction::Go),
        "next" => Some(TextInputAction::Next),
        "previous" => Some(TextInputAction::Previous),
        "search" => Some(TextInputAction::Search),
        "send" => Some(TextInputAction::Send),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn node(props: serde_json::Value) -> ScreenNode {
        node_type("forms/Input", props)
    }

    fn node_type(node_type: &str, props: serde_json::Value) -> ScreenNode {
        serde_json::from_value(json!({"id":"input","type":node_type,"props":props}))
            .expect("valid test node")
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    #[test]
    fn maps_each_supported_trait() {
        let config = configuration(&node(json!({
            "type":"password",
            "inputMode":"decimal",
            "autocorrect":"on",
            "autocapitalize":"sentences",
            "spellcheck":true,
            "enterKeyHint":"send"
        })));
        assert_eq!(config.keyboard_type, KeyboardType::Decimal);
        assert!(config.secure);
        assert!(config.autocorrect);
        assert_eq!(config.autocapitalize, Autocapitalize::Sentences);
        assert!(config.suggestions);
        assert_eq!(config.input_action, TextInputAction::Send);
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    #[test]
    fn input_mode_overrides_type_and_unknown_values_preserve_defaults() {
        let overridden = configuration(&node(json!({"type":"email","inputMode":"tel"})));
        assert_eq!(overridden.keyboard_type, KeyboardType::Phone);

        let defaults = configuration(&node(json!({
            "type":"search",
            "inputMode":"search",
            "autocorrect":"off",
            "autocapitalize":"on",
            "spellcheck":false,
            "enterKeyHint":"return",
            "autocomplete":"email"
        })));
        assert_eq!(defaults.keyboard_type, KeyboardType::Default);
        assert_eq!(defaults.content_type, TextInputContentType::EmailAddress);
        assert_eq!(defaults.soft_keyboard, SoftKeyboardPolicy::Automatic);
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    #[test]
    fn maps_type_fallbacks_and_all_declared_actions_and_capitalization_values() {
        for (value, expected) in [
            ("email", KeyboardType::EmailAddress),
            ("tel", KeyboardType::Phone),
            ("number", KeyboardType::NumberPad),
            ("url", KeyboardType::URL),
        ] {
            assert_eq!(
                configuration(&node(json!({"type":value}))).keyboard_type,
                expected
            );
        }
        for (value, expected) in [
            ("none", KeyboardType::Default),
            ("text", KeyboardType::Default),
            ("search", KeyboardType::Default),
            ("email", KeyboardType::EmailAddress),
            ("tel", KeyboardType::Phone),
            ("numeric", KeyboardType::NumberPad),
            ("decimal", KeyboardType::Decimal),
            ("url", KeyboardType::URL),
        ] {
            assert_eq!(
                configuration(&node(json!({"inputMode":value}))).keyboard_type,
                expected
            );
        }
        for (value, expected) in [
            ("none", Autocapitalize::None),
            ("words", Autocapitalize::Words),
            ("sentences", Autocapitalize::Sentences),
            ("characters", Autocapitalize::Characters),
        ] {
            assert_eq!(
                configuration(&node(json!({"autocapitalize":value}))).autocapitalize,
                expected
            );
        }
        for (value, expected) in [
            ("enter", TextInputAction::Enter),
            ("done", TextInputAction::Done),
            ("go", TextInputAction::Go),
            ("next", TextInputAction::Next),
            ("previous", TextInputAction::Previous),
            ("search", TextInputAction::Search),
            ("send", TextInputAction::Send),
        ] {
            assert_eq!(
                configuration(&node(json!({"enterKeyHint":value}))).input_action,
                expected
            );
        }
    }

    #[test]
    fn maps_common_text_assistance_traits_on_all_targets() {
        let config = configuration(&node(json!({
            "autocorrect":"on",
            "autocapitalize":"sentences",
            "spellcheck":true,
            "enterKeyHint":"send"
        })));
        assert!(config.autocorrect);
        assert_eq!(config.autocapitalize, Autocapitalize::Sentences);
        assert!(config.suggestions);
        assert_eq!(config.input_action, TextInputAction::Send);
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    #[test]
    fn maps_autocomplete_and_input_mode_hints_on_all_targets() {
        let suppressed = configuration(&node(json!({
            "inputMode":"none",
            "autocomplete":"section-login username"
        })));
        assert_eq!(suppressed.soft_keyboard, SoftKeyboardPolicy::Suppress);
        assert_eq!(suppressed.content_type, TextInputContentType::Username);

        let fallback = configuration(&node(json!({"type":"password"})));
        assert_eq!(fallback.content_type, TextInputContentType::Password);
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    #[test]
    fn canonical_controls_infer_keyboard_and_password_security() {
        for (node_type, expected) in [
            ("forms/EmailInput", KeyboardType::EmailAddress),
            ("forms/UrlInput", KeyboardType::URL),
            ("forms/PhoneInput", KeyboardType::Phone),
            ("forms/NumberInput", KeyboardType::NumberPad),
            ("forms/SearchInput", KeyboardType::Default),
            ("forms/PasswordInput", KeyboardType::Default),
        ] {
            assert_eq!(
                configuration(&node_type(node_type, json!({}))).keyboard_type,
                expected
            );
        }
        assert!(configuration(&node_type("forms/PasswordInput", json!({}))).secure);
        assert!(configuration(&node(json!({"type":"password"}))).secure);
    }
}
