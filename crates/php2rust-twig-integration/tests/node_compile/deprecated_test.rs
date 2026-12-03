//! `DeprecatedTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `DeprecatedTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! The `node_compile_deprecations` set records each deprecation after the
//! output.
//!
//! Upstream: twig/twig tests/Node/DeprecatedTest.php

#[test]
fn testCompile() {
    super::assert_renders_as_in_php("DeprecatedTest/");
}
