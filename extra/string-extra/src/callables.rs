//! `StringExtension::getFilters()`.
//!
//! The callables and the Rust functions compiled templates call for
//! them. The build script includes this file too, to compile the test
//! templates with the extension's callables.
//!
//! Upstream: twig/string-extra extra/string-extra/StringExtension.php

use twig::util::callable_arguments::Parameter;
use twig::{Attr, TwigCallable};

/// `getFilters()`.
pub fn filters() -> Vec<TwigCallable> {
    vec![
        TwigCallable::filter(
            "u",
            Some("[Twig\\Extra\\String\\StringExtension, createUnicodeString]"),
        )
        .rust(
            "::twig_string_extra::runtime::create_unicode_string_filter",
            vec![Parameter::required("text")],
        ),
        TwigCallable::filter(
            "slug",
            Some("[Twig\\Extra\\String\\StringExtension, createSlug]"),
        )
        .rust(
            "::twig_string_extra::runtime::create_slug_filter",
            vec![
                Parameter::required("string"),
                Parameter::with_default("separator", Attr::str("-")),
                Parameter::optional_null("locale"),
            ],
        ),
        TwigCallable::filter(
            "plural",
            Some("[Twig\\Extra\\String\\StringExtension, plural]"),
        )
        .rust(
            "::twig_string_extra::runtime::plural_filter",
            vec![
                Parameter::required("value"),
                Parameter::with_default("locale", Attr::str("en")),
                Parameter::with_default("all", Attr::Bool(false)),
            ],
        ),
        TwigCallable::filter(
            "singular",
            Some("[Twig\\Extra\\String\\StringExtension, singular]"),
        )
        .rust(
            "::twig_string_extra::runtime::singular_filter",
            vec![
                Parameter::required("value"),
                Parameter::with_default("locale", Attr::str("en")),
                Parameter::with_default("all", Attr::Bool(false)),
            ],
        ),
    ]
}
