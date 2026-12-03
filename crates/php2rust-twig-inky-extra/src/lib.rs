//! Port of twig/inky-extra: the `inky_to_html` filter, with lorenzo/pinky
//! (the Inky templating language to HTML) and the part of libxml2's HTML
//! parser and serializer it runs on.
//!
//! Upstream: none

pub mod callables;
pub mod extension;
pub mod functions;
pub mod html;
pub mod pinky;
pub mod runtime;

pub use extension::InkyExtension;
