//! Port of `IntlExtension`'s methods: the Rust functions compiled
//! templates call for the extension's filters and functions.
//!
//! `formatDateTime()`, `formatDate()` and `formatTime()` with
//! `createDateFormatter()`, on `ext/intl`'s `IntlDateFormatter`. The name
//! filters and functions and the number formatters throw: they wait for
//! symfony/intl's data and `NumberFormatter` (README, "Known
//! differences"). `format_list` throws as it does on PHP 8.4.
//!
//! Upstream: twig/intl-extra IntlExtension.php

use std::rc::Rc;

use php_date::object as date_object;
use php_ext_intl::{Error as IntlError, IntlDateFormatter};
use php_value::{PhpString, Value};
use twig::Error;
use twig::runtime::{Call, R, core};

use crate::extension::{EXTENSION, IntlExtension};
use crate::php::{self, type_error};

const CLASS: &str = "Twig\\Extra\\Intl\\IntlExtension";

/// `availableDateFormats()`: with the `RELATIVE_*` types, which PHP 8
/// defines.
const DATE_FORMATS: [(&str, i32); 9] = [
    ("none", IntlDateFormatter::NONE),
    ("short", IntlDateFormatter::SHORT),
    ("medium", IntlDateFormatter::MEDIUM),
    ("long", IntlDateFormatter::LONG),
    ("full", IntlDateFormatter::FULL),
    ("relative_short", IntlDateFormatter::RELATIVE_SHORT),
    ("relative_medium", IntlDateFormatter::RELATIVE_MEDIUM),
    ("relative_long", IntlDateFormatter::RELATIVE_LONG),
    ("relative_full", IntlDateFormatter::RELATIVE_FULL),
];

/// `TIME_FORMATS`.
const TIME_FORMATS: [(&str, i32); 5] = [
    ("none", IntlDateFormatter::NONE),
    ("short", IntlDateFormatter::SHORT),
    ("medium", IntlDateFormatter::MEDIUM),
    ("long", IntlDateFormatter::LONG),
    ("full", IntlDateFormatter::FULL),
];

fn argument(arguments: &[Value], i: usize) -> Value {
    arguments.get(i).cloned().unwrap_or(Value::Null)
}

/// An argument a template left out: its default.
fn argument_or(arguments: &[Value], i: usize, default: &str) -> Value {
    arguments
        .get(i)
        .cloned()
        .unwrap_or_else(|| Value::String(PhpString::from(default)))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A `?string` parameter of `formatDateTime()` and friends (`position`
/// counts `$env`, as PHP's message does).
fn nullable_string(
    method: &str,
    position: usize,
    name: &str,
    value: &Value,
) -> Result<Option<String>, Error> {
    match value {
        Value::Null => Ok(None),
        other => php::string(other).map(|s| Some(text(&s))).ok_or_else(|| {
            type_error(
                &format!("{CLASS}::{method}"),
                position,
                name,
                "?string",
                other,
            )
            .into()
        }),
    }
}

/// A `string` parameter.
fn string(method: &str, position: usize, name: &str, value: &Value) -> Result<String, Error> {
    php::string(value).map(|s| text(&s)).ok_or_else(|| {
        type_error(
            &format!("{CLASS}::{method}"),
            position,
            name,
            "string",
            value,
        )
        .into()
    })
}

/// `"a", "b", "c"`: the known names, as upstream's messages list them.
fn known(names: &[(&str, i32)]) -> String {
    names
        .iter()
        .map(|(n, _)| *n)
        .collect::<Vec<_>>()
        .join("\", \"")
}

/// What `IntlDateFormatter` throws, as the exception PHP throws; a case
/// this port does not handle as a `RuntimeError` saying so.
fn intl_error(e: IntlError) -> Error {
    match e {
        IntlError::IntlException(m) => Error::exception("IntlException", m),
        IntlError::ValueError(m) => Error::exception("ValueError", m),
        IntlError::Unsupported(_) => Error::runtime(
            format!("{e} (php2rust-twig-intl-extra, README.md \"Known differences\")"),
            -1,
            None,
        ),
    }
}

/// The ICU zone `IntlDateFormatter` gets for a `DateTimeZone`: its name,
/// `GMT+hh:mm` for an offset (`+hh:mm`), as ext/intl converts one.
fn icu_zone(name: &str) -> String {
    if name.starts_with('+') || name.starts_with('-') {
        format!("GMT{name}")
    } else {
        name.to_owned()
    }
}

/// The arguments of `formatDateTime()` after the date.
struct Formats {
    date_format: Option<String>,
    time_format: Option<String>,
    pattern: String,
    timezone: Value,
    calendar: Option<String>,
    locale: Option<String>,
}

/// `formatDateTime($env, $date, $dateFormat, $timeFormat, $pattern,
/// $timezone, $calendar, $locale)`.
fn format(call: &Call<'_>, date: &Value, f: Formats) -> R {
    // `$env->getExtension(CoreExtension::class)->convertDate($date, $timezone)`:
    // the formatter's zone is then the date's (`$timezone`, when given,
    // is the zone convertDate() set).
    let converted = core::convert_date(call, vec![date.clone(), f.timezone.clone()])?;
    let Some(date) = date_object::date_of(&converted) else {
        return Err(Error::runtime("Unable to format the given date.", -1, None));
    };
    let zone = icu_zone(&date.get_timezone().get_name());
    let formatter = create_date_formatter(call, f, &zone)?;
    match formatter.format_datetime(&date) {
        Ok(out) => Ok(Value::String(PhpString::from(out))),
        Err(e @ IntlError::Unsupported(_)) => Err(intl_error(e)),
        Err(_) => Err(Error::runtime("Unable to format the given date.", -1, None)),
    }
}

/// `createDateFormatter($locale, $dateFormat, $timeFormat, $pattern,
/// $timezone, $calendar)`, without a prototype: the formatter from the
/// extension's cache.
fn create_date_formatter(
    call: &Call<'_>,
    f: Formats,
    zone: &str,
) -> Result<Rc<IntlDateFormatter>, Error> {
    let lookup = |names: &[(&str, i32)], name: &Option<String>| {
        name.as_ref()
            .map(|n| names.iter().find(|(k, _)| k == n).map(|(_, v)| *v))
    };
    let date_type = match lookup(&DATE_FORMATS, &f.date_format) {
        Some(None) => {
            return Err(Error::runtime(
                format!(
                    "The date format \"{}\" does not exist, known formats are: \"{}\".",
                    f.date_format.unwrap_or_default(),
                    known(&DATE_FORMATS)
                ),
                -1,
                None,
            ));
        }
        Some(Some(v)) => v,
        None => IntlDateFormatter::MEDIUM,
    };
    let time_type = match lookup(&TIME_FORMATS, &f.time_format) {
        Some(None) => {
            return Err(Error::runtime(
                format!(
                    "The time format \"{}\" does not exist, known formats are: \"{}\".",
                    f.time_format.unwrap_or_default(),
                    known(&TIME_FORMATS)
                ),
                -1,
                None,
            ));
        }
        Some(Some(v)) => v,
        None => IntlDateFormatter::MEDIUM,
    };
    let locale = match f.locale {
        Some(l) => l,
        None => php_intl::Locale::get_default(),
    };
    let calendar = match f.calendar.as_deref() {
        None | Some("gregorian") => IntlDateFormatter::GREGORIAN,
        Some(_) => IntlDateFormatter::TRADITIONAL,
    };
    let key = format!(
        "{locale}|{date_type}|{time_type}|{zone}|{calendar}|{}",
        f.pattern
    );
    let extension = call.env.extension(EXTENSION)?;
    let Some(extension) = extension
        .as_any()
        .and_then(|a| a.downcast_ref::<IntlExtension>())
    else {
        return Err(Error::runtime(
            "The intl extension is not registered.",
            -1,
            None,
        ));
    };
    extension.date_formatter(&key, || {
        IntlDateFormatter::new(
            Some(&locale),
            date_type,
            time_type,
            Some(zone),
            Some(calendar),
            Some(&f.pattern),
        )
        .map_err(intl_error)
    })
}

/// The `format_datetime` filter.
///
/// # Errors
///
/// A `TypeError` for an argument of the wrong type, what `convertDate()`
/// throws, the unknown format `RuntimeError`s, what `IntlDateFormatter`
/// throws.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature compiled templates call"
)]
pub fn format_datetime(call: &Call<'_>, arguments: Vec<Value>) -> R {
    let m = "formatDateTime";
    let formats = Formats {
        date_format: nullable_string(m, 3, "dateFormat", &argument(&arguments, 1))?,
        time_format: nullable_string(m, 4, "timeFormat", &argument(&arguments, 2))?,
        pattern: string(m, 5, "pattern", &argument_or(&arguments, 3, ""))?,
        timezone: argument(&arguments, 4),
        calendar: nullable_string(m, 7, "calendar", &argument(&arguments, 5))?,
        locale: nullable_string(m, 8, "locale", &argument(&arguments, 6))?,
    };
    format(call, &argument(&arguments, 0), formats)
}

/// The `format_date` filter: `formatDateTime()` with the time type
/// `none`.
///
/// # Errors
///
/// As [`format_datetime`].
#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature compiled templates call"
)]
pub fn format_date(call: &Call<'_>, arguments: Vec<Value>) -> R {
    let m = "formatDate";
    let formats = Formats {
        date_format: nullable_string(m, 3, "dateFormat", &argument(&arguments, 1))?,
        time_format: Some("none".to_owned()),
        pattern: string(m, 4, "pattern", &argument_or(&arguments, 2, ""))?,
        timezone: argument(&arguments, 3),
        calendar: nullable_string(m, 6, "calendar", &argument(&arguments, 4))?,
        locale: nullable_string(m, 7, "locale", &argument(&arguments, 5))?,
    };
    format(call, &argument(&arguments, 0), formats)
}

/// The `format_time` filter: `formatDateTime()` with the date type
/// `none`.
///
/// # Errors
///
/// As [`format_datetime`].
#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature compiled templates call"
)]
pub fn format_time(call: &Call<'_>, arguments: Vec<Value>) -> R {
    let m = "formatTime";
    let formats = Formats {
        date_format: Some("none".to_owned()),
        time_format: nullable_string(m, 3, "timeFormat", &argument(&arguments, 1))?,
        pattern: string(m, 4, "pattern", &argument_or(&arguments, 2, ""))?,
        timezone: argument(&arguments, 3),
        calendar: nullable_string(m, 6, "calendar", &argument(&arguments, 4))?,
        locale: nullable_string(m, 7, "locale", &argument(&arguments, 5))?,
    };
    format(call, &argument(&arguments, 0), formats)
}

/// The `format_list` filter: PHP 8.4 has no `IntlListFormatter`, and
/// upstream throws.
///
/// # Errors
///
/// Always, upstream's `RuntimeError`.
pub fn format_list(_call: &Call<'_>, _arguments: Vec<Value>) -> R {
    Err(Error::runtime(
        "The \"format_list\" filter requires the \"IntlListFormatter\" class, which is available since PHP 8.5.",
        -1,
        None,
    ))
}

fn not_yet(kind: &str, name: &str, needs: &str) -> Error {
    Error::runtime(
        format!(
            "The \"{name}\" {kind} is not available yet: it needs {needs}, which php2rust-twig-intl-extra does not port yet (README.md \"Known differences\")."
        ),
        -1,
        None,
    )
}

macro_rules! not_yet {
    ($($f:ident, $kind:literal, $name:literal, $needs:literal;)*) => {$(
        #[doc = concat!("The `", $name, "` ", $kind, ": not available yet (README.md \"Known differences\").")]
        ///
        /// # Errors
        ///
        /// Always.
        pub fn $f(_call: &Call<'_>, _arguments: Vec<Value>) -> R {
            Err(not_yet($kind, $name, $needs))
        }
    )*};
}

not_yet! {
    country_name, "filter", "country_name", "symfony/intl's region names";
    currency_name, "filter", "currency_name", "symfony/intl's currency names";
    currency_symbol, "filter", "currency_symbol", "symfony/intl's currency symbols";
    language_name, "filter", "language_name", "symfony/intl's language names";
    locale_name, "filter", "locale_name", "symfony/intl's locale names";
    timezone_name, "filter", "timezone_name", "symfony/intl's time zone names";
    format_currency, "filter", "format_currency", "NumberFormatter";
    format_number, "filter", "format_number", "NumberFormatter";
    format_number_style, "filter", "format_*_number", "NumberFormatter";
    country_timezones, "function", "country_timezones", "symfony/intl's time zones";
    language_names, "function", "language_names", "symfony/intl's language names";
    script_names, "function", "script_names", "symfony/intl's script names";
    country_names, "function", "country_names", "symfony/intl's region names";
    locale_names, "function", "locale_names", "symfony/intl's locale names";
    currency_names, "function", "currency_names", "symfony/intl's currency names";
    timezone_names, "function", "timezone_names", "symfony/intl's time zone names";
}
