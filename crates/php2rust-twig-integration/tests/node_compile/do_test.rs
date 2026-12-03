//! `DoTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `DoTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! `testConstructor` checks the nodes and attributes the constructor
//! keeps.
//!
//! Upstream: twig/twig tests/Node/DoTest.php

use twig::node::expression::constant;
use twig::node::statement::do_node;
#[test]
fn testCompile() {
    super::assert_renders_as_in_php("DoTest/");
}

#[test]
fn testConstructor() {
    let expr = constant("foo", 1);
    let node = do_node(expr.clone(), 1);

    super::assert_child(&node, "expr", &expr);
}
