//! `AutoEscapeTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `AutoEscapeTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! `testConstructor` checks the nodes and attributes the constructor
//! keeps.
//!
//! Upstream: twig/twig tests/Node/AutoEscapeTest.php

use twig::node::statement::{auto_escape, text};
use twig::{Attr, Node};
#[test]
fn testCompile() {
    super::assert_renders_as_in_php("AutoEscapeTest/");
}

#[test]
fn testConstructor() {
    let body = Node::list(vec![text(b"foo", 1)], 0);
    let node = auto_escape(Attr::Bool(true), body.clone(), 1);

    super::assert_child(&node, "body", &body);
    assert!(super::bool_attr(&node, "value"));
}
