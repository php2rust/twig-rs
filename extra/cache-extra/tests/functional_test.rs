//! Tests/FunctionalTest.php at twig/twig 8c737079b726af72ff8ef3c595be9f6a810ea1ef.
//! Names and assertions are PHPUnit's; the templates are compiled by
//! build.rs (`FUNCTIONAL`, in the order of the tests), and their errors
//! are also compared with what PHP gave (`data/cache_extra.json`).
//!
//! Upstream: twig/cache-extra extra/cache-extra/Tests/FunctionalTest.php

use std::error::Error;

use php_value::{Key, PhpArray, PhpString, Value};
use psr_cache::Throwable;
use symfony_cache::ArrayAdapter;
use symfony_cache_contracts::CacheInterface;

use crate::generated::FUNCTIONAL;
use crate::{data, environment, text};

#[test]
fn testIsCached() {
    let Ok(templates) = FUNCTIONAL[0] else {
        panic!("the template did not compile");
    };
    let cache = ArrayAdapter::new();
    let twig = environment(templates, false, Some(cache.clone()));
    let mut context = PhpArray::new();
    context.insert(Key::Str(PhpString::from("city")), Value::from("Paris"));

    assert_eq!(twig.render(b"index", context).unwrap(), b"Paris");

    let value = cache
        .get(
            b"city;v1",
            &mut |_, _| {
                Err(Throwable::from(Box::<dyn Error + Send + Sync>::from(
                    "Key should be in the cache",
                )))
            },
            None,
            &mut PhpArray::new(),
        )
        .unwrap();
    assert_eq!(value, Value::from("Paris"));
}

/// `expectException(SyntaxError::class)` and the message, for the
/// template of test `i`; the message is also the one PHP gave.
fn assert_syntax_error(i: usize, message: &str) {
    let Err(error) = FUNCTIONAL[i] else {
        panic!("template {i} compiled");
    };
    let expected = format!(r"Twig\Error\SyntaxError: {message}");
    assert_eq!(String::from_utf8_lossy(error), expected);
    assert_eq!(text(&data()["functional"][i]["error"]), expected);
}

#[test]
fn testTtlNoArgs() {
    assert_syntax_error(
        1,
        "The \"ttl\" modifier takes exactly one argument (0 given) in \"index\" at line 1.",
    );
}

#[test]
fn testTtlTooManyArgs() {
    assert_syntax_error(
        2,
        "The \"ttl\" modifier takes exactly one argument (2 given) in \"index\" at line 1.",
    );
}

#[test]
fn testTagsNoArgs() {
    assert_syntax_error(
        3,
        "The \"tags\" modifier takes exactly one argument (0 given) in \"index\" at line 1.",
    );
}

#[test]
fn testTagsTooManyArgs() {
    assert_syntax_error(
        4,
        "The \"tags\" modifier takes exactly one argument (2 given) in \"index\" at line 1.",
    );
}
