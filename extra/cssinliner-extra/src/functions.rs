//! Port of Resources/functions.php: the deprecated
//! `Twig\Extra\CssInliner\twig_inline_css()` function.
//!
//! Upstream: twig/cssinliner-extra extra/cssinliner-extra/Resources/functions.php

use symfony_deprecation_contracts::trigger_deprecation;
use twig::Error;

use crate::runtime;

/// `twig_inline_css($body, ...$css)`: deprecated since
/// twig/cssinliner-extra 3.9, then `CssInlinerExtension::inlineCss()`.
///
/// # Errors
///
/// What `CssInlinerExtension::inlineCss()` throws.
pub fn twig_inline_css(body: &[u8], css: &[&[u8]]) -> Result<Vec<u8>, Error> {
    trigger_deprecation(
        b"twig/cssinliner-extra",
        b"3.9.0",
        b"Using the internal \"Twig\\Extra\\CssInliner\\twig_inline_css\" function is deprecated.",
    );
    runtime::inline_css(body, css)
}
