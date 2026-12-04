//! The bundle's dependency injection part.
//!
//! The `twig_extra` config tree ([`Configuration`]), the extension that
//! loads the enabled packages' services ([`TwigExtraExtension`]), the
//! ports of its `Resources/config` files and the compiler passes
//! ([`compiler`]).
//!
//! Upstream: none

pub mod compiler;
mod configuration;
mod resources;
mod twig_extra_extension;

pub use configuration::Configuration;
pub use resources::{DIR as RESOURCES_CONFIG_DIR, ResourcesLocator};
pub use twig_extra_extension::{COMMON_MARK_CONVERTER, TwigExtraExtension};
