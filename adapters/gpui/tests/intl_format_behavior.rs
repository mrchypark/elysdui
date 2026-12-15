#[path = "../src/catalogue_ext/intl_format.rs"]
mod intl_format;

use intl_format::{
    format_locale_date, format_locale_number, format_message_date, format_message_number, is_rtl,
    validate_locale, IntlFormatError,
};

#[test]
fn formats_outside_the_builtin_locale_list_and_numbering_extensions() {
    assert_eq!(
        format_locale_number("1234567.125", "hi-IN", 2).unwrap(),
        "12,34,567.13"
    );
    assert_eq!(format_locale_number("-2.5", "en-US", 0).unwrap(), "−3");
    assert_eq!(format_locale_number("-2.5", "ar-EG", 0).unwrap(), "؜−٣");
    assert_eq!(format_message_number("-2.5", "ar-EG", 0).unwrap(), "؜-٣");
    assert_eq!(format_locale_number(" 2 ", "en-US", 2).unwrap(), "2.00");
    assert_eq!(format_locale_number(" \t", "en-US", 2).unwrap(), "0.00");
    assert_eq!(
        format_locale_number("1234567.125", "en-US-u-nu-arab", 2).unwrap(),
        "١٬٢٣٤٬٥٦٧٫١٣"
    );
    assert_eq!(
        format_message_number("-2.5", "en-US-u-nu-arab", 0).unwrap(),
        "؜-٣"
    );
    for locale in ["de-DE-u-nu-arab", "es-ES-u-nu-arab", "fr-FR-u-nu-arab"] {
        assert_eq!(
            format_locale_number("1234567.125", locale, 2).unwrap(),
            "١٬٢٣٤٬٥٦٧٫١٣",
            "{locale} must use Arabic number-system symbols"
        );
    }
    assert_eq!(
        format_locale_number("1234567.125", "hi-IN-u-nu-arab", 2).unwrap(),
        "١٢٬٣٤٬٥٦٧٫١٣",
        "the source locale's Indian grouping must remain intact"
    );
}

#[test]
fn resolves_likely_script_direction_instead_of_a_language_allowlist() {
    assert!(is_rtl("az-Arab").unwrap());
    assert!(!is_rtl("az-Latn").unwrap());
    for locale in ["dv", "sd", "ps"] {
        assert!(is_rtl(locale).unwrap(), "{locale} must resolve to RTL");
    }
    assert_eq!(is_rtl("not a locale"), Err(IntlFormatError::InvalidLocale));
}

#[test]
fn preserves_source_dates_then_uses_calendar_extensions_after_zone_conversion() {
    let instant = "2026-01-01T00:30:00Z";
    assert_eq!(
        format_locale_date(instant, "en-US", Some("UTC")).unwrap(),
        "1/1/26"
    );
    assert_eq!(
        format_locale_date(instant, "en-US", Some("America/Los_Angeles")).unwrap(),
        "12/31/25"
    );
    assert_eq!(
        format_locale_date("2024-12-31", "en-US", Some("America/Los_Angeles")).unwrap(),
        "12/30/24"
    );
    assert_eq!(
        format_locale_date("2026-04-05T12:00:00Z", "th-TH-u-ca-buddhist", Some("UTC")).unwrap(),
        "5/4/69"
    );
    assert_eq!(
        format_locale_date("2024-12-31T12:00:00Z", "th-TH-u-ca-buddhist", Some("UTC")).unwrap(),
        "31/12/67"
    );
}

#[test]
fn matches_the_node_intl_oracle_for_top_level_and_message_formats() {
    let mut mismatches = Vec::new();
    for (locale, number, tie, date, message) in [
        ("en-US", "1,234,567.13", "−3", "12/31/24", "-3 on 12/31/24"),
        (
            "en-GB",
            "1,234,567.13",
            "−3",
            "31/12/2024",
            "-3 on 31/12/2024",
        ),
        ("de-DE", "1.234.567,13", "−3", "31.12.24", "-3 on 31.12.24"),
        (
            "fr-FR",
            "1\u{202f}234\u{202f}567,13",
            "−3",
            "31/12/2024",
            "-3 on 31/12/2024",
        ),
        (
            "ja-JP",
            "1,234,567.13",
            "−3",
            "2024/12/31",
            "-3 on 2024/12/31",
        ),
        (
            "zh-CN",
            "1,234,567.13",
            "−3",
            "2024/12/31",
            "-3 on 2024/12/31",
        ),
        (
            "he-IL",
            "1,234,567.13",
            "\u{200e}−3",
            "31.12.2024",
            "\u{200e}-3 on 31.12.2024",
        ),
        ("hi-IN", "12,34,567.13", "−3", "31/12/24", "-3 on 31/12/24"),
        (
            "ar-EG",
            "١٬٢٣٤٬٥٦٧٫١٣",
            "؜−٣",
            "٣١‏/١٢‏/٢٠٢٤",
            "؜-٣ on ٣١‏/١٢‏/٢٠٢٤",
        ),
        (
            "th-TH-u-ca-buddhist",
            "1,234,567.13",
            "−3",
            "31/12/67",
            "-3 on 31/12/67",
        ),
        (
            "en-US-u-nu-arab",
            "١٬٢٣٤٬٥٦٧٫١٣",
            "؜−٣",
            "١٢/٣١/٢٤",
            "؜-٣ on ١٢/٣١/٢٤",
        ),
        ("zz-ZZ", "1,234,567.13", "−3", "12/31/24", "-3 on 12/31/24"),
    ] {
        let checks = [
            (
                "number",
                format_locale_number("1234567.125", locale, 2),
                number.to_owned(),
            ),
            (
                "negative tie",
                format_locale_number("-2.5", locale, 0),
                tie.to_owned(),
            ),
            (
                "date",
                format_locale_date("2024-12-31T12:00:00Z", locale, Some("UTC")),
                date.to_owned(),
            ),
            (
                "message",
                format_message_number("-2.5", locale, 0).and_then(|number| {
                    format_message_date("2024-12-31T12:00:00Z", locale, Some("UTC"))
                        .map(|date| format!("{number} on {date}"))
                }),
                message.to_owned(),
            ),
        ];
        for (kind, actual, expected) in checks {
            if actual.as_deref() != Ok(expected.as_str()) {
                mismatches.push(format!(
                    "{locale} {kind}: got {actual:?}, want {expected:?}"
                ));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "Node Intl oracle mismatches:\n{mismatches:#?}"
    );
}

#[test]
fn rejects_invalid_number_locale_timestamp_and_zone_inputs() {
    assert_eq!(
        format_locale_number("", "en-US", 2),
        Err(IntlFormatError::InvalidNumber)
    );
    assert_eq!(
        format_locale_number("1", "en-US", 21),
        Err(IntlFormatError::InvalidDecimals)
    );
    assert_eq!(
        format_locale_number("NaN", "en-US", 2),
        Err(IntlFormatError::InvalidNumber)
    );
    assert_eq!(
        format_locale_date("not-a-date", "en-US", Some("UTC")),
        Err(IntlFormatError::InvalidTimestamp)
    );
    assert_eq!(
        format_locale_date("2026-01-01T00:00:00Z", "en-US", Some("Mars/Olympus")),
        Err(IntlFormatError::InvalidTimeZone)
    );
    assert_eq!(
        format_locale_number("1", "not a locale", 2),
        Err(IntlFormatError::InvalidLocale)
    );
    assert_eq!(validate_locale("hi-IN-u-nu-deva"), Ok(()));
}
