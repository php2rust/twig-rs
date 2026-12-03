//! `FilterTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `FilterTest/` templates of the
//! `node_compile_callables*` sets of `tests/data/findings_templates.json`).
//!
//! The filters describe the arguments they receive (`src/node_compile.rs`,
//! the recorder's `NodeCompileExtension`). In Rust a filter reads the
//! environment, context, charset and sandbox state from its `Call`; a PHP
//! static method, extension method, closure or `__callStatic` is a Rust
//! function.
//!
//! Upstream: twig/twig tests/Node/Expression/FilterTest.php

#[test]
fn testCompile() {
    super::assert_renders_as_in_php("FilterTest/");
}

#[test]
fn testCompileWithWrongNamedArgumentName() {
    super::assert_renders_as_in_php("FilterTest/wrong_named");
}

#[test]
fn testCompileWithMissingNamedArgument() {
    super::assert_renders_as_in_php("FilterTest/missing_named");
}
