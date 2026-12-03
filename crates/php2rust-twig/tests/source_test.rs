//! SourceTest.php at twig/twig 8c737079b726af72ff8ef3c595be9f6a810ea1ef.
//! Names and assertions are PHPUnit's. The offset is a `usize`, so the
//! last assertion (`getColumn(-1)` is null) cannot be written: a negative
//! offset does not type-check.
//!
//! Upstream: twig/twig tests/SourceTest.php

use twig::Source;

#[test]
fn testGetColumn() {
    let source = Source::new("foo\nbarbaz\nqux", "index");

    // first line: column is the 1-based offset
    assert_eq!(1, source.column(0));
    assert_eq!(3, source.column(2));

    // a "\n" closes the line; the next character starts a new line at column 1
    assert_eq!(1, source.column(4));
    assert_eq!(4, source.column(7));

    // "\r\n" and "\r" also close the line
    assert_eq!(1, Source::new("foo\r\nbar", "index").column(5));
    assert_eq!(1, Source::new("foo\rbar", "index").column(4));
}
