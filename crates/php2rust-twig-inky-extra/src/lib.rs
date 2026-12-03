//! Port of twig/inky-extra: the `inky_to_html` filter, with lorenzo/pinky
//! (the Inky templating language to HTML), on php2rust-dom-html's
//! `DOMDocument::loadHTML()` and `saveHTML()`.
//!
//! Upstream: none

pub mod callables;
pub mod extension;
pub mod functions;
pub mod pinky;
pub mod runtime;

pub use extension::InkyExtension;
