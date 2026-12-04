//! Port of twig/markdown-extra: `MarkdownExtension` with its filters
//! `markdown_to_html` and `html_to_markdown`, `MarkdownRuntime` and its
//! `CommonMark` converter, and league/html-to-markdown's `HtmlConverter`,
//! which `html_to_markdown` uses. See README.md for the contract.
//!
//! Upstream: none

pub mod extension;
pub mod functions;
pub mod html_to_markdown;
pub mod runtime;

pub use extension::MarkdownExtension;
pub use html_to_markdown::HtmlConverter;
pub use runtime::{DefaultMarkdown, LeagueMarkdown, MarkdownInterface, MarkdownRuntime};
