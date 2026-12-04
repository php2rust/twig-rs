//! `NotTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `NotTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! `testConstructor` checks the nodes and attributes the constructor
//! keeps.
//!
//! Upstream: twig/twig tests/Node/Expression/Unary/NotTest.php

use twig::NodeClass;
use twig::node::expression::{constant, unary};
#[test]
fn testCompile() {
    super::assert_renders_as_in_php("NotTest/");
}

#[test]
fn testConstructor() {
    let expr = constant(1, 1);
    let node = unary(NodeClass::NotUnary, expr.clone(), 1);

    super::assert_child(&node, "node", &expr);
}
