//! Port of Resources/functions.php: the deprecated
//! `Twig\Extra\Inky\twig_inky()` function.
//!
//! Upstream: twig/inky-extra extra/inky-extra/Resources/functions.php

use symfony_deprecation_contracts::trigger_deprecation;
use twig::Error;

use crate::runtime;

/// `twig_inky($body)`: deprecated since twig/inky-extra 3.9, then
/// `InkyExtension::inky()`.
///
/// # Errors
///
/// `DOMDocument::loadHTML()`'s `ValueError` for an empty body.
pub fn twig_inky(body: &[u8]) -> Result<Vec<u8>, Error> {
    trigger_deprecation(
        b"twig/inky-extra",
        b"3.9.0",
        b"Using the internal \"Twig\\Extra\\Inky\\twig_inky\" function is deprecated.",
    );
    runtime::inky(body)
}
