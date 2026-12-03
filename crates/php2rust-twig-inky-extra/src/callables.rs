//! `InkyExtension::getFilters()`.
//!
//! The callable and the Rust function compiled templates call for it. The
//! build script includes this file too, to compile the test templates with
//! the extension's callables.
//!
//! Upstream: twig/inky-extra extra/inky-extra/InkyExtension.php

use twig::TwigCallable;
use twig::util::callable_arguments::Parameter;

/// `getFilters()`.
pub fn filters() -> Vec<TwigCallable> {
    vec![
        TwigCallable::filter(
            "inky_to_html",
            Some("[Twig\\Extra\\Inky\\InkyExtension, inky]"),
        )
        .rust(
            "::twig_inky_extra::runtime::inky_filter",
            vec![Parameter::required("body")],
        )
        .safe(&["html"])
        .pre_escape("html"),
    ]
}
