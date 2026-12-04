//! Port of twig/string-extra: the `u`, `plural` and `singular` filters,
//! on symfony/string's port in php2rust/symfony--symfony-rs (the `slug`
//! filter is declared, and throws: README, "Known differences").
//!
//! Upstream: none

pub mod callables;
pub mod extension;
pub mod methods;
pub mod php;
pub mod runtime;
pub mod string_object;

pub use extension::StringExtension;
pub use string_object::{Str, StringObject};
