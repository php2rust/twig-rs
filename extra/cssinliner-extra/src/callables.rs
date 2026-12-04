//! `CssInlinerExtension::getFilters()`.
//!
//! The callable and the Rust function compiled templates call for it. The
//! build script includes this file too, to compile the test templates with
//! the extension's callables.
//!
//! Upstream: twig/cssinliner-extra extra/cssinliner-extra/CssInlinerExtension.php

use twig::TwigCallable;
use twig::util::callable_arguments::Parameter;

/// `getFilters()`.
pub fn filters() -> Vec<TwigCallable> {
    vec![
        TwigCallable::filter(
            "inline_css",
            Some("[Twig\\Extra\\CssInliner\\CssInlinerExtension, inlineCss]"),
        )
        .rust(
            "::twig_cssinliner_extra::runtime::inline_css_filter",
            vec![Parameter::required("body"), Parameter::variadic("css")],
        )
        .safe(&["html"])
        .pre_escape("html"),
    ]
}
