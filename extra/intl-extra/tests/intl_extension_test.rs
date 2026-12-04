//! `IntlExtensionTest` of twig/intl-extra v3.30.0: the bounded formatter
//! caches. The prototype tests wait for the constructor's prototypes
//! (parity/twig/intl-extra.tsv).
//!
//! Upstream: twig/intl-extra Tests/IntlExtensionTest.php

use php_value::PhpArray;
use twig_intl_extra::IntlExtension;
use twig_intl_extra::extension::{EXTENSION, MAX_CACHED_FORMATTERS};

use crate::generated::TEMPLATES;
use crate::{data, environment, text};

/// `testDateFormatterCacheIsBounded`: 250 patterns through
/// `formatDateTime()` (the recorded template); at most 100 formatters
/// are kept, and the last one still formats.
#[test]
fn testDateFormatterCacheIsBounded() {
    let data = data();
    let cases = data["templates"].as_array().unwrap();
    let i = cases
        .iter()
        .position(|c| text(&c["template"]).starts_with("{% for i in 0..249 %}{{ '2019"))
        .unwrap();
    let env = environment(TEMPLATES[i].unwrap());
    let out = env.render(b"index.twig", PhpArray::new()).unwrap();
    assert!(String::from_utf8_lossy(&out).ends_with("2019-08-07-249 "));
    let extension = env.extension(EXTENSION).unwrap();
    let extension = extension
        .as_any()
        .and_then(|a| a.downcast_ref::<IntlExtension>())
        .unwrap();
    assert!(extension.cached_date_formatters() <= MAX_CACHED_FORMATTERS);
    assert_eq!(100, extension.cached_date_formatters());
}

/// `testNumberFormatterCacheIsBounded`: 250 multipliers through
/// `formatNumber()` (the recorded template); at most 100 formatters are
/// kept, more than one.
#[test]
fn testNumberFormatterCacheIsBounded() {
    let data = data();
    let cases = data["templates"].as_array().unwrap();
    let i = cases
        .iter()
        .position(|c| text(&c["template"]).starts_with("{% for i in 0..249 %}{{ 1|format_number"))
        .unwrap();
    let env = environment(TEMPLATES[i].unwrap());
    let out = env.render(b"index.twig", PhpArray::new()).unwrap();
    assert!(String::from_utf8_lossy(&out).ends_with(" 249 250 "));
    let extension = env.extension(EXTENSION).unwrap();
    let extension = extension
        .as_any()
        .and_then(|a| a.downcast_ref::<IntlExtension>())
        .unwrap();
    assert!(extension.cached_number_formatters() <= MAX_CACHED_FORMATTERS);
    assert!(extension.cached_number_formatters() > 1);
}
