//! Port of `IntlExtension`'s methods: the Rust functions compiled
//! templates call for the extension's filters and functions.
//!
//! `formatDateTime()`, `formatDate()` and `formatTime()` with
//! `createDateFormatter()`, on `ext/intl`'s `IntlDateFormatter`;
//! `formatCurrency()`, `formatNumber()` and `formatNumberStyle()` with
//! `createNumberFormatter()`, on its `NumberFormatter`; the name filters
//! and functions on symfony/intl's data (the symfony-intl crate of
//! symfony-rs). `format_list` throws as it does on PHP 8.4.
//!
//! Upstream: twig/intl-extra IntlExtension.php

use std::cell::RefCell;
use std::rc::Rc;

use php_date::object as date_object;
use php_ext_intl::{Error as IntlError, IntlDateFormatter, Number, NumberFormatter};
use php_value::numeric::{self, Number as Numeric};
use php_value::{Key, PhpArray, PhpString, Thrown, Value, json};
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

/// `NUMBER_TYPES`.
const NUMBER_TYPES: [(&str, i32); 4] = [
    ("default", NumberFormatter::TYPE_DEFAULT),
    ("int32", NumberFormatter::TYPE_INT32),
    ("int64", NumberFormatter::TYPE_INT64),
    ("double", NumberFormatter::TYPE_DOUBLE),
];

/// `NUMBER_STYLES`.
const NUMBER_STYLES: [(&str, i32); 7] = [
    ("decimal", NumberFormatter::DECIMAL),
    ("currency", NumberFormatter::CURRENCY),
    ("percent", NumberFormatter::PERCENT),
    ("scientific", NumberFormatter::SCIENTIFIC),
    ("spellout", NumberFormatter::SPELLOUT),
    ("ordinal", NumberFormatter::ORDINAL),
    ("duration", NumberFormatter::DURATION),
];

/// `NUMBER_ATTRIBUTES`.
const NUMBER_ATTRIBUTES: [(&str, i32); 19] = [
    ("grouping_used", NumberFormatter::GROUPING_USED),
    (
        "decimal_always_shown",
        NumberFormatter::DECIMAL_ALWAYS_SHOWN,
    ),
    ("max_integer_digit", NumberFormatter::MAX_INTEGER_DIGITS),
    ("min_integer_digit", NumberFormatter::MIN_INTEGER_DIGITS),
    ("integer_digit", NumberFormatter::INTEGER_DIGITS),
    ("max_fraction_digit", NumberFormatter::MAX_FRACTION_DIGITS),
    ("min_fraction_digit", NumberFormatter::MIN_FRACTION_DIGITS),
    ("fraction_digit", NumberFormatter::FRACTION_DIGITS),
    ("multiplier", NumberFormatter::MULTIPLIER),
    ("grouping_size", NumberFormatter::GROUPING_SIZE),
    ("rounding_mode", NumberFormatter::ROUNDING_MODE),
    ("rounding_increment", NumberFormatter::ROUNDING_INCREMENT),
    ("format_width", NumberFormatter::FORMAT_WIDTH),
    ("padding_position", NumberFormatter::PADDING_POSITION),
    (
        "secondary_grouping_size",
        NumberFormatter::SECONDARY_GROUPING_SIZE,
    ),
    (
        "significant_digits_used",
        NumberFormatter::SIGNIFICANT_DIGITS_USED,
    ),
    (
        "min_significant_digits_used",
        NumberFormatter::MIN_SIGNIFICANT_DIGITS,
    ),
    (
        "max_significant_digits_used",
        NumberFormatter::MAX_SIGNIFICANT_DIGITS,
    ),
    ("lenient_parse", NumberFormatter::LENIENT_PARSE),
];

/// `NUMBER_ROUNDING_ATTRIBUTES`.
const NUMBER_ROUNDING_ATTRIBUTES: [(&str, i32); 7] = [
    ("ceiling", NumberFormatter::ROUND_CEILING),
    ("floor", NumberFormatter::ROUND_FLOOR),
    ("down", NumberFormatter::ROUND_DOWN),
    ("up", NumberFormatter::ROUND_UP),
    ("halfeven", NumberFormatter::ROUND_HALFEVEN),
    ("halfdown", NumberFormatter::ROUND_HALFDOWN),
    ("halfup", NumberFormatter::ROUND_HALFUP),
];

/// `NUMBER_PADDING_ATTRIBUTES`.
const NUMBER_PADDING_ATTRIBUTES: [(&str, i32); 4] = [
    ("before_prefix", NumberFormatter::PAD_BEFORE_PREFIX),
    ("after_prefix", NumberFormatter::PAD_AFTER_PREFIX),
    ("before_suffix", NumberFormatter::PAD_BEFORE_SUFFIX),
    ("after_suffix", NumberFormatter::PAD_AFTER_SUFFIX),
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
    with_extension(call, |extension| {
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
    })
}

/// Runs `f` with the environment's `IntlExtension`.
fn with_extension<T>(
    call: &Call<'_>,
    f: impl FnOnce(&IntlExtension) -> Result<T, Error>,
) -> Result<T, Error> {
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
    f(extension)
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

/// An `array` parameter.
fn array(method: &str, position: usize, name: &str, value: &Value) -> Result<PhpArray, Error> {
    match value {
        Value::Array(a) => Ok(a.clone()),
        other => Err(type_error(
            &format!("{CLASS}::{method}"),
            position,
            name,
            "array",
            other,
        )
        .into()),
    }
}

/// What an `int|float` (or, with `float`, a `float`) parameter of an
/// internal function takes in coercive mode: ints and floats, `bool` and
/// `null` (deprecated) as ints, numeric strings; a `TypeError` for
/// anything else, leading-numeric strings too.
fn int_or_float(
    function: &str,
    position: usize,
    name: &str,
    value: &Value,
    float: bool,
) -> Result<Number, Error> {
    let number = match value {
        Value::Int(i) => Some(Number::Int(*i)),
        Value::Float(f) => Some(Number::Float(*f)),
        Value::Bool(b) => Some(Number::Int(i64::from(*b))),
        Value::Null => Some(Number::Int(0)),
        Value::String(s) => numeric::numeric_value(s.as_bytes()).map(|n| match n {
            Numeric::Int(i) => Number::Int(i),
            Numeric::Float(f) => Number::Float(f),
        }),
        Value::Array(_) | Value::Object(_) | Value::Resource(_) => None,
    };
    let ty = if float { "float" } else { "int|float" };
    number.ok_or_else(|| type_error(function, position, name, ty, value).into())
}

/// The value of an attribute named by `rounding_mode` or
/// `padding_position`, `isset(self::NUMBER_*_ATTRIBUTES[$value])`.
fn named(names: &[(&str, i32)], what: &str, known_what: &str, value: &Value) -> Result<i32, Error> {
    let shown = match value {
        Value::Array(_) | Value::Object(_) => {
            return Err(Thrown::new(
                "TypeError",
                format!(
                    "Cannot access offset of type {} in isset or empty",
                    value.debug_type()
                ),
                0,
            )
            .into());
        }
        other => php::string(other).map_or_else(String::new, |s| text(&s)),
    };
    if let Value::String(_) = value
        && let Some((_, v)) = names.iter().find(|(n, _)| *n == shown)
    {
        return Ok(*v);
    }
    Err(Error::runtime(
        format!(
            "The number formatter {what} \"{shown}\" does not exist, known {known_what} are: \"{}\".",
            known(names)
        ),
        -1,
        None,
    ))
}

/// `createNumberFormatter($locale, $style, $attrs)`, without a
/// prototype: the formatter from the extension's cache, with the
/// attributes set.
fn create_number_formatter(
    call: &Call<'_>,
    locale: Option<String>,
    style: &str,
    mut attrs: PhpArray,
) -> Result<Rc<RefCell<NumberFormatter>>, Error> {
    let Some(&(_, style_value)) = NUMBER_STYLES.iter().find(|(n, _)| *n == style) else {
        return Err(Error::runtime(
            format!(
                "The style \"{style}\" does not exist, known styles are: \"{}\".",
                known(&NUMBER_STYLES)
            ),
            -1,
            None,
        ));
    };
    let locale = locale.unwrap_or_else(php_intl::Locale::get_default);
    attrs.ksort();
    let json = json::encode(&Value::Array(attrs.clone()), 0, 512)
        .ok()
        .and_then(|e| e.json)
        .unwrap_or_default();
    let key = format!("{locale}|{style}|{json}|[]|[]");
    let formatter = with_extension(call, |extension| {
        extension.number_formatter(&key, || {
            NumberFormatter::new(Some(&locale), style_value).map_err(intl_error)
        })
    })?;
    for (name, value) in attrs.iter() {
        let name = match name {
            Key::Int(i) => i.to_string(),
            Key::Str(s) => text(s.as_bytes()),
        };
        let Some(&(_, attribute)) = NUMBER_ATTRIBUTES.iter().find(|(n, _)| *n == name) else {
            return Err(Error::runtime(
                format!(
                    "The number formatter attribute \"{name}\" does not exist, known attributes are: \"{}\".",
                    known(&NUMBER_ATTRIBUTES)
                ),
                -1,
                None,
            ));
        };
        let value = match name.as_str() {
            "rounding_mode" => Number::Int(i64::from(named(
                &NUMBER_ROUNDING_ATTRIBUTES,
                "rounding mode",
                "modes",
                value,
            )?)),
            "padding_position" => Number::Int(i64::from(named(
                &NUMBER_PADDING_ATTRIBUTES,
                "padding position",
                "positions",
                value,
            )?)),
            _ => int_or_float("NumberFormatter::setAttribute", 2, "value", value, false)?,
        };
        formatter
            .borrow_mut()
            .set_attribute(attribute, value)
            .map_err(intl_error)?;
    }
    Ok(formatter)
}

/// The `format_currency` filter: `formatCurrency($amount, $currency,
/// $attrs, $locale)`.
///
/// # Errors
///
/// A `TypeError` for an argument of the wrong type, the unknown style and
/// attribute `RuntimeError`s, what `NumberFormatter` throws, and
/// "Unable to format the given number as a currency." for a currency
/// that is not three letters.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature compiled templates call"
)]
pub fn format_currency(call: &Call<'_>, arguments: Vec<Value>) -> R {
    let m = "formatCurrency";
    let currency = string(m, 2, "currency", &argument(&arguments, 1))?;
    let attrs = array(m, 3, "attrs", &argument_or_array(&arguments, 2))?;
    let locale = nullable_string(m, 4, "locale", &argument(&arguments, 3))?;
    let formatter = create_number_formatter(call, locale, "currency", attrs)?;
    let amount = match int_or_float(
        "NumberFormatter::formatCurrency",
        1,
        "amount",
        &argument(&arguments, 0),
        true,
    )? {
        #[expect(clippy::cast_precision_loss, reason = "PHP's int to float coercion")]
        Number::Int(i) => i as f64,
        Number::Float(f) => f,
    };
    match formatter
        .borrow()
        .format_currency(amount, &currency)
        .map_err(intl_error)?
    {
        Some(out) => Ok(Value::String(PhpString::from(out))),
        None => Err(Error::runtime(
            "Unable to format the given number as a currency.",
            -1,
            None,
        )),
    }
}

/// `formatNumber($number, $attrs, $style, $type, $locale)`.
fn number(
    call: &Call<'_>,
    value: &Value,
    attrs: PhpArray,
    style: &str,
    ty: &str,
    locale: Option<String>,
) -> R {
    let Some(&(_, type_value)) = NUMBER_TYPES.iter().find(|(n, _)| *n == ty) else {
        return Err(Error::runtime(
            format!(
                "The type \"{ty}\" does not exist, known types are: \"{}\".",
                known(&NUMBER_TYPES)
            ),
            -1,
            None,
        ));
    };
    let formatter = create_number_formatter(call, locale, style, attrs)?;
    let number = int_or_float("NumberFormatter::format", 1, "num", value, false)?;
    match formatter
        .borrow()
        .format(number, type_value)
        .map_err(intl_error)?
    {
        Some(out) => Ok(Value::String(PhpString::from(out))),
        None => Err(Error::runtime(
            "Unable to format the given number.",
            -1,
            None,
        )),
    }
}

/// The `format_number` filter.
///
/// # Errors
///
/// A `TypeError` for an argument of the wrong type, the unknown type,
/// style and attribute `RuntimeError`s, what `NumberFormatter` throws.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature compiled templates call"
)]
pub fn format_number(call: &Call<'_>, arguments: Vec<Value>) -> R {
    let m = "formatNumber";
    let attrs = array(m, 2, "attrs", &argument_or_array(&arguments, 1))?;
    let style = string(m, 3, "style", &argument_or(&arguments, 2, "decimal"))?;
    let ty = string(m, 4, "type", &argument_or(&arguments, 3, "default"))?;
    let locale = nullable_string(m, 5, "locale", &argument(&arguments, 4))?;
    number(call, &argument(&arguments, 0), attrs, &style, &ty, locale)
}

/// The `format_*_number` filters: `formatNumberStyle($style, $number,
/// $attrs, $type, $locale)`.
///
/// # Errors
///
/// As [`format_number`].
#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature compiled templates call"
)]
pub fn format_number_style(call: &Call<'_>, arguments: Vec<Value>) -> R {
    let m = "formatNumberStyle";
    let style = string(m, 1, "style", &argument(&arguments, 0))?;
    let attrs = array(m, 3, "attrs", &argument_or_array(&arguments, 2))?;
    let ty = string(m, 4, "type", &argument_or(&arguments, 3, "default"))?;
    let locale = nullable_string(m, 5, "locale", &argument(&arguments, 4))?;
    number(call, &argument(&arguments, 1), attrs, &style, &ty, locale)
}

/// An `array $attrs = []` argument.
fn argument_or_array(arguments: &[Value], i: usize) -> Value {
    arguments
        .get(i)
        .cloned()
        .unwrap_or_else(|| Value::Array(PhpArray::new()))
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

/// What symfony/intl threw besides a `MissingResourceException`, as a
/// `RuntimeError`: PHP's exception, or what symfony-intl refuses (the
/// `en_US_POSIX` collation).
fn intl_names_error(e: &symfony_intl::Error) -> Error {
    let message = match e {
        symfony_intl::Error::Unsupported(m) => format!("{m}: not supported by this port"),
        e => e.message().to_owned(),
    };
    Error::runtime(message, -1, None)
}

/// `getCountryName()` and the other name filters: `''` for `null`, the
/// name in `$locale`, the code itself when symfony/intl has no name.
fn name(
    method: &str,
    parameter: &str,
    arguments: &[Value],
    get: fn(&str, Option<&str>) -> Result<String, symfony_intl::Error>,
) -> R {
    let Some(code) = nullable_string(method, 1, parameter, &argument(arguments, 0))? else {
        return Ok(Value::String(PhpString::from("")));
    };
    let locale = nullable_string(method, 2, "locale", &argument(arguments, 1))?;
    match get(&code, locale.as_deref()) {
        Ok(name) => Ok(Value::String(PhpString::from(name))),
        Err(e) if e.is_missing_resource() => Ok(Value::String(PhpString::from(code))),
        Err(e) => Err(intl_names_error(&e)),
    }
}

/// `getLanguageNames()` and the other name functions: the names in
/// `$locale`, `[]` when symfony/intl has none.
fn names(
    method: &str,
    arguments: &[Value],
    get: fn(Option<&str>) -> Result<PhpArray, symfony_intl::Error>,
) -> R {
    let locale = nullable_string(method, 1, "locale", &argument(arguments, 0))?;
    match get(locale.as_deref()) {
        Ok(names) => Ok(Value::Array(names)),
        Err(e) if e.is_missing_resource() => Ok(Value::Array(PhpArray::new())),
        Err(e) => Err(intl_names_error(&e)),
    }
}

macro_rules! name_filters {
    ($($f:ident, $name:literal, $method:literal, $parameter:literal, $get:path;)*) => {$(
        #[doc = concat!("The `", $name, "` filter: `", $method, "()`.")]
        ///
        /// # Errors
        ///
        /// A `TypeError` for an argument that is not a string or `null`.
        pub fn $f(_call: &Call<'_>, arguments: Vec<Value>) -> R {
            name($method, $parameter, &arguments, $get)
        }
    )*};
}

name_filters! {
    country_name, "country_name", "getCountryName", "country", symfony_intl::Countries::get_name;
    currency_name, "currency_name", "getCurrencyName", "currency", symfony_intl::Currencies::get_name;
    currency_symbol, "currency_symbol", "getCurrencySymbol", "currency", symfony_intl::Currencies::get_symbol;
    language_name, "language_name", "getLanguageName", "language", symfony_intl::Languages::get_name;
    locale_name, "locale_name", "getLocaleName", "data", symfony_intl::Locales::get_name;
    timezone_name, "timezone_name", "getTimezoneName", "timezone", symfony_intl::Timezones::get_name;
}

macro_rules! name_functions {
    ($($f:ident, $name:literal, $method:literal, $get:path;)*) => {$(
        #[doc = concat!("The `", $name, "` function: `", $method, "()`.")]
        ///
        /// # Errors
        ///
        /// A `TypeError` for a locale that is not a string or `null`.
        pub fn $f(_call: &Call<'_>, arguments: Vec<Value>) -> R {
            names($method, &arguments, $get)
        }
    )*};
}

name_functions! {
    language_names, "language_names", "getLanguageNames", symfony_intl::Languages::get_names;
    script_names, "script_names", "getScriptNames", symfony_intl::Scripts::get_names;
    country_names, "country_names", "getCountryNames", symfony_intl::Countries::get_names;
    locale_names, "locale_names", "getLocaleNames", symfony_intl::Locales::get_names;
    currency_names, "currency_names", "getCurrencyNames", symfony_intl::Currencies::get_names;
    timezone_names, "timezone_names", "getTimezoneNames", symfony_intl::Timezones::get_names;
}

/// The `country_timezones` function: `getCountryTimezones()`, `[]` for a
/// country symfony/intl does not know.
///
/// # Errors
///
/// A `TypeError` for a country that is not a string.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature compiled templates call"
)]
pub fn country_timezones(_call: &Call<'_>, arguments: Vec<Value>) -> R {
    let country = string(
        "getCountryTimezones",
        1,
        "country",
        &argument(arguments.as_slice(), 0),
    )?;
    match symfony_intl::Timezones::for_country_code(&country) {
        Ok(zones) => Ok(Value::Array(PhpArray::list(
            zones.into_iter().map(|z| Value::String(PhpString::from(z))),
        ))),
        Err(e) if e.is_missing_resource() => Ok(Value::Array(PhpArray::new())),
        Err(e) => Err(intl_names_error(&e)),
    }
}
