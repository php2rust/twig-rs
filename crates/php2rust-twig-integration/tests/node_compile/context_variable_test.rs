//! `ContextVariableTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `ContextVariableTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! The strict cases are the `node_compile_strict` set (`strict_variables`).
//!
//! `testConstructor` checks the nodes and attributes the constructor
//! keeps.
//!
//! Upstream: twig/twig tests/Node/Expression/Variable/ContextVariableTest.php

use twig::node::expression::context_variable;
#[test]
fn testCompile() {
    super::assert_renders_as_in_php("ContextVariableTest/");
}

#[test]
fn testConstructor() {
    let node = context_variable(b"foo", 1);

    assert_eq!(super::str_attr(&node, "name"), b"foo");
}
