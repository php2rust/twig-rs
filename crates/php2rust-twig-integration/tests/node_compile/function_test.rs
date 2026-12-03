//! `FunctionTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `FunctionTest/` templates of the
//! `node_compile_callables*` sets of `tests/data/findings_templates.json`).
//!
//! The functions describe the arguments they receive
//! (`src/node_compile.rs`, the recorder's `NodeCompileExtension`). Injected
//! values come from the `Call` in Rust.
//!
//! Upstream: twig/twig tests/Node/Expression/FunctionTest.php

#[test]
fn testCompile() {
    super::assert_renders_as_in_php("FunctionTest/");
}
