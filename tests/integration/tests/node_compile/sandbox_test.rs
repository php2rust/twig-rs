//! `SandboxTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `SandboxTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! The `node_compile_sandbox` set has the sandbox extension with an empty
//! policy.
//!
//! `testConstructor` checks the nodes and attributes the constructor
//! keeps.
//!
//! Upstream: twig/twig tests/Node/SandboxTest.php

use twig::node::statement::{sandbox, text};
#[test]
fn testCompile() {
    super::assert_renders_as_in_php("SandboxTest/");
}

#[test]
fn testConstructor() {
    let body = text(b"foo", 1);
    let node = sandbox(body.clone(), 1);

    super::assert_child(&node, "body", &body);
}
