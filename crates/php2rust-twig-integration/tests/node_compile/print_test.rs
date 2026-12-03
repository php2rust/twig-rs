//! `PrintTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `PrintTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! Case 4 (a method call that yields, `is_generator`) has no template
//! syntax: the findings visitor marks the printed expression of
//! `PrintTest/4`, in PHP and in Rust.
//!
//! Upstream: twig/twig tests/Node/PrintTest.php

#[test]
fn testCompile() {
    super::assert_renders_as_in_php("PrintTest/");
}
