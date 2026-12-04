//! Port of twig/cssinliner-extra: the `inline_css` filter, over
//! php2rust-css-to-inline-styles (tijsverkoyen/css-to-inline-styles).
//!
//! Upstream: none

pub mod callables;
pub mod extension;
pub mod functions;
pub mod runtime;

pub use extension::CssInlinerExtension;
