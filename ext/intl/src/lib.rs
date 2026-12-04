//! PHP's intl extension's `IntlDateFormatter`, on ICU4X 2.3 (CLDR 48, the
//! CLDR of ICU 78.3, which the recorded answers come from).
//!
//! The style patterns (`IntlDateFormatter::FULL` ... `SHORT`) are ICU's,
//! recorded per locale (`data/date_patterns.tsv`); the fields of a pattern
//! are formatted with ICU4X's names (months, weekdays, eras, AM/PM, time
//! zones) and digits, and with ICU's names ICU4X has none for (flexible
//! day periods, quarters: `data/date_names.tsv`). See README.md for the
//! contract and the differences.
//!
//! Upstream: none (PHP's ext/intl)

mod date_formatter;
mod date_pattern;
mod date_patterns;
mod week;

pub use date_formatter::{Error, IntlDateFormatter};
