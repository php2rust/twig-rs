//! The bundle's compiler passes.
//!
//! `TwigExtraBundle::build()` adds them: [`MissingExtensionSuggestorPass`]
//! with the default type and priority, [`TwigCachePoolPass`] before
//! optimization with priority 64, so that it runs before Symfony's
//! `CachePoolPass` (priority 32).
//!
//! Upstream: none

mod missing_extension_suggestor_pass;
mod twig_cache_pool_pass;

pub use missing_extension_suggestor_pass::MissingExtensionSuggestorPass;
pub use twig_cache_pool_pass::{TAG_AWARE_ADAPTER_INTERFACE, TwigCachePoolPass};
