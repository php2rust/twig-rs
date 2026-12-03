//! `HtmlExtension::getFilters()` and `getFunctions()`.
//!
//! The callables and the Rust functions compiled templates call for
//! them. The build script
//! includes this file too, to compile the test templates with the
//! extension's callables.
//!
//! Upstream: twig/html-extra HtmlExtension.php

use twig::util::callable_arguments::Parameter;
use twig::{Attr, TwigCallable};

/// `getFilters()`.
pub fn filters() -> Vec<TwigCallable> {
    vec![
        TwigCallable::filter(
            "data_uri",
            Some("[Twig\\Extra\\Html\\HtmlExtension, dataUri]"),
        )
        .rust(
            "::twig_html_extra::runtime::data_uri_filter",
            vec![
                Parameter::required("data"),
                Parameter::optional_null("mime"),
                Parameter::array_default("parameters"),
            ],
        ),
        TwigCallable::filter(
            "html_attr_merge",
            Some("[Twig\\Extra\\Html\\HtmlExtension, htmlAttrMerge]"),
        )
        .rust(
            "::twig_html_extra::runtime::html_attr_merge_filter",
            vec![Parameter::variadic("arrays")],
        ),
        TwigCallable::filter(
            "html_attr_type",
            Some("[Twig\\Extra\\Html\\HtmlExtension, htmlAttrType]"),
        )
        .rust(
            "::twig_html_extra::runtime::html_attr_type_filter",
            vec![
                Parameter::required("value"),
                Parameter::with_default("type", Attr::str("sst")),
            ],
        ),
    ]
}

/// `getFunctions()`.
pub fn functions() -> Vec<TwigCallable> {
    vec![
        TwigCallable::function(
            "html_classes",
            Some("[Twig\\Extra\\Html\\HtmlExtension, htmlClasses]"),
        )
        .rust(
            "::twig_html_extra::runtime::html_classes_function",
            vec![Parameter::variadic("args")],
        ),
        TwigCallable::function(
            "html_cva",
            Some("[Twig\\Extra\\Html\\HtmlExtension, htmlCva]"),
        )
        .rust(
            "::twig_html_extra::runtime::html_cva_function",
            vec![
                Parameter::array_default("base"),
                Parameter::array_default("variants"),
                Parameter::array_default("compoundVariants"),
                Parameter::array_default("defaultVariant"),
            ],
        ),
        TwigCallable::function(
            "html_attr",
            Some("[Twig\\Extra\\Html\\HtmlExtension, htmlAttr]"),
        )
        .rust(
            "::twig_html_extra::runtime::html_attr_function",
            vec![Parameter::variadic("args")],
        )
        .needs_environment()
        .safe(&["html"]),
    ]
}
