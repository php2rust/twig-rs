//! `TextTest::testCompile` at twig/twig
//! 8c737079b726af72ff8ef3c595be9f6a810ea1ef. PHP compares the PHP source
//! each provider node compiles to; here templates that build the same
//! nodes render as real Twig renders them (the `TextTest/` templates of the
//! `node_compile*` sets of `tests/data/findings_templates.json`).
//!
//! `testConstructor` checks the nodes and attributes the constructor
//! keeps.
//!
//! Upstream: twig/twig tests/Node/TextTest.php

use twig::node::statement::text;
#[test]
fn testCompile() {
    super::assert_renders_as_in_php("TextTest/");
}

#[test]
fn testConstructor() {
    let node = text(b"foo", 1);

    assert_eq!(super::str_attr(&node, "data"), b"foo");
}

/// `getIsBlankData()`: each text, alone and after a UTF-8 BOM.
#[test]
fn testIsBlank() {
    for blank in [&b" "[..], b"\t", b"\n", b"\n\t\n   "] {
        assert!(text(blank, 1).is_blank(), "{blank:?}");
        let with_bom = [&b"\xEF\xBB\xBF"[..], blank].concat();
        assert!(text(&with_bom, 1).is_blank(), "{with_bom:?}");
    }
}
