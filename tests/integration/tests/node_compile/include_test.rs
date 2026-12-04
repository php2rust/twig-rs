//! `IncludeTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `IncludeTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! `testConstructor` checks the nodes and attributes the constructor
//! keeps.
//!
//! Upstream: twig/twig tests/Node/IncludeTest.php

use twig::node::expression::{array, constant};
use twig::node::statement::include;
#[test]
fn testCompile() {
    super::assert_renders_as_in_php("IncludeTest/");
}

#[test]
fn testConstructor() {
    let expr = constant("foo.twig", 1);
    let node = include(expr.clone(), None, false, false, 1);

    assert!(!node.has_node("variables"));
    super::assert_child(&node, "expr", &expr);
    assert!(!super::bool_attr(&node, "only"));

    let vars = array(vec![constant("foo", 1), constant(true, 1)], 1);
    let node = include(expr, Some(vars.clone()), true, false, 1);
    super::assert_child(&node, "variables", &vars);
    assert!(super::bool_attr(&node, "only"));
}
