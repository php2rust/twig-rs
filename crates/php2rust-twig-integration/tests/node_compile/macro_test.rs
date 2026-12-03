//! `MacroTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `MacroTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! PHP's `use_yield = false` case is the `node_compile_no_yield` set: the
//! Rust port always collects output, so both cases render the same way.
//!
//! Upstream: twig/twig tests/Node/MacroTest.php

#[test]
fn testCompile() {
    super::assert_renders_as_in_php("MacroTest/");
}
