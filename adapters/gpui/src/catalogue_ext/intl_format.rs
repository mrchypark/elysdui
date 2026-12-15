//! Locale formatting shared by native catalogue renderers.

use std::fmt;

use fixed_decimal::{Decimal, FloatPrecision, SignedRoundingMode, UnsignedRoundingMode};
use icu_calendar::{AnyCalendarKind, Date};
use icu_datetime::{
    DateTimeFormatter, DateTimeFormatterPreferences, fieldsets::YMD, options::YearStyle,
};
use icu_decimal::{DecimalFormatter, DecimalFormatterPreferences, options::GroupingStrategy};
use icu_locale::{Locale, LocaleDirectionality, LocaleExpander};
use jiff::{Timestamp, tz::TimeZone};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntlFormatError {
    InvalidLocale,
    InvalidNumber,
    InvalidDecimals,
    InvalidTimestamp,
    InvalidTimeZone,
    Data,
}

impl fmt::Display for IntlFormatError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidLocale => "Invalid locale.",
            Self::InvalidNumber => "Invalid number.",
            Self::InvalidDecimals => "Invalid decimal count.",
            Self::InvalidTimestamp => "Invalid timestamp.",
            Self::InvalidTimeZone => "Invalid time zone.",
            Self::Data => "Locale data is unavailable.",
        })
    }
}

impl std::error::Error for IntlFormatError {}

fn locale(tag: &str) -> Result<Locale, IntlFormatError> {
    tag.parse().map_err(|_| IntlFormatError::InvalidLocale)
}

/// Resolves a well-formed locale through CLDR likely-subtags. ICU has no data
/// for an unknown language; the browser's locale matcher then uses its default
/// locale. Ely's default is en-US. Unicode preferences remain in effect.
fn resolved_locale(tag: &str) -> Result<Locale, IntlFormatError> {
    let mut locale = locale(tag)?;
    let extensions = locale.extensions.clone();
    LocaleExpander::new_extended().maximize(&mut locale.id);
    if locale.id.script.is_some() {
        return Ok(locale);
    }

    let mut fallback: Locale = "en-US"
        .parse()
        .map_err(|_| IntlFormatError::InvalidLocale)?;
    fallback.extensions = extensions;
    Ok(fallback)
}

pub fn validate_locale(tag: &str) -> Result<(), IntlFormatError> {
    locale(tag).map(|_| ())
}

/// Returns the likely script direction for a well-formed locale identifier.
pub fn is_rtl(tag: &str) -> Result<bool, IntlFormatError> {
    let locale = locale(tag)?;
    Ok(LocaleDirectionality::new_extended().is_right_to_left(&locale.id))
}

fn decimal(raw: &str, decimals: i64) -> Result<Decimal, IntlFormatError> {
    if raw.is_empty() || !(0..=20).contains(&decimals) {
        return Err(if raw.is_empty() {
            IntlFormatError::InvalidNumber
        } else {
            IntlFormatError::InvalidDecimals
        });
    }
    let number = if raw.trim().is_empty() {
        0.0
    } else {
        raw.trim()
            .parse::<f64>()
            .ok()
            .filter(|number| number.is_finite())
            .ok_or(IntlFormatError::InvalidNumber)?
    };
    let mut decimal = Decimal::try_from_f64(number, FloatPrecision::RoundTrip)
        .map_err(|_| IntlFormatError::InvalidNumber)?;
    let position = -(decimals as i16);
    decimal.round_with_mode(
        position,
        SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfExpand),
    );
    decimal.pad_end(position);
    Ok(decimal)
}

fn format_number(
    raw: &str,
    locale_tag: &str,
    decimals: i64,
    unicode_minus: bool,
) -> Result<String, IntlFormatError> {
    let decimal = decimal(raw, decimals)?;
    let locale = resolved_locale(locale_tag)?;
    let preferences = DecimalFormatterPreferences::from_locale_strict(&locale)
        .map_err(|_| IntlFormatError::InvalidLocale)?;
    let formatter = DecimalFormatter::try_new(preferences, Default::default())
        .map_err(|_| IntlFormatError::Data)?;
    let formatted = apply_numbering_system_symbols(
        formatter.format(&decimal).to_string(),
        preferences.numbering_system.as_deref(),
        &formatter,
    )?;
    Ok(if unicode_minus {
        formatted.replace('-', "\u{2212}")
    } else {
        formatted
    })
}

struct DecimalSymbols {
    group: String,
    decimal: String,
    negative_prefix: String,
}

fn without_arabic_digits(value: String) -> String {
    value
        .chars()
        .filter(|character| !('\u{0660}'..='\u{0669}').contains(character))
        .collect()
}

fn decimal_symbols(formatter: &DecimalFormatter) -> Result<DecimalSymbols, IntlFormatError> {
    let group = without_arabic_digits(formatter.format(&decimal("10000", 0)?).to_string());
    let decimal_probe = without_arabic_digits(formatter.format(&decimal("1.1", 1)?).to_string());
    let negative = formatter.format(&decimal("-1", 0)?).to_string();
    let negative_prefix = negative
        .split_once('-')
        .map_or_else(String::new, |(prefix, _)| prefix.to_owned());
    Ok(DecimalSymbols {
        group,
        decimal: decimal_probe,
        negative_prefix,
    })
}

fn arabic_decimal_symbols() -> Result<DecimalSymbols, IntlFormatError> {
    let locale = resolved_locale("ar-EG-u-nu-arab")?;
    let preferences = DecimalFormatterPreferences::from_locale_strict(&locale)
        .map_err(|_| IntlFormatError::InvalidLocale)?;
    let formatter = DecimalFormatter::try_new(preferences, Default::default())
        .map_err(|_| IntlFormatError::Data)?;
    decimal_symbols(&formatter)
}

/// ICU4X deliberately falls back to the locale's symbols if a requested
/// numbering-system/locale pair lacks symbol data. ECMA-402 applies the
/// number-system symbols while retaining the matched locale's grouping pattern.
fn apply_numbering_system_symbols(
    formatted: String,
    numbering_system: Option<&icu_locale::subtags::Subtag>,
    formatter: &DecimalFormatter,
) -> Result<String, IntlFormatError> {
    if numbering_system.is_none_or(|system| system.as_str() != "arab") {
        return Ok(formatted);
    }
    let source = decimal_symbols(formatter)?;
    let target = arabic_decimal_symbols()?;
    let formatted = formatted
        .replace(&source.group, &target.group)
        .replace(&source.decimal, &target.decimal);
    if formatted.starts_with('-') && !target.negative_prefix.is_empty() {
        Ok(format!("{}{formatted}", target.negative_prefix))
    } else {
        Ok(formatted)
    }
}

/// Formats a finite decimal with the exact fraction count used by the Go Intl oracle.
pub fn format_locale_number(
    raw: &str,
    locale_tag: &str,
    decimals: i64,
) -> Result<String, IntlFormatError> {
    format_number(raw, locale_tag, decimals, true)
}

/// Formats a numeric message argument without the top-level Unicode-minus replacement.
pub fn format_message_number(
    raw: &str,
    locale_tag: &str,
    decimals: i64,
) -> Result<String, IntlFormatError> {
    format_number(raw, locale_tag, decimals, false)
}

fn explicit_date(locale: &str, year: i16, month: i8, day: i8) -> Option<String> {
    let (year, month, day) = (i32::from(year), i32::from(month), i32::from(day));
    Some(match locale {
        "en-US" => format!("{month}/{day}/{:02}", year.rem_euclid(100)),
        "en-GB" | "fr-FR" => format!("{day:02}/{month:02}/{year:04}"),
        "de-DE" => format!("{day:02}.{month:02}.{:02}", year.rem_euclid(100)),
        "ja-JP" => format!("{year:04}/{month:02}/{day:02}"),
        "zh-CN" => format!("{year:04}/{month}/{day}"),
        "he-IL" => format!("{day}.{month}.{year:04}"),
        _ => return None,
    })
}

/// Formats a timestamp's local civil date, preserving Ely's seven source patterns.
fn local_date(
    raw: &str,
    locale_tag: &str,
    time_zone: Option<&str>,
) -> Result<(Locale, jiff::civil::Date), IntlFormatError> {
    let locale = resolved_locale(locale_tag)?;
    let timestamp = raw
        .parse::<Timestamp>()
        .or_else(|_| {
            raw.parse::<jiff::civil::Date>()?
                .to_zoned(TimeZone::UTC)
                .map(|zoned| zoned.timestamp())
        })
        .map_err(|_| IntlFormatError::InvalidTimestamp)?;
    let zone = match time_zone.unwrap_or("UTC") {
        "UTC" => TimeZone::UTC,
        name => TimeZone::get(name).map_err(|_| IntlFormatError::InvalidTimeZone)?,
    };
    Ok((locale, timestamp.to_zoned(zone).date()))
}

fn short_date(locale: Locale, date: jiff::civil::Date) -> Result<String, IntlFormatError> {
    let date = Date::try_new_iso(date.year().into(), date.month() as u8, date.day() as u8)
        .map_err(|_| IntlFormatError::InvalidTimestamp)?;
    let preferences = DateTimeFormatterPreferences::from_locale_strict(&locale)
        .map_err(|_| IntlFormatError::InvalidLocale)?;
    let formatter =
        DateTimeFormatter::try_new(preferences, YMD::short().with_year_style(YearStyle::NoEra))
            .map_err(|_| IntlFormatError::Data)?;
    let formatted = formatter.format(&date).to_string();
    apply_cldr_short_year_width(
        locale,
        formatter.calendar().kind(),
        date.year().extended_year(),
        formatted,
    )
}

/// Pinned from CLDR 49 `th` Buddhist `dateFormats/short`: `d/M/yy`.
/// ICU4X's public semantic-skeleton API has no ECMA `dateStyle` preset; it
/// selects `y` for this case. The rule changes only the rendered year field.
fn cldr_short_year_width(locale: &Locale, calendar: AnyCalendarKind) -> Option<i16> {
    (locale.id.language.as_str() == "th" && calendar == AnyCalendarKind::Buddhist).then_some(2)
}

fn format_date_year(value: i32, width: i16, locale: &Locale) -> Result<String, IntlFormatError> {
    let mut decimal = Decimal::from(value);
    decimal.pad_start(width);
    let preferences = DecimalFormatterPreferences::from_locale_strict(locale)
        .map_err(|_| IntlFormatError::InvalidLocale)?;
    let formatter = DecimalFormatter::try_new(preferences, GroupingStrategy::Never.into())
        .map_err(|_| IntlFormatError::Data)?;
    Ok(formatter.format(&decimal).to_string())
}

fn apply_cldr_short_year_width(
    locale: Locale,
    calendar: AnyCalendarKind,
    iso_year: i32,
    formatted: String,
) -> Result<String, IntlFormatError> {
    let Some(width) = cldr_short_year_width(&locale, calendar) else {
        return Ok(formatted);
    };
    let full_year = iso_year + 543;
    let full = format_date_year(full_year, 1, &locale)?;
    let short = format_date_year(full_year.rem_euclid(100), width, &locale)?;
    Ok(formatted.replacen(&full, &short, 1))
}

/// Formats a timestamp's local civil date, preserving Ely's seven source patterns.
pub fn format_locale_date(
    raw: &str,
    locale_tag: &str,
    time_zone: Option<&str>,
) -> Result<String, IntlFormatError> {
    let (locale, date) = local_date(raw, locale_tag, time_zone)?;
    if let Some(formatted) = explicit_date(locale_tag, date.year(), date.month(), date.day()) {
        return Ok(formatted);
    }
    short_date(locale, date)
}

/// Formats a date message argument with ICU's genuine short-date preset.
pub fn format_message_date(
    raw: &str,
    locale_tag: &str,
    time_zone: Option<&str>,
) -> Result<String, IntlFormatError> {
    let (locale, date) = local_date(raw, locale_tag, time_zone)?;
    short_date(locale, date)
}
