//! Port of `MarkdownExtension`: the `markdown_to_html` filter (on
//! `MarkdownRuntime`, HTML-safe) and `html_to_markdown`. The build script
//! includes this file too, to compile the test templates with the
//! extension.
//!
//! Upstream: twig/markdown-extra MarkdownExtension.php

use twig::TwigCallable;
use twig::extension::Extension;
use twig::util::callable_arguments::Parameter;

/// `MarkdownExtension`.
#[derive(Debug, Clone, Copy, Default)]
pub struct MarkdownExtension;

impl Extension for MarkdownExtension {
    fn name(&self) -> &'static str {
        "Twig\\Extra\\Markdown\\MarkdownExtension"
    }

    fn filters(&self) -> Vec<TwigCallable> {
        vec![
            TwigCallable::filter(
                "markdown_to_html",
                Some("[Twig\\Extra\\Markdown\\MarkdownRuntime, convert]"),
            )
            .rust(
                "::twig_markdown_extra::runtime::markdown_to_html",
                vec![Parameter::required("body")],
            )
            .safe(&["html"]),
            TwigCallable::filter(
                "html_to_markdown",
                Some("[Twig\\Extra\\Markdown\\MarkdownExtension, htmlToMarkdown]"),
            )
            .rust(
                "::twig_markdown_extra::runtime::html_to_markdown_filter",
                vec![
                    Parameter::required("body"),
                    Parameter::array_default("options"),
                ],
            ),
        ]
    }
}
