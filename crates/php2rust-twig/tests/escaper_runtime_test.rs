//! Runtime/EscaperRuntimeTest.php: the custom-escaper cases (T057; the
//! other escaper tests are Phase 5). Names and assertions are PHPUnit's;
//! data-provider rows are written out as cases of one test.
//!
//! Upstream: twig/twig tests/Runtime/EscaperRuntimeTest.php

use php_value::Value;
use twig::Error;
use twig::runtime::escaper::EscaperRuntime;

/// `Twig\Tests\Runtime\escaper($string, $charset)`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the signature of a custom escaper"
)]
fn escaper(string: &[u8], charset: &[u8]) -> Result<Vec<u8>, Error> {
    Ok([string, b"**", charset].concat())
}

#[test]
fn testCustomEscaper() {
    let cases: [(&str, Value, &str, Option<&[u8]>); 3] = [
        (
            "foo**ISO-8859-1",
            Value::from("foo"),
            "foo",
            Some(b"ISO-8859-1"),
        ),
        ("**ISO-8859-1", Value::Null, "foo", Some(b"ISO-8859-1")),
        ("42**UTF-8", Value::Int(42), "foo", None),
    ];
    for (expected, string, strategy, charset) in cases {
        let mut escaper_runtime = EscaperRuntime::new(b"UTF-8");
        escaper_runtime.set_escaper(b"foo", escaper);
        let escaped = escaper_runtime
            .escape(&string, strategy.as_bytes(), charset, false)
            .unwrap();
        assert_eq!(escaped, Value::from(expected), "{string:?}");
    }
}
