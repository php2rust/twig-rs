//! `TestTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `TestTest/` templates of the
//! `node_compile_callables*` sets of `tests/data/findings_templates.json`).
//!
//! The tests log the arguments they receive; `nc_test_log()` prints the
//! log.
//!
//! Upstream: twig/twig tests/Node/Expression/TestTest.php

#[test]
fn testCompile() {
    super::assert_renders_as_in_php("TestTest/");
}
