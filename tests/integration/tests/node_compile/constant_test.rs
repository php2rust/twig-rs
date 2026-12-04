//! `ConstantTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `ConstantTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! `testConstructor` checks the nodes and attributes the constructor
//! keeps.
//!
//! Upstream: twig/twig tests/Node/Expression/ConstantTest.php

use twig::node::expression::constant;
#[test]
fn testCompile() {
    super::assert_renders_as_in_php("ConstantTest/");
}

#[test]
fn testConstructor() {
    let node = constant("foo", 1);

    assert_eq!(super::str_attr(&node, "value"), b"foo");
}
