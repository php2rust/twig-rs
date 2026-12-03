//! `GetAttrTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `GetAttrTest/` templates of the
//! `node_compile_callables*` sets of `tests/data/findings_templates.json`).
//!
//! `NodeCompileObject` (`src/node_compile.rs`) has a property, a method
//! that describes its arguments and methods that return the object, for the
//! null-safe chains. The strict cases are the
//! `node_compile_callables_strict` set.
//!
//! Upstream: twig/twig tests/Node/Expression/GetAttrTest.php

#[test]
fn testCompile() {
    super::assert_renders_as_in_php("GetAttrTest/");
}
